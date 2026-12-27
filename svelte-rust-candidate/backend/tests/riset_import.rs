use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{router, snapshot::MAX, tenant_router};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};
use tower::ServiceExt;

const TITLE: &str = "Kafe\u{301} dari kertas sintetis";
const KEY: &str = "riset-document-demo-001";
const DOC_ID: &str = "rk-doc-riset-document-demo-001";

fn app(path: Option<PathBuf>) -> Router {
    router("os".repeat(20), "ed".repeat(20), path)
}

async fn request(
    app: &Router,
    workspace: &str,
    role: &str,
    action: &str,
    payload: Option<Value>,
    expected: u16,
) -> Value {
    let mut query = Request::builder()
        .uri(format!("/v1/{workspace}/{action}"))
        .method(if payload.is_some() { "POST" } else { "GET" })
        .header("content-type", "application/json");
    if !role.is_empty() {
        query = query.header("authorization", format!("Bearer {}", role.repeat(20)));
    }
    let response = app
        .clone()
        .oneshot(
            query
                .body(payload.map_or_else(Body::empty, |value| Body::from(value.to_string())))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status().as_u16();
    assert_eq!(response.headers()["cache-control"], "no-store");
    let body = to_bytes(response.into_body(), MAX + 65536).await.unwrap();
    assert_eq!(
        status,
        expected,
        "{action}: {}",
        String::from_utf8_lossy(&body)
    );
    serde_json::from_slice(&body).unwrap()
}

async fn get(app: &Router, role: &str, action: &str) -> Value {
    request(app, "riset-kit", role, action, None, 200).await
}

async fn post(app: &Router, role: &str, action: &str, data: Value, status: u16) -> Value {
    request(app, "riset-kit", role, action, Some(data), status).await
}

fn document(revision: u64, request_id: &str) -> Value {
    json!({"revision":revision,"requestId":request_id,"op":"add-document",
        "title":TITLE,"authors":"Tim Imajiner","year":2025,"tag":"uji",
        "fileLabel":"Catatan sintetis","abstract":" Sampel lokal. ","pages":3})
}

#[tokio::test]
async fn owner_adds_private_document_without_public_or_editor_disclosure() {
    let app = app(None);
    let public = get(&app, "", "public").await;
    let archive = get(&app, "os", "archive").await;
    let input = document(1, KEY);
    post(&app, "", "change", input.clone(), 401).await;
    post(&app, "ed", "change", input.clone(), 403).await;
    request(&app, "riset-kit", "ed", "archive", None, 403).await;
    request(
        &app,
        "notion-page-clone-os",
        "os",
        "change",
        Some(input.clone()),
        422,
    )
    .await;
    assert_eq!(get(&app, "os", "archive").await, archive);
    assert_eq!(post(&app, "os", "change", input, 200).await["revision"], 2);

    let saved = get(&app, "os", "archive").await;
    let docs = saved["tables"]["risetDocuments"].as_array().unwrap();
    assert_eq!(
        docs.len(),
        archive["tables"]["risetDocuments"]
            .as_array()
            .unwrap()
            .len()
            + 1
    );
    assert_eq!(docs[0]["_id"], DOC_ID);
    assert_eq!(docs[0]["title"], TITLE);
    assert_eq!(docs[0]["status"], "uploaded");
    assert_eq!(docs[0]["abstract"], "Sampel lokal.");
    assert_eq!(docs[0]["highlights"], 0);
    assert!(docs[0]["uploadedAt"].as_u64().is_some());
    assert_eq!(
        get(&app, "os", "admin").await["tables"]["risetDocuments"],
        json!(docs)
    );
    let editor = get(&app, "ed", "admin").await;
    assert!(editor.get("tables").is_none());
    assert!(!editor.to_string().contains(DOC_ID));
    assert_eq!(get(&app, "", "public").await, public);

    let other = tenant_router("studio-uji", "al".repeat(20), "ec".repeat(20), None);
    request(&other, "riset-kit", "os", "admin", None, 401).await;
    let other_owner = get(&other, "al", "admin").await;
    assert_eq!(
        other_owner["tables"]["risetDocuments"],
        archive["tables"]["risetDocuments"]
    );
}

#[tokio::test]
async fn invalid_duplicate_and_stale_writes_leave_revision_and_archive_unchanged() {
    let app = app(None);
    let input = document(1, KEY);
    let reply = post(&app, "os", "change", input.clone(), 200).await;
    assert_eq!(post(&app, "os", "change", input.clone(), 200).await, reply);
    let saved = get(&app, "os", "archive").await;
    let mut reused = input;
    reused["pages"] = json!(4);
    post(&app, "os", "change", reused, 409).await;
    post(
        &app,
        "os",
        "change",
        document(1, "riset-stale-request-01"),
        409,
    )
    .await;

    let mut duplicate = document(2, "riset-duplicate-request");
    duplicate["title"] = json!("  KAFÉ  dari kertas sintetis  ");
    duplicate["authors"] = json!(" tim  imajiner ");
    let error = post(&app, "os", "change", duplicate, 422).await;
    assert!(error["error"].as_str().unwrap().contains("sudah ada"));
    for (key, value) in [
        ("title", json!("  ")),
        ("title", json!("X".repeat(241))),
        ("authors", json!(["Tim Imajiner"])),
        ("year", json!(1899)),
        ("pages", json!(-1)),
        ("pages", json!(1.5)),
        ("pages", json!(100_001)),
        ("status", json!("indexed")),
        ("sourceUrl", json!("https://example.invalid/sample")),
    ] {
        let mut bad = document(2, "riset-invalid-request");
        bad["title"] = json!("Dokumen berbeda");
        bad[key] = value;
        post(&app, "os", "change", bad, 422).await;
    }
    assert_eq!(get(&app, "os", "admin").await["revision"], 2);
    assert_eq!(get(&app, "os", "archive").await, saved);
}

#[tokio::test]
async fn notes_and_citations_survive_restart_legacy_import_and_full_recovery() {
    let dir = std::env::temp_dir().join(format!(
        "riset-import-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("state.json");
    let initial = app(Some(path.clone()));
    let baseline = get(&initial, "os", "archive").await;
    let legacy = get(&initial, "os", "backup").await;
    let input = document(1, KEY);
    let reply = post(&initial, "os", "change", input.clone(), 200).await;
    let note = json!({"revision":2,"requestId":"riset-note-request-01","op":"save-note",
        "id":"note-synthetic","title":"Memo uji","body":"Tinjauan lokal.","docId":DOC_ID});
    let citation = json!({"revision":3,"requestId":"riset-citation-request","op":"save-citation",
        "id":"citation-synthetic","bibKey":"demo2025","style":"APA","rendered":"Tim Imajiner. (2025).","docId":DOC_ID});
    post(&initial, "os", "change", note, 200).await;
    post(&initial, "os", "change", citation, 200).await;
    let saved = get(&initial, "os", "archive").await;
    let saved_legacy = get(&initial, "os", "backup").await;
    for table in ["risetDocuments", "risetNotes", "risetCitations"] {
        assert_eq!(saved_legacy["tables"][table], saved["tables"][table]);
    }
    assert!(
        saved["tables"]["risetNotes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["linkedDocIds"] == json!([DOC_ID]))
    );
    assert!(
        saved["tables"]["risetCitations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["docId"] == DOC_ID)
    );
    drop(initial);

    let reopened = app(Some(path.clone()));
    assert_eq!(post(&reopened, "os", "change", input, 200).await, reply);
    assert_eq!(get(&reopened, "os", "archive").await, saved);
    let check = json!({"revision":4,"snapshot":saved});
    assert_eq!(
        post(&reopened, "os", "check", check, 200).await["legacy"],
        false
    );
    let legacy_replace =
        json!({"revision":4,"snapshot":legacy,"sourceReviewed":true,"confirm":"REPLACE"});
    post(&reopened, "os", "import", legacy_replace, 200).await;
    assert_eq!(get(&reopened, "os", "archive").await, baseline);
    let legacy_restore =
        json!({"revision":5,"snapshot":saved_legacy,"sourceReviewed":true,"confirm":"REPLACE"});
    post(&reopened, "os", "import", legacy_restore, 200).await;
    assert_eq!(get(&reopened, "os", "archive").await, saved);
    let replace = json!({"revision":6,"snapshot":baseline,"confirm":"REPLACE"});
    post(&reopened, "os", "import", replace, 200).await;
    assert_eq!(get(&reopened, "os", "archive").await, baseline);
    drop(reopened);

    let restored = app(Some(path));
    post(
        &restored,
        "os",
        "rollback",
        json!({"revision":7,"confirm":"ROLLBACK"}),
        200,
    )
    .await;
    assert_eq!(get(&restored, "os", "archive").await, saved);
    fs::remove_dir_all(dir).unwrap();
}
