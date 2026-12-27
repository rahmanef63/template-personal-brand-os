use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{snapshot::MAX, template_router};
use serde_json::{Value, json};
use tower::ServiceExt;

const SLUG: &str = "notion-page-clone-os";
const TENANT: &str = "studio-nt";

fn app() -> Router {
    template_router(SLUG, TENANT, "ow".repeat(20), "ed".repeat(20), None)
}

async fn call(app: &Router, role: &str, action: &str, body: Option<Value>, code: u16) -> Value {
    let mut req = Request::builder()
        .uri(format!("/v1/{SLUG}/{action}"))
        .method(if body.is_some() { "POST" } else { "GET" })
        .header("content-type", "application/json");
    if !role.is_empty() {
        req = req.header("authorization", format!("Bearer {}", role.repeat(20)));
    }
    let response = app
        .clone()
        .oneshot(
            req.body(body.map_or_else(Body::empty, |v| Body::from(v.to_string())))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), code, "{action}");
    serde_json::from_slice(&to_bytes(response.into_body(), MAX + 65536).await.unwrap()).unwrap()
}

async fn archive(app: &Router) -> Value {
    call(app, "ow", "archive", None, 200).await
}

async fn restore(app: &Router, revision: u64, snapshot: &Value, code: u16) {
    let body = json!({"revision":revision, "snapshot":snapshot, "confirm":"REPLACE", "sourceReviewed":snapshot["snapshotVersion"]==1});
    for action in ["check", "import"] {
        call(app, "ow", action, Some(body.clone()), code).await;
    }
}

#[tokio::test]
async fn row_lock_and_invalid_property_maps_are_atomic_but_missing_legacy_props_can_be_saved() {
    let api = app();
    let original = archive(&api).await;
    for value in [json!([]), json!("invalid"), json!(false), Value::Null] {
        let mut bad = original.clone();
        bad["tables"]["notion_docs"][0]["data"]["docs"][1]["rowProps"] = value;
        restore(&api, 1, &bad, 422).await;
    }
    assert_eq!(archive(&api).await, original);
    let mut locked = original.clone();
    locked["tables"]["notion_docs"][0]["data"]["docs"][1]["locked"] = json!(true);
    restore(&api, 1, &locked, 200).await;
    let mut save = json!({"op":"save-row","revision":2,"requestId":"notion-lock-0001",
        "rowId":"owner-task-1","dbId":"owner-db","title":"Selesai","propertyId":"status","value":"done"});
    call(&api, "ow", "change", Some(save.clone()), 422).await;
    assert_eq!(archive(&api).await, locked);
    let admin = call(&api, "ow", "admin", None, 200).await;
    assert_eq!(admin["revision"], 2);
    assert_eq!(admin["rollback"], true);
    call(
        &api,
        "ow",
        "rollback",
        Some(json!({"revision":2,"confirm":"ROLLBACK"})),
        200,
    )
    .await;
    assert_eq!(archive(&api).await, original);

    let mut old = call(&api, "ow", "backup", None, 200).await;
    old["tables"]["notion_docs"][0]["data"]["docs"][1]
        .as_object_mut()
        .unwrap()
        .remove("rowProps");
    restore(&api, 3, &old, 200).await;
    save["revision"] = json!(4);
    save["requestId"] = json!("notion-row-0002");
    call(&api, "ow", "change", Some(save), 200).await;
    let saved = archive(&api).await;
    let row = &saved["tables"]["notion_docs"][0]["data"]["docs"][1];
    assert_eq!(row["title"], "Selesai");
    assert_eq!(row["rowProps"], json!({"title":"Selesai","status":"done"}));
}

#[tokio::test]
async fn named_nested_replies_keep_their_original_scope_and_never_reach_the_public_demo() {
    let api = app();
    let public = call(&api, "", "public", None, 200).await;
    let mut input = archive(&api).await;
    for row in input["tables"]["comment_threads"].as_array_mut().unwrap() {
        row["tenantId"] = json!(TENANT);
    }
    let block = &mut input["tables"]["notion_docs"][0]["data"]["docs"][0]["blocks"][0];
    *block = json!({"id":"layout","type":"columns2","text":"","columns":[[
        {"id":"section","type":"toggle","text":"","children":[block.clone()]}
    ],[]]});
    restore(&api, 1, &input, 200).await;
    let reply = json!({"op":"add-comment","id":"grandchild","parentId":"ns-reply",
        "body":"Balasan privat","docId":"owner-brief","tenant":TENANT,"revision":2,
        "requestId":"notion-reply-0001"});
    call(&api, "ed", "change", Some(reply.clone()), 403).await;
    for (key, value, code) in [
        ("tenant", "biru", 403),
        ("tenantId", "biru", 422),
        ("targetSubId", "ob-2", 422),
        ("docId", "owner-task-1", 422),
        ("parentId", "missing", 422),
    ] {
        let mut bad = reply.clone();
        bad[key] = json!(value);
        call(&api, "ow", "change", Some(bad), code).await;
    }
    assert_eq!(archive(&api).await, input);
    for _ in 0..2 {
        call(&api, "ow", "change", Some(reply.clone()), 200).await;
    }
    let saved = archive(&api).await;
    let rows = saved["tables"]["comment_threads"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[2]["parentId"], "ns-reply");
    for key in ["tenantId", "targetKind", "targetId", "targetSubId"] {
        assert_eq!(rows[2][key], rows[0][key], "{key}");
    }
    let mut resolve = json!({"op":"resolve-comment","id":"grandchild","docId":"owner-task-1",
        "tenant":TENANT,"resolved":true,"revision":3,"requestId":"notion-resolve-0001"});
    call(&api, "ow", "change", Some(resolve.clone()), 422).await;
    resolve["docId"] = json!("owner-brief");
    call(&api, "ow", "change", Some(resolve), 200).await;
    assert!(archive(&api).await["tables"]["comment_threads"][2]["resolvedAt"].is_u64());
    assert_eq!(call(&api, "", "public", None, 200).await, public);
    assert!(
        call(&api, "ed", "admin", None, 200)
            .await
            .get("tables")
            .is_none()
    );
}

#[tokio::test]
async fn restore_rejects_orphaned_pages_blocks_and_changed_reply_scope_before_replacement() {
    let api = app();
    let original = archive(&api).await;
    let old = call(&api, "ow", "backup", None, 200).await;
    for key in ["page", "block", "workspace"] {
        let mut broken = old.clone();
        let docs = broken["tables"]["notion_docs"].as_array_mut().unwrap();
        match key {
            "page" => {
                docs[0]["data"]["docs"].as_array_mut().unwrap().remove(0);
            }
            "block" => {
                docs[0]["data"]["docs"][0]["blocks"]
                    .as_array_mut()
                    .unwrap()
                    .remove(0);
            }
            _ => {
                docs.remove(0);
            }
        }
        restore(&api, 1, &broken, 422).await;
    }
    for (key, value) in [("tenantId", TENANT), ("targetSubId", "ob-2")] {
        let mut broken = original.clone();
        broken["tables"]["comment_threads"][1][key] = json!(value);
        restore(&api, 1, &broken, 422).await;
    }
    assert_eq!(archive(&api).await, original);
    let admin = call(&api, "ow", "admin", None, 200).await;
    assert_eq!(admin["revision"], 1);
    assert_eq!(admin["rollback"], false);

    // A detached root can point at a standalone page slug without a Convex ID.
    let mut standalone = original.clone();
    let mut root = standalone["tables"]["comment_threads"][0].clone();
    root.as_object_mut().unwrap().remove("_id");
    root["targetId"] = json!("notes");
    root["targetSubId"] = json!("standalone-p");
    standalone["tables"]["comment_threads"]
        .as_array_mut()
        .unwrap()
        .push(root);
    restore(&api, 1, &standalone, 200).await;
    restore(&api, 2, &old, 200).await;
    assert_eq!(archive(&api).await, standalone);
}

#[tokio::test]
async fn owner_can_trash_a_leaf_and_restore_the_same_document_with_its_blocks() {
    let api = app();
    let public = call(&api, "", "public", None, 200).await;
    let save = json!({"op":"save-doc","docId":"draft-page","parentId":"owner-brief",
        "title":"Rencana privat","revision":1,"requestId":"draft-create-001"});
    call(&api, "ow", "change", Some(save.clone()), 200).await;
    let mut edit = save;
    edit["title"] = json!("Rencana revisi");
    edit["revision"] = json!(2);
    edit["requestId"] = json!("draft-update-002");
    call(&api, "ow", "change", Some(edit.clone()), 200).await;
    let original = archive(&api).await;
    let trash =
        json!({"op":"trash-doc","docId":"draft-page","revision":3,"requestId":"draft-trash-0003"});
    for (role, code) in [("", 401), ("ed", 403)] {
        call(&api, role, "change", Some(trash.clone()), code).await;
    }
    for id in ["owner-brief", "owner-task-1", "unknown"] {
        let mut blocked = trash.clone();
        blocked["docId"] = json!(id);
        call(&api, "ow", "change", Some(blocked), 422).await;
    }
    assert_eq!(archive(&api).await, original);
    for _ in 0..2 {
        call(&api, "ow", "change", Some(trash.clone()), 200).await;
    }
    let hidden = archive(&api).await;
    let doc = |v: &Value| v["tables"]["notion_docs"][0]["data"]["docs"][2].clone();
    assert_eq!(doc(&hidden)["trashed"], true);
    assert_eq!(doc(&hidden)["title"], "Rencana revisi");
    edit["revision"] = json!(4);
    edit["requestId"] = json!("draft-denied-004");
    call(&api, "ow", "change", Some(edit), 422).await;
    let undo = json!({"op":"restore-doc","docId":"draft-page","revision":4,"requestId":"draft-restore-04"});
    call(&api, "ed", "change", Some(undo.clone()), 403).await;
    call(&api, "ow", "change", Some(undo), 200).await;
    let mut current = doc(&archive(&api).await);
    current["updatedAt"] = doc(&original)["updatedAt"].clone();
    assert_eq!(current, doc(&original));
    assert_eq!(call(&api, "", "public", None, 200).await, public);
}
