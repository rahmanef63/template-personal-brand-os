use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{router, snapshot::MAX};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};
use tower::ServiceExt;

const TILE: &str = "524946463a00000057454250565038202e000000d001009d012a0400040001402225a00274ba01f80003b000fef09b43ff29545aa6df27ff6d0feb43fad0ffb20000";
fn app(path: Option<PathBuf>) -> Router {
    router("os".repeat(20), "ed".repeat(20), path)
}

async fn request(
    r: &Router,
    role: &str,
    action: &str,
    payload: Option<Value>,
    status: u16,
) -> Value {
    let mut q = Request::builder()
        .uri(format!("/v1/{action}"))
        .method(if payload.is_some() { "POST" } else { "GET" })
        .header("content-type", "application/json");
    if !role.is_empty() {
        q = q.header("authorization", format!("Bearer {}", role.repeat(20)));
    }
    let res = r
        .clone()
        .oneshot(
            q.body(
                payload
                    .map(|v| Body::from(v.to_string()))
                    .unwrap_or_else(Body::empty),
            )
            .unwrap(),
        )
        .await
        .unwrap();
    let actual = res.status().as_u16();
    assert_eq!(res.headers()["cache-control"], "no-store");
    let buf = to_bytes(res.into_body(), MAX + 65536).await.unwrap();
    assert_eq!(
        actual,
        status,
        "{role} {action}: {}",
        String::from_utf8_lossy(&buf)
    );
    serde_json::from_slice(&buf).unwrap()
}
async fn read(r: &Router, role: &str, action: &str) -> Value {
    request(r, role, action, None, 200).await
}
async fn post(r: &Router, role: &str, data: Value, status: u16) -> Value {
    request(r, role, "compose", Some(data), status).await
}
fn hero(revision: u64, request_id: &str, enabled: bool) -> Value {
    json!({"revision":revision,"requestId":request_id,"tenant":"studio","op":"hero","sectionId":"opening","enabled":enabled,"shade":false,
      "layers":[{"id":"a","enabled":true,"placement":"background","opacity":100,"type":"image","url":{"upload":TILE}}]})
}
fn gallery(revision: u64, request_id: &str, status: &str, slug: &str) -> Value {
    json!({"revision":revision,"requestId":request_id,"tenant":"studio","op":"gallery","slug":slug,"title":"Ruang Warna","description":"Galeri lokal","status":status,"heading":"Warna pilihan","images":[{"src":{"upload":TILE},"alt":"Ubin warna"}]})
}

#[tokio::test]
async fn owner_hero_retry_is_idempotent_and_stale_revision_conflicts() {
    let r = app(None);
    let data = hero(1, "hero-open-key-001", true);
    let first = post(&r, "os", data.clone(), 200).await;
    assert_eq!(post(&r, "os", data, 200).await, first);
    assert_eq!(first["revision"], 2);
    let pubv = read(&r, "", "public").await;
    assert_eq!(pubv["heroes"].as_array().unwrap().len(), 1);
    assert_eq!(pubv["heroes"][0]["layers"][0]["placement"], "background");
    assert!(
        pubv["heroes"][0]["layers"][0]["url"]
            .as_str()
            .unwrap()
            .starts_with("/media/studio/")
    );
    post(&r, "os", hero(1, "hero-open-key-002", false), 409).await;
}

#[tokio::test]
async fn editor_may_save_only_draft_gallery_and_cannot_edit_hero_or_publish() {
    let r = app(None);
    post(
        &r,
        "",
        gallery(1, "gallery-guest-key-01", "draft", "warna"),
        401,
    )
    .await;
    post(&r, "ed", hero(1, "hero-editor-key-001", true), 403).await;
    let slug = "uji-editor-komposisi";
    let draft = gallery(1, "gallery-editor-key-01", "draft", slug);
    assert_eq!(post(&r, "ed", draft, 200).await["revision"], 2);
    let saved = read(&r, "os", "archive").await;
    let entry_id = saved["tables"]["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["slug"] == slug)
        .unwrap()["entryId"]
        .clone();
    let mut editor_publish = gallery(2, "gallery-editor-key-02", "published", slug);
    editor_publish["entryId"] = entry_id.clone();
    editor_publish["index"] = json!(0);
    post(&r, "ed", editor_publish, 403).await;
    let mut publish = gallery(2, "gallery-owner-key-01", "published", slug);
    publish["entryId"] = entry_id.clone();
    publish["index"] = json!(0);
    post(&r, "os", publish, 200).await;
    let mut edit_published = gallery(3, "gallery-editor-key-03", "draft", slug);
    edit_published["entryId"] = entry_id;
    edit_published["index"] = json!(0);
    post(&r, "ed", edit_published, 403).await;
}

#[tokio::test]
async fn rejects_bad_layer_contract_markup_and_reserved_gallery_slug_atomically() {
    let r = app(None);
    let original = read(&r, "os", "archive").await;
    let mut invalid_layers = vec![];
    for (label, change) in [
        (
            "bad id",
            json!({"id":"<script>","enabled":true,"placement":"background","opacity":100,"type":"color","color":"#123456"}),
        ),
        (
            "opacity",
            json!({"id":"a","enabled":true,"placement":"background","opacity":101,"type":"color","color":"#123456"}),
        ),
        (
            "placement",
            json!({"id":"a","enabled":true,"placement":"fixed","opacity":100,"type":"color","color":"#123456"}),
        ),
        (
            "active markup",
            json!({"id":"a","enabled":true,"placement":"foreground","opacity":100,"type":"html","html":"<script>alert(1)</script>","css":"color:red"}),
        ),
    ] {
        let _ = label;
        invalid_layers.push(change);
    }
    for (i, layer) in invalid_layers.into_iter().enumerate() {
        let mut d = hero(1, &format!("hero-invalid-key-{i:02}"), true);
        d["layers"] = json!([layer]);
        post(&r, "os", d, 422).await;
    }
    post(
        &r,
        "os",
        gallery(1, "gallery-reserved-key", "published", "api"),
        422,
    )
    .await;
    assert_eq!(read(&r, "os", "archive").await, original);
}

#[tokio::test]
async fn public_filters_draft_gallery_and_disabled_hero() {
    let r = app(None);
    let before_public = read(&r, "", "public").await;
    post(
        &r,
        "os",
        gallery(1, "gallery-filter-key-01", "draft", "uji-filter-komposisi"),
        200,
    )
    .await;
    post(&r, "os", hero(2, "hero-filter-key-001", false), 200).await;
    let pubv = read(&r, "", "public").await;
    assert!(pubv.get("galleries").is_none_or(|v| {
        v.as_array()
            .is_none_or(|a| a.iter().all(|p| p["slug"] != "uji-filter-komposisi"))
    }));
    assert_eq!(pubv.get("heroes"), before_public.get("heroes"));
    let saved = read(&r, "os", "archive").await;
    let entry_id = saved["tables"]["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["slug"] == "uji-filter-komposisi")
        .unwrap()["entryId"]
        .clone();
    let mut publish = gallery(
        3,
        "gallery-filter-key-02",
        "published",
        "uji-filter-komposisi",
    );
    publish["entryId"] = entry_id;
    publish["index"] = json!(0);
    post(&r, "os", publish, 200).await;
    post(&r, "os", hero(4, "hero-filter-key-002", true), 200).await;
    let pubv = read(&r, "", "public").await;
    assert!(
        pubv["galleries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["slug"] == "uji-filter-komposisi")
    );
    assert_eq!(pubv["heroes"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn gallery_update_targets_parent_page_and_preserves_other_block_data() {
    let r = app(None);
    post(
        &r,
        "os",
        gallery(1, "gallery-parent-key-01", "draft", "uji-parent-komposisi"),
        200,
    )
    .await;
    let before = read(&r, "os", "archive").await;
    let page = before["tables"]["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["slug"] == "uji-parent-komposisi")
        .unwrap();
    let entry_id = page["entryId"].as_str().unwrap();
    let blocks_before = page["data"]["blocks"].clone();
    assert_eq!(blocks_before.as_array().unwrap().len(), 1);
    let mut update = gallery(2, "gallery-parent-key-02", "draft", "uji-parent-komposisi");
    update["entryId"] = json!(entry_id);
    update["index"] = json!(0);
    update["heading"] = json!("Pilihan diperbarui");
    post(&r, "os", update, 200).await;
    let after = read(&r, "os", "archive").await;
    let updated = after["tables"]["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["entryId"] == entry_id)
        .unwrap();
    assert_eq!(updated["data"]["blocks"].as_array().unwrap().len(), 1);
    assert_eq!(updated["data"]["blocks"][0]["kind"], "image-gallery");
    assert_eq!(
        updated["data"]["blocks"][0]["heading"],
        "Pilihan diperbarui"
    );
    assert_eq!(
        updated["data"]["blocks"][0]["images"][0]["alt"],
        "Ubin warna"
    );
    assert_eq!(
        after["tables"]["landingSections"],
        before["tables"]["landingSections"]
    );
    assert_eq!(
        after["tables"]["siteSettings"],
        before["tables"]["siteSettings"]
    );
}

#[tokio::test]
async fn v1_import_keeps_composition_and_restart_rollback_restores_exact_archive() {
    let path = std::env::temp_dir().join(format!(
        "composition-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let r = app(Some(path.clone()));
    post(
        &r,
        "os",
        gallery(
            1,
            "gallery-recovery-key-1",
            "published",
            &format!("uji-recovery-{}", std::process::id()),
        ),
        200,
    )
    .await;
    post(&r, "os", hero(2, "hero-recovery-key-01", true), 200).await;
    let composed = read(&r, "os", "archive").await;
    let mut v1 = read(&r, "os", "backup").await;
    v1["tables"]["siteSettings"][0]["siteName"] = json!("Nama Legacy Import");
    request(
        &r,
        "os",
        "import",
        Some(json!({"revision":3,"sourceReviewed":true,"confirm":"REPLACE","snapshot":v1})),
        200,
    )
    .await;
    let restarted = app(Some(path.clone()));
    let imported = read(&restarted, "os", "archive").await;
    assert_eq!(imported["tables"]["pages"], composed["tables"]["pages"]);
    assert_eq!(
        imported["tables"]["landingSections"],
        composed["tables"]["landingSections"]
    );
    assert_eq!(
        imported["tables"]["siteSettings"][0]["siteName"],
        "Nama Legacy Import"
    );
    request(
        &restarted,
        "os",
        "rollback",
        Some(json!({"revision":4,"confirm":"ROLLBACK"})),
        200,
    )
    .await;
    assert_eq!(
        read(&app(Some(path.clone())), "os", "archive").await,
        composed
    );
    let _ = fs::remove_file(path);
}

#[tokio::test]
async fn legacy_placeholder_keeps_default_but_explicit_false_hides_hero() {
    let r = app(None);
    let original = read(&r, "", "public").await;
    assert!(original.get("omitHero").is_none());
    post(&r, "os", hero(1, "disable-hero-flag-01", false), 200).await;
    let disabled = read(&r, "", "public").await;
    assert_eq!(disabled["omitHero"], true);
    assert!(disabled.get("heroes").is_none());
    post(&r, "os", hero(2, "enable-hero-flag-02", true), 200).await;
    let enabled = read(&r, "", "public").await;
    assert!(enabled.get("omitHero").is_none());
    assert_eq!(enabled["heroes"][0]["layers"].as_array().unwrap().len(), 1);
}
