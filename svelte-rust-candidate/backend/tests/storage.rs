use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{snapshot::MAX, tenant_router};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tower::ServiceExt;

const TILE: &str = "524946463a00000057454250565038202e000000d001009d012a0400040001402225a00274ba01f80003b000fef09b43ff29545aa6df27ff6d0feb43fad0ffb20000";
const TILE2: &str = "524946462c0000005745425056503820200000005001009d012a0400040001402225004e80280000fef5b7fabfe22d2dcdd30000";
const URL: &str = "https://team.convex.cloud/api/storage/abc";
fn app() -> Router {
    tenant_router("ambar", "os".repeat(20), "ed".repeat(20), None)
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn bytes() -> Vec<u8> {
    (0..TILE.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&TILE[i..i + 2], 16).unwrap())
        .collect()
}
fn bytes2() -> Vec<u8> {
    (0..TILE2.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&TILE2[i..i + 2], 16).unwrap())
        .collect()
}

async fn request(r: &Router, role: &str, action: &str, body: Option<Value>, status: u16) -> Value {
    let mut q = Request::builder()
        .uri(format!("/v1/{action}"))
        .method(if body.is_some() { "POST" } else { "GET" })
        .header("content-type", "application/json");
    if !role.is_empty() {
        q = q.header("authorization", format!("Bearer {}", role.repeat(20)));
    }
    let response = r
        .clone()
        .oneshot(
            q.body(
                body.map(|v| Body::from(v.to_string()))
                    .unwrap_or_else(Body::empty),
            )
            .unwrap(),
        )
        .await
        .unwrap();
    let actual = response.status().as_u16();
    assert_eq!(response.headers()["cache-control"], "no-store");
    let data = to_bytes(response.into_body(), MAX + 65536).await.unwrap();
    assert_eq!(
        actual,
        status,
        "{role} {action}: {}",
        String::from_utf8_lossy(&data)
    );
    serde_json::from_slice(&data).unwrap()
}
async fn get(r: &Router, role: &str, action: &str) -> Value {
    request(r, role, action, None, 200).await
}
async fn post(r: &Router, role: &str, action: &str, body: Value, status: u16) -> Value {
    request(r, role, action, Some(body), status).await
}

fn wrap(snapshot: Value) -> Value {
    let b = bytes();
    let hash = digest(&b);
    json!({
        "storageFormat":"pb-assets-1", "tenant":"ambar",
        "sourceCommit":"ab16bf14c8ccc0171d165cde78d219066f9239c8",
        "snapshot":snapshot,
        "assets":[{"storageId":"abc","aliases":[URL,"/local.webp"],"sourceSha256":"a".repeat(64),"sha256":hash}],
        "files":{hash:TILE}
    })
}

#[tokio::test]
async fn check_and_import_map_exact_aliases_to_verified_local_media() {
    let r = app();
    let mut source = get(&r, "os", "archive").await;
    source["tables"]["siteSettings"][0]["logoUrl"] = json!(URL);
    source["tables"]["siteSettings"][0]["faviconUrl"] = json!("storage:abc");
    let wrapper = wrap(source.clone());
    let report = post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":wrapper}),
        200,
    )
    .await;
    assert_eq!(report["legacy"], false);
    assert_eq!(report["mapped"], 2);
    assert_eq!(report["assets"], 1);
    post(
        &r,
        "os",
        "import",
        json!({"revision":1,"confirm":"REPLACE","snapshot":wrapper}),
        200,
    )
    .await;
    let restored = get(&r, "os", "archive").await;
    let path = restored["tables"]["siteSettings"][0]["logoUrl"]
        .as_str()
        .unwrap();
    assert!(path.starts_with("/media/ambar/"));
    assert_eq!(restored["tables"]["siteSettings"][0]["faviconUrl"], path);
    assert_eq!(restored["media"][path], TILE);
    assert_eq!(restored["compositionTenant"], "ambar");
    assert_eq!(
        restored["tables"]["siteSettings"][0]["siteName"],
        source["tables"]["siteSettings"][0]["siteName"]
    );
}

#[tokio::test]
async fn accepts_legacy_v1_and_preserves_unmatched_local_content_with_manual_count() {
    let r = app();
    let mut source = get(&r, "os", "backup").await;
    source["tables"]["posts"][0]["cover"] = json!("storage:abc");
    source["tables"]["portfolio"][0]["cover"] = json!("https://images.example.test/old.webp");
    let report = post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":wrap(source.clone())}),
        200,
    )
    .await;
    assert_eq!(report["legacy"], true);
    assert_eq!(report["mapped"], 1);
    assert_eq!(report["manualImages"], 1);
    let saved = get(&r, "os", "archive").await;
    post(
        &r,
        "os",
        "import",
        json!({"revision":1,"confirm":"REPLACE","snapshot":wrap(source.clone())}),
        422,
    )
    .await;
    assert_eq!(saved, get(&r, "os", "archive").await);
    assert_eq!(get(&r, "os", "admin").await["revision"], 1);
    post(
        &r,
        "os",
        "import",
        json!({"revision":1,"sourceReviewed":true,"confirm":"REPLACE","snapshot":wrap(source)}),
        200,
    )
    .await;
    let restored = get(&r, "os", "archive").await;
    assert_eq!(
        restored["tables"]["portfolio"][0]["cover"],
        "https://images.example.test/old.webp"
    );
    assert!(
        restored["tables"]["posts"][0]["cover"]
            .as_str()
            .unwrap()
            .starts_with("/media/ambar/")
    );
}

#[tokio::test]
async fn rejects_foreign_tenant_commit_and_template_scope() {
    let r = app();
    let archive = get(&r, "os", "archive").await;
    let mut wrong_tenant = wrap(archive.clone());
    wrong_tenant["tenant"] = json!("biru");
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":wrong_tenant}),
        422,
    )
    .await;
    let mut wrong_commit = wrap(archive.clone());
    wrong_commit["sourceCommit"] = json!("0".repeat(40));
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":wrong_commit}),
        422,
    )
    .await;
    let other = get(&r, "os", "agency-studio-os/archive").await;
    let foreign = wrap(other);
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":foreign}),
        422,
    )
    .await;
}

#[tokio::test]
async fn rejects_duplicate_ids_aliases_orphan_assets_and_unreferenced_files() {
    let r = app();
    let mut source = get(&r, "os", "archive").await;
    source["tables"]["siteSettings"][0]["logoUrl"] = json!(URL);
    let valid = wrap(source.clone());
    let mut duplicate_id = valid.clone();
    duplicate_id["assets"]
        .as_array_mut()
        .unwrap()
        .push(valid["assets"][0].clone());
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":duplicate_id}),
        422,
    )
    .await;
    let mut duplicate_alias = valid.clone();
    duplicate_alias["assets"][0]["aliases"] = json!(["abc"]);
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":duplicate_alias}),
        422,
    )
    .await;
    let mut orphan = wrap(get(&r, "os", "archive").await);
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":orphan}),
        422,
    )
    .await;
    orphan = valid.clone();
    let extra = bytes2();
    orphan["files"][digest(&extra)] = json!(TILE2);
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":orphan}),
        422,
    )
    .await;
}

#[tokio::test]
async fn rejects_missing_bad_digest_and_invalid_webp_bytes() {
    let r = app();
    let mut source = get(&r, "os", "archive").await;
    source["tables"]["siteSettings"][0]["logoUrl"] = json!(URL);
    let valid = wrap(source);
    let mut missing = valid.clone();
    missing.as_object_mut().unwrap().remove("files");
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":missing}),
        422,
    )
    .await;
    let mut wrong = valid.clone();
    let file_key = wrong["files"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .to_owned();
    wrong["files"][file_key] = json!("5249464620000000574542500000000000000000");
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":wrong}),
        422,
    )
    .await;
    let mut hash_mismatch = valid;
    hash_mismatch["assets"][0]["sha256"] = json!("f".repeat(64));
    post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":hash_mismatch}),
        422,
    )
    .await;
}

#[tokio::test]
async fn preserves_unsupported_slots_and_rejects_unmapped_storage_in_supported_slots() {
    let r = app();
    let mut source = get(&r, "os", "archive").await;
    source["tables"]["siteSettings"][0]["logoUrl"] = json!(URL);
    source["tables"]["siteSettings"][0]["ownerRole"] = json!(URL);
    let wrapper = wrap(source);
    post(
        &r,
        "os",
        "import",
        json!({"revision":1,"confirm":"REPLACE","snapshot":wrapper}),
        200,
    )
    .await;
    let imported = get(&r, "os", "archive").await;
    assert_eq!(imported["tables"]["siteSettings"][0]["ownerRole"], URL);
    assert!(
        imported["tables"]["siteSettings"][0]["logoUrl"]
            .as_str()
            .unwrap()
            .starts_with("/media/ambar/")
    );
    let mut source = get(&r, "os", "archive").await;
    source["tables"]["siteSettings"][0]["logoUrl"] =
        json!("https://team.convex.cloud/api/storage/unlisted");
    let wrapper = wrap(source);
    post(
        &r,
        "os",
        "check",
        json!({"revision":2,"snapshot":wrapper}),
        422,
    )
    .await;
}
