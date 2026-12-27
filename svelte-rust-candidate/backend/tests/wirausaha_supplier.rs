use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{snapshot::MAX, tenant_router};
use serde_json::{Value, json};
use std::{fs, time::SystemTime};
use tower::ServiceExt;

const TEMPLATE: &str = "wirausaha-os";
const SUPPLIERS: &str = "wirausahaSuppliers";
const NAME: &str = "Perajin Kemasan Uji";
const PHONE: &str = "+62 000 000 123";
const NOTE: &str = "Catatan internal uji\nKirim contoh dulu.";

fn app() -> Router {
    tenant_router("pasar-uji", "os".repeat(20), "ed".repeat(20), None)
}

async fn request(
    router: &Router,
    role: &str,
    action: &str,
    payload: Option<Value>,
    status: u16,
) -> Value {
    let mut req = Request::builder()
        .uri(format!("/v1/{TEMPLATE}/{action}"))
        .method(if payload.is_some() { "POST" } else { "GET" })
        .header("content-type", "application/json");
    if !role.is_empty() {
        req = req.header("authorization", format!("Bearer {}", role.repeat(20)));
    }
    let response = router
        .clone()
        .oneshot(
            req.body(payload.map_or_else(Body::empty, |v| Body::from(v.to_string())))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.headers()["cache-control"], "no-store");
    let actual = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), MAX + 65_536).await.unwrap();
    assert_eq!(
        actual,
        status,
        "{role} {action}: {}",
        String::from_utf8_lossy(&bytes)
    );
    serde_json::from_slice(&bytes).unwrap()
}

async fn read(router: &Router, role: &str, action: &str) -> Value {
    request(router, role, action, None, 200).await
}

async fn add(router: &Router, role: &str, payload: Value, status: u16) -> Value {
    request(router, role, "change", Some(payload), status).await
}

fn supplier() -> Value {
    json!({
        "op":"add-supplier","requestId":"supplier-create-01","revision":1,
        "name":format!(" {NAME} "),"contactPerson":"Kontak Uji","phone":PHONE,"city":"Bandung",
        "category":"Kemasan","terms":"Net 14","leadTimeDays":3,"linkedSkus":[" KOP-01 "],
        "note":NOTE,
    })
}

#[tokio::test]
async fn suppliers_are_private_and_writes_are_owner_only() {
    let primary = app();
    let public = read(&primary, "", "public").await;
    let initial = read(&primary, "os", "archive").await;
    assert_eq!(initial["tables"][SUPPLIERS].as_array().unwrap().len(), 1);

    request(&primary, "", "admin", None, 401).await;
    for action in ["archive", "backup"] {
        request(&primary, "", action, None, 401).await;
        request(&primary, "ed", action, None, 403).await;
    }
    add(&primary, "", supplier(), 401).await;
    add(&primary, "ed", supplier(), 403).await;
    assert_eq!(read(&primary, "os", "archive").await, initial);
    add(&primary, "os", supplier(), 200).await;

    let owner = read(&primary, "os", "admin").await;
    let rows = owner["tables"][SUPPLIERS].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["name"], NAME);
    assert_eq!(rows[1]["phone"], PHONE);
    assert_eq!(rows[1]["note"], NOTE);
    assert_eq!(read(&primary, "", "public").await, public);
    let editor = read(&primary, "ed", "admin").await.to_string();
    for private in [SUPPLIERS, NAME, PHONE, "Catatan internal uji"] {
        assert!(!editor.contains(private));
    }

    let other = tenant_router("pasar-lain", "ot".repeat(20), "el".repeat(20), None);
    request(&other, "os", "admin", None, 401).await;
    request(&other, "os", "archive", None, 401).await;
    add(&other, "os", supplier(), 401).await;
    let other_owner = read(&other, "ot", "admin").await;
    assert_eq!(
        other_owner["tables"][SUPPLIERS],
        initial["tables"][SUPPLIERS]
    );
}

#[tokio::test]
async fn invalid_fields_are_atomic_and_retries_do_not_duplicate_rows() {
    let r = app();
    let before = read(&r, "os", "archive").await;
    for (key, value) in [
        ("name", json!("  ")),
        ("name", json!("a".repeat(161))),
        ("contactPerson", json!(12)),
        ("phone", json!("12++34567890")),
        ("city", json!("A\nB")),
        ("category", json!("Diluar pilihan")),
        ("terms", json!("Diluar pilihan")),
        ("leadTimeDays", json!(1.5)),
        ("leadTimeDays", json!(-1)),
        ("leadTimeDays", json!(366)),
        ("linkedSkus", json!("KOP-01")),
        ("linkedSkus", json!(["KOP-01", " KOP-01"])),
        ("linkedSkus", json!(["INVENTORI-TIDAK-ADA"])),
        ("note", json!("a".repeat(2001))),
    ] {
        let mut data = supplier();
        data[key] = value;
        add(&r, "os", data, 422).await;
        assert_eq!(read(&r, "os", "archive").await, before, "{key}");
    }

    let first = add(&r, "os", supplier(), 200).await;
    assert_eq!(first["revision"], 2);
    assert_eq!(add(&r, "os", supplier(), 200).await, first);
    let saved = read(&r, "os", "archive").await;
    let row = &saved["tables"][SUPPLIERS][1];
    assert_eq!(row["linkedSkus"], json!(["KOP-01"]));
    assert_eq!(row["leadTimeDays"], 3);
    assert!(row["_id"].as_str().unwrap().starts_with("sup-"));
    let mut different = supplier();
    different["city"] = json!("Bogor");
    add(&r, "os", different.clone(), 409).await;
    different["requestId"] = json!("supplier-create-02");
    add(&r, "os", different, 409).await;
    assert_eq!(read(&r, "os", "archive").await, saved);
}

#[tokio::test]
async fn snapshots_restore_supplier_and_preserve_every_domain_table() {
    let path = std::env::temp_dir().join(format!(
        "supplier-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    ));
    fs::create_dir(&path).unwrap();
    let state = path.join("state.json");
    let persistent = || {
        tenant_router(
            "pasar-uji",
            "os".repeat(20),
            "ed".repeat(20),
            Some(state.clone()),
        )
    };

    let origin = app();
    add(&origin, "os", supplier(), 200).await;
    let full = read(&origin, "os", "archive").await;
    let legacy = read(&origin, "os", "backup").await;
    assert_eq!(legacy["tables"][SUPPLIERS], full["tables"][SUPPLIERS]);

    let mut target = persistent();
    let baseline = read(&target, "os", "archive").await;
    let replace = |rev, snapshot: &Value| {
        Some(json!({"revision":rev,"snapshot":snapshot,"sourceReviewed":true,"confirm":"REPLACE"}))
    };
    let preview = request(&target, "os", "check", replace(1, &full), 200).await;
    assert_eq!(preview["counts"][SUPPLIERS], 2);
    request(&target, "os", "import", replace(1, &full), 200).await;
    target = persistent();
    let recovered = read(&target, "os", "archive").await;
    assert_eq!(
        serde_json::to_vec(&recovered).unwrap(),
        serde_json::to_vec(&full).unwrap()
    );
    assert_eq!(
        read(&target, "os", "admin").await["tables"][SUPPLIERS],
        full["tables"][SUPPLIERS]
    );
    request(
        &target,
        "os",
        "rollback",
        Some(json!({"revision":2,"confirm":"ROLLBACK"})),
        200,
    )
    .await;
    assert_eq!(read(&target, "os", "archive").await, baseline);

    let preview = request(&target, "os", "check", replace(3, &legacy), 200).await;
    assert_eq!(preview["legacy"], true);
    request(&target, "os", "import", replace(3, &legacy), 200).await;
    assert_eq!(
        read(&persistent(), "os", "admin").await["tables"][SUPPLIERS],
        full["tables"][SUPPLIERS]
    );
    fs::remove_dir_all(path).unwrap();
}
