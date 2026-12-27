use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{router, snapshot::MAX};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};
use tower::ServiceExt;

fn app(path: Option<PathBuf>) -> Router {
    router("os".repeat(20), "ed".repeat(20), path)
}
async fn request(r: &Router, role: &str, action: &str, payload: Option<Value>, code: u16) -> Value {
    let mut q = Request::builder()
        .uri(format!("/v1/{action}"))
        .method(if payload.is_some() { "POST" } else { "GET" })
        .header("content-type", "application/json");
    if !role.is_empty() {
        q = q.header("authorization", format!("Bearer {}", role.repeat(20)))
    }
    let result = r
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
    assert_eq!(result.status().as_u16(), code, "{role} {action}");
    assert_eq!(result.headers()["cache-control"], "no-store");
    let buf = to_bytes(result.into_body(), MAX + 65536).await.unwrap();
    if code == 413 {
        return Value::Null;
    }
    serde_json::from_slice(&buf).unwrap()
}
async fn read(r: &Router, role: &str, action: &str) -> Value {
    request(r, role, action, None, 200).await
}
async fn post(r: &Router, role: &str, action: &str, data: Value, code: u16) -> Value {
    request(r, role, action, Some(data), code).await
}
fn story(rev: u64, status: &str) -> Value {
    json!({"revision":rev,"slug":"artikel-baru","title":"Lebih dekat","excerpt":"Percakapan", "tag":"Studi", "body":"Teks <b>biasa</b>", "status":status})
}

#[tokio::test]
async fn public_omits_drafts_schedules_and_private_fields() {
    let r = app(None);
    let body = read(&r, "", "public").await;
    assert_eq!(body["posts"].as_array().unwrap().len(), 2);
    assert_eq!(
        read(&r, "os", "admin").await["posts"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    for field in [
        "_id",
        "_creationTime",
        "leads",
        "subscribers",
        "chatMessages",
        "visitorId",
        "demo_posts_",
        ".invalid",
        "scheduled",
        "draft",
        "analyticsId",
    ] {
        assert!(!body.to_string().contains(field), "{field}");
    }
    assert_eq!(read(&r, "", "health").await["runtime"], "rust");
}
#[tokio::test]
async fn roles_deny_anonymous_and_restrict_editor() {
    let r = app(None);
    for role in ["", "xx"] {
        for action in ["backup", "admin"] {
            request(&r, role, action, None, 401).await;
        }
        post(&r, role, "posts", story(1, "draft"), 401).await;
    }
    request(&r, "ed", "backup", None, 403).await;
    for action in ["setup", "check", "import", "rollback"] {
        post(&r, "ed", action, json!({"revision":1}), 403).await;
    }
    let desk = read(&r, "ed", "admin").await;
    assert!(desk["leads"].is_null() && desk["subscribers"].is_null());
    assert_eq!(desk["release"], "local-preview");
    assert_eq!(desk["updates"], "manual");
}
#[tokio::test]
async fn editor_draft_owner_publish_retract_and_revision_conflict() {
    let r = app(None);
    post(&r, "ed", "posts", story(1, "published"), 403).await;
    post(&r, "ed", "posts", story(1, "draft"), 200).await;
    assert!(
        !read(&r, "", "public")
            .await
            .to_string()
            .contains("artikel-baru")
    );
    post(&r, "os", "posts", story(1, "published"), 409).await;
    post(&r, "os", "posts", story(2, "published"), 200).await;
    assert!(
        read(&r, "", "public")
            .await
            .to_string()
            .contains("artikel-baru")
    );
    post(&r, "ed", "posts", story(3, "draft"), 403).await;
    post(&r, "os", "posts", story(3, "draft"), 200).await;
    assert!(
        !read(&r, "", "public")
            .await
            .to_string()
            .contains("artikel-baru")
    );
}
#[tokio::test]
async fn malformed_slug_and_schedule_guard() {
    let r = app(None);
    let old = read(&r, "os", "backup").await;
    let mut input = story(1, "draft");
    let scheduled = old["tables"]["posts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["status"] == "scheduled")
        .unwrap();
    for slug in [
        scheduled["slug"].as_str().unwrap(),
        "../../admin",
        "Bad slug",
        "admin?x",
        "",
    ] {
        input["slug"] = json!(slug);
        post(&r, "os", "posts", input.clone(), 422).await;
    }
    assert_eq!(read(&r, "os", "backup").await, old);
}
#[tokio::test]
async fn setup_validates_brand_and_projects_site() {
    let r = app(None);
    let mut b = json!({"revision":1,"siteName":"Luruh","ownerName":"Laras Putri","ownerRole":"Seniman", "tagline":"Di kota", "seoDescription":"Grafis", "brandColor":"#12345g"});
    post(&r, "os", "setup", b.clone(), 422).await;
    b["brandColor"] = json!("#184634");
    post(&r, "os", "setup", b, 200).await;
    assert_eq!(read(&r, "", "public").await["site"]["ownerInitials"], "LP");
    assert_eq!(read(&r, "os", "admin").await["onboarded"], true);
}
#[tokio::test]
async fn guest_submissions_do_not_leak_and_newsletter_is_idempotent() {
    let r = app(None);
    post(&r, "", "newsletter", json!({"email":"bad"}), 422).await;
    for email in ["reader@local.invalid", "Reader@local.invalid"] {
        assert_eq!(
            post(&r, "", "newsletter", json!({"email":email}), 200).await,
            json!({"ok":true})
        );
    }
    assert_eq!(post(&r,"","contact",json!({"name":"Bila","email":"local@local.invalid","topic":"Produk","message":"Pesan privat"}),200).await,json!({"ok":true}));
    let owner = read(&r, "os", "admin").await;
    assert_eq!(owner["revision"], 3);
    assert_eq!(owner["leads"][0]["message"], "Pesan privat");
    for (role, view) in [("", "public"), ("ed", "admin")] {
        assert!(
            !read(&r, role, view)
                .await
                .to_string()
                .contains("local.invalid")
        );
    }
}
#[tokio::test]
async fn malformed_backup_never_mutates_even_with_confirmation() {
    let r = app(None);
    let old = read(&r, "os", "backup").await;
    for i in 0..11 {
        let mut v = old.clone();
        match i {
            0 => {
                v["tables"].as_object_mut().unwrap().remove("leads");
            }
            1 => v["snapshotVersion"] = json!(2),
            2 => v["tables"]["authSessions"] = json!([]),
            3 => v["tables"]["comments"][0]["postId"] = json!("missing"),
            4 => v["tables"]["chatMessages"][0]["sessionId"] = json!("missing"),
            5 => v["tables"]["posts"][0]["slug"] = old["tables"]["posts"][1]["slug"].clone(),
            6 => v["tables"]["siteSettings"][0]["unknown"] = json!("hidden"),
            7 => v["tables"] = json!({"notion_docs":[],"siteSettings":[]}),
            8 => v["tables"]["services"][0]["featured"] = json!("yes"),
            9 => v["tables"]["posts"][0]["body"] = json!("a".repeat(MAX)),
            _ => v["tables"]["posts"][0]["_id"] = old["tables"]["posts"][1]["_id"].clone(),
        }
        for action in ["check", "import"] {
            post(
                &r,
                "os",
                action,
                json!({"revision":1,"confirm":"REPLACE","snapshot":v}),
                422,
            )
            .await;
        }
        assert_eq!(read(&r, "os", "backup").await, old);
    }
    post(
        &r,
        "os",
        "import",
        json!({"revision":1,"blob":"a".repeat(MAX+17000)}),
        413,
    )
    .await;
    assert_eq!(read(&r, "os", "admin").await["revision"], 1);
}
#[tokio::test]
async fn check_import_restart_and_exact_rollback() {
    let path = std::env::temp_dir().join(format!(
        "brand-store-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path).unwrap();
    let state = path.join("store.json");
    let r = app(Some(state.clone()));
    let old = read(&r, "os", "backup").await;
    let mut incoming = old.clone();
    incoming["tables"]["posts"][0]["title"] = json!("Buku kerja");
    let summary = post(
        &r,
        "os",
        "check",
        json!({"revision":1,"snapshot":incoming}),
        200,
    )
    .await;
    assert_eq!(summary["tables"], 12);
    assert!(summary["manual"].to_string().contains("pbOrders"));
    post(
        &r,
        "os",
        "import",
        json!({"revision":1,"snapshot":incoming}),
        422,
    )
    .await;
    assert!(!state.exists());
    post(
        &r,
        "os",
        "import",
        json!({"revision":1,"sourceReviewed":true,"confirm":"REPLACE","snapshot":incoming}),
        200,
    )
    .await;
    drop(r);
    let r = app(Some(state.clone()));
    assert_eq!(read(&r, "os", "backup").await, incoming);
    post(&r, "os", "rollback", json!({"revision":2}), 422).await;
    post(
        &r,
        "os",
        "rollback",
        json!({"revision":2,"confirm":"ROLLBACK"}),
        200,
    )
    .await;
    assert_eq!(read(&app(Some(state.clone())), "os", "backup").await, old);
    post(
        &r,
        "os",
        "rollback",
        json!({"revision":3,"confirm":"ROLLBACK"}),
        409,
    )
    .await;
    fs::remove_file(state).unwrap();
    fs::remove_dir(path).unwrap();
}
#[tokio::test]
async fn rollback_cannot_erase_later_leads() {
    let r = app(None);
    let v = read(&r, "os", "backup").await;
    post(
        &r,
        "os",
        "import",
        json!({"revision":1,"sourceReviewed":true,"confirm":"REPLACE","snapshot":v}),
        200,
    )
    .await;
    post(
        &r,
        "",
        "contact",
        json!({"name":"Nara","email":"abc@local.invalid","message":"Sesudah impor"}),
        200,
    )
    .await;
    post(
        &r,
        "os",
        "rollback",
        json!({"revision":2,"confirm":"ROLLBACK"}),
        409,
    )
    .await;
    post(
        &r,
        "os",
        "rollback",
        json!({"revision":3,"confirm":"ROLLBACK"}),
        409,
    )
    .await;
    assert_eq!(
        read(&r, "os", "admin").await["leads"][0]["message"],
        "Sesudah impor"
    );
}
#[tokio::test]
async fn storage_failure_keeps_previous_revision() {
    let path = std::env::temp_dir()
        .join(format!("absent-{}", std::process::id()))
        .join("state.json");
    assert!(!path.parent().unwrap().exists());
    let r = app(Some(path));
    post(&r, "os", "posts", story(1, "draft"), 500).await;
    let data = read(&r, "os", "admin").await;
    assert_eq!(data["revision"], 1);
    assert_eq!(data["posts"].as_array().unwrap().len(), 4);
}

#[tokio::test]
async fn creation_cannot_replace_another_story_with_the_same_slug() {
    let r = app(None);
    let original = read(&r, "os", "backup").await;
    let mut data = story(1, "published");
    data["slug"] = original["tables"]["posts"][0]["slug"].clone();
    data["create"] = json!(true);
    post(&r, "os", "posts", data, 409).await;
    assert_eq!(read(&r, "os", "backup").await, original);
}

#[tokio::test]
async fn portal_brand_kit_preserves_optional_fields_and_never_publishes_contacts() {
    let r = app(None);
    let mut settings = json!({"revision":1,"siteName":"Riung","ownerName":"Laras Amara","ownerRole":"Editor","tagline":"Studio","seoDescription":"Studio","brandColor":"#223344","contactEmail":"studio@local.invalid","socials":json!({"github":"sample"}).to_string(),"themePreset":"test"});
    post(&r, "os", "setup", settings.clone(), 200).await;
    settings["revision"] = json!(2);
    settings["socials"] = json!("[]");
    post(&r, "os", "setup", settings.clone(), 422).await;
    settings.as_object_mut().unwrap().remove("socials");
    settings.as_object_mut().unwrap().remove("contactEmail");
    post(&r, "os", "setup", settings, 200).await;
    let snapshot = read(&r, "os", "backup").await;
    assert_eq!(
        snapshot["tables"]["siteSettings"][0]["contactEmail"],
        "studio@local.invalid"
    );
    assert_eq!(
        snapshot["tables"]["siteSettings"][0]["socials"],
        json!({"github":"sample"}).to_string()
    );
    let public = read(&r, "", "public").await.to_string();
    assert!(
        !public.contains("local.invalid")
            && !public.contains("socials")
            && !public.contains("themePreset")
    );
}
#[tokio::test]
async fn future_timestamp_is_private_even_with_published_label() {
    let r = app(None);
    let mut v = read(&r, "os", "backup").await;
    v["tables"]["posts"][0]["publishedAt"] = json!(4102444800000_u64);
    post(
        &r,
        "os",
        "import",
        json!({"revision":1,"sourceReviewed":true,"confirm":"REPLACE","snapshot":v}),
        200,
    )
    .await;
    let public = read(&r, "", "public").await;
    assert!(
        !public
            .to_string()
            .contains(v["tables"]["posts"][0]["slug"].as_str().unwrap())
    );
}

use brand_pilot::fleet::{Archive, PERSONAL, SCOPES};

#[tokio::test]
async fn entire_fleet_restores_each_table_into_empty_domain_then_rolls_back_exactly() {
    let path = std::env::temp_dir().join(format!(
        "cms-fleet-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path).unwrap();
    let state = path.join("state.json");
    let mut r = app(Some(state.clone()));
    let mut total = 0;
    for (id, scope) in SCOPES.iter() {
        let endpoint = |suffix: &str| format!("{id}/{suffix}");
        let original = read(&r, "os", &endpoint("archive")).await;
        assert_eq!(original["templateId"], id.as_str());
        assert_eq!(original["sourceCommit"], scope.commit);
        let tables = original["tables"].as_object().unwrap();
        assert_eq!(tables.len(), scope.tables.len() + scope.uncovered.len());
        for (name, rows) in tables {
            assert!(
                !rows.as_array().unwrap().is_empty(),
                "fixture {id}/{name} must contain data"
            );
        }
        total += tables.len();
        for (role, code) in [("", 401), ("ed", 403)] {
            for action in ["archive", "backup"] {
                request(&r, role, &endpoint(action), None, code).await;
            }
            for action in ["import", "check", "rollback"] {
                post(
                    &r,
                    role,
                    &endpoint(action),
                    json!({"revision":1,"snapshot":original,"confirm":"REPLACE"}),
                    code,
                )
                .await;
            }
        }
        let mut empty = original.clone();
        for v in empty["tables"].as_object_mut().unwrap().values_mut() {
            *v = json!([]);
        }
        let replace = |v: &Value, revision: u64| json!({"revision":revision,"confirm":"REPLACE","snapshot":v,"sourceReviewed":v["snapshotVersion"]==1});
        post(&r, "os", &endpoint("import"), replace(&empty, 1), 200).await;
        assert_eq!(read(&r, "os", &endpoint("archive")).await, empty);
        let summary = post(&r, "os", &endpoint("check"), replace(&original, 2), 200).await;
        for (name, rows) in tables {
            assert_eq!(summary["counts"][name], rows.as_array().unwrap().len());
        }
        post(&r, "os", &endpoint("import"), replace(&original, 2), 200).await;
        r = app(Some(state.clone()));
        let recovered = read(&r, "os", &endpoint("archive")).await;
        assert_eq!(
            serde_json::to_vec(&recovered).unwrap(),
            serde_json::to_vec(&original).unwrap()
        );
        for name in tables.keys() {
            assert_eq!(
                serde_json::to_vec(&recovered["tables"][name]).unwrap(),
                serde_json::to_vec(&original["tables"][name]).unwrap(),
                "{id}/{name}"
            );
        }
        post(
            &r,
            "os",
            &endpoint("rollback"),
            json!({"revision":3,"confirm":"ROLLBACK"}),
            200,
        )
        .await;
        r = app(Some(state.clone()));
        assert_eq!(read(&r, "os", &endpoint("archive")).await, empty);
        post(&r, "os", &endpoint("import"), replace(&original, 4), 200).await;
        let v1 = read(&r, "os", &endpoint("backup")).await;
        let mut change = v1.clone();
        change["tables"]["siteSettings"][0]["siteName"] = json!("Nama v1");
        let detail = post(&r, "os", &endpoint("check"), replace(&change, 5), 200).await;
        assert_eq!(detail["manual"], json!(scope.uncovered));
        post(&r, "os", &endpoint("import"), replace(&change, 5), 200).await;
        let upgraded = read(&r, "os", &endpoint("archive")).await;
        for name in &scope.uncovered {
            assert_eq!(upgraded["tables"][name], original["tables"][name]);
        }
        assert_eq!(read(&r, "os", &endpoint("backup")).await, change);
        post(
            &r,
            "os",
            &endpoint("rollback"),
            json!({"revision":6,"confirm":"ROLLBACK"}),
            200,
        )
        .await;
        assert_eq!(read(&r, "os", &endpoint("archive")).await, original);
    }
    assert_eq!(total, 139);
    for f in fs::read_dir(&path).unwrap() {
        fs::remove_file(f.unwrap().path()).unwrap();
    }
    fs::remove_dir(path).unwrap();
}
#[test]
fn every_table_required_every_profile_pinned_and_field_closed() {
    for id in SCOPES.keys() {
        let a = Archive::fixture(id);
        a.validate(id).unwrap();
        for other in SCOPES.keys().filter(|s| *s != id) {
            assert!(a.validate(other).is_err());
            assert!(
                a.incoming(&json!(Archive::fixture(other).legacy()))
                    .is_err()
            );
        }
        for k in a.tables.keys() {
            let mut bad = a.clone();
            bad.tables.remove(k);
            assert!(bad.validate(id).is_err(), "{k}");
            let mut bad = a.clone();
            bad.tables.get_mut(k).unwrap()[0]["unrecognized"] = json!(0);
            assert!(bad.validate(id).is_err(), "{k}");
        }
    }
}
#[tokio::test]
async fn malformed_v2_and_payment_fixtures_fail_closed_no_checkpoint_or_revision() {
    let r = app(None);
    let v = read(&r, "os", "archive").await;
    for n in 0..15 {
        let mut bad = v.clone();
        match n{
            0=>bad["templateId"]=json!("kreator-studio-os"),
            1=>bad["sourceCommit"]=json!("foreign"),
            2=>bad["tables"]["pbOrders"][0]["items"][0]["qty"]=json!(0),
            3=>bad["tables"]["pbOrders"][0]["buyer"]["email"]=json!(false),
            4=>bad["tables"]["paymentOrders"][0]["amount"]=json!(1),
            5=>bad["tables"]["paymentOrders"][0]["status"]=json!("success"),
            6=>bad["tables"]["paymentOrders"][0]["orderId"]=json!("missing"),
            7=>bad["tables"]["paymentOrders"][0]["snapToken"]=json!("fixture-blocked"),
            8=>bad["tables"]["paymentWebhookEvents"].as_array_mut().unwrap().push(json!({"requestId":"offline-event-1","provider":"doku","eventType":"dup","receivedAt":1024,"processed":true,"payload":{}})),
            9=>bad["tables"]["notion_docs"][0]["kind"]=json!("unknown"),
            10=>bad["tables"]["users"]=json!([]),
            11=>bad["tables"]["pbOrders"][0]["items"][0]["price"]=json!(u64::MAX),
            12=>bad["tables"]["pbOrders"][0]["items"][0]["unexpected"]=json!("x"),
            13=>bad["tables"]["notion_docs"][1]["slug"]=json!("catatan-internal"),
            _=>bad["tables"]["comments"][0]["postId"]=json!("orphan")
        }
        for op in ["check", "import"] {
            post(
                &r,
                "os",
                op,
                json!({"revision":1,"snapshot":bad,"confirm":"REPLACE"}),
                422,
            )
            .await;
        }
        assert_eq!(read(&r, "os", "archive").await, v);
    }
    let desk = read(&r, "os", "admin").await;
    assert_eq!(desk["revision"], 1);
    assert_eq!(desk["rollback"], false);
    for (role, route) in [("", "public"), ("ed", "admin")] {
        let response = read(&r, role, route).await.to_string();
        for marker in [
            "PB-FIXTURE-A",
            "private-buyer",
            "offline-event-1",
            "Catatan privat pemilik",
        ] {
            assert!(!response.contains(marker));
        }
    }
}
#[tokio::test]
async fn simulated_order_reprices_idempotently_and_cannot_set_paid() {
    let r = app(None);
    let d =
        json!({"requestId":"order-attempt-01","slug":"kemasan","qty":3,"price":1,"status":"paid"});
    let (a, b) = tokio::join!(
        post(&r, "", "offline-order", d.clone(), 200),
        post(&r, "", "offline-order", d.clone(), 200)
    );
    assert_eq!(a, b);
    assert_eq!(a, json!({"ok":true}));
    let mut conflicting = d.clone();
    conflicting["qty"] = json!(2);
    post(&r, "", "offline-order", conflicting, 409).await;
    post(
        &r,
        "",
        "offline-order",
        json!({"requestId":"order-attempt-02","slug":"editorial","qty":1}),
        422,
    )
    .await;
    let s = read(&r, "os", "archive").await;
    assert_eq!(s["tables"]["pbOrders"].as_array().unwrap().len(), 2);
    assert_eq!(s["tables"]["paymentOrders"][1]["amount"], 9000000);
    assert_eq!(s["tables"]["paymentOrders"][1]["status"], "pending");
    assert_eq!(read(&r, "os", "admin").await["revision"], 2);
    assert_eq!(read(&r, "os", &format!("{PERSONAL}/archive")).await, s);
}
#[tokio::test]
async fn scoped_agency_creation_publication_stale_revision_and_state_isolation() {
    let r = app(None);
    let pb = read(&r, "os", "archive").await;
    let action = "agency-studio-os/change";
    let draft = json!({"op":"agency.project.create","revision":1,"requestId":"agency-pilot-01","title":"Kota kecil","blurb":"Ruang publik","client":"Penerbit","category":"Desain","slug":"kota-kecil"});
    post(&r, "", action, draft.clone(), 401).await;
    post(&r, "ed", action, draft.clone(), 200).await;
    post(&r, "ed", action, draft.clone(), 200).await;
    assert!(
        !read(&r, "", "agency-studio-os/public")
            .await
            .to_string()
            .contains("kota-kecil")
    );
    let mut live = json!({"op":"agency.project.publish","slug":"kota-kecil","revision":1,"requestId":"agency-pilot-02"});
    post(&r, "ed", action, live.clone(), 403).await;
    post(&r, "os", action, live.clone(), 409).await;
    live["revision"] = json!(2);
    post(&r, "os", action, live.clone(), 200).await;
    post(&r, "os", action, live, 200).await;
    assert!(
        read(&r, "", "agency-studio-os/public")
            .await
            .to_string()
            .contains("portfolio/kota-kecil")
    );
    assert_eq!(
        read(&r, "os", "agency-studio-os/admin").await["revision"],
        3
    );
    assert_eq!(pb, read(&r, "os", "archive").await);
    post(&r, "os", "agency-studio-os/posts", story(3, "draft"), 404).await;
}

mod agency_discussion {
    fn replace(v: &Value, revision: u64) -> Value {
        json!({"revision":revision,"sourceReviewed":true,"confirm":"REPLACE","snapshot":v})
    }
    use super::*;
    const EDIT: &str = "agency-studio-os/change";
    const PUBLIC: &str = "agency-studio-os/public";
    const ADMIN: &str = "agency-studio-os/admin";
    const ARCHIVE: &str = "agency-studio-os/archive";
    const IMPORT: &str = "agency-studio-os/import";
    fn command(op: &str, rev: u64, fields: Value) -> Value {
        let mut c = json!({"op":format!("agency.comment.{op}"),"kind":"portfolio","slug":"ruang-sela","revision":rev,"requestId":format!("ag-discussion-{rev:04}")});
        c.as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        c
    }
    fn approve(rev: u64, key: usize) -> Value {
        command("moderate", rev, json!({"key":key,"status":"approved"}))
    }
    async fn visible(r: &Router, path: &str) -> Vec<Value> {
        read(r, "", PUBLIC).await["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["path"] == path)
            .unwrap()["comments"]
            .as_array()
            .unwrap()
            .clone()
    }
    #[tokio::test]
    async fn author_roles_revision_and_retry() {
        let r = app(None);
        let message = command("add", 1, json!({"body":"  Material kaca  "}));
        post(&r, "", EDIT, message.clone(), 401).await;
        post(&r, "ed", EDIT, message.clone(), 200).await;
        let reply = post(&r, "ed", EDIT, message, 200).await;
        assert_eq!(reply["revision"], 2);
        post(
            &r,
            "ed",
            EDIT,
            command("add", 1, json!({"body":"berbeda"})),
            409,
        )
        .await;
        post(&r, "os", EDIT, approve(1, 1), 409).await;
        post(&r, "ed", EDIT, approve(2, 1), 403).await;
        let editor = read(&r, "ed", ADMIN).await;
        let own = editor["desk"]["comments"].as_array().unwrap();
        assert_eq!(own.len(), 1);
        assert_eq!(own[0]["body"], "Material kaca");
        assert!(editor.get("tables").is_none());
        assert!(visible(&r, "portfolio/ruang-sela").await.is_empty());
        post(&r, "os", EDIT, approve(2, 1), 200).await;
        let public = visible(&r, "portfolio/ruang-sela").await;
        assert_eq!(public.len(), 1);
        for k in [
            "actorId",
            "authorEmail",
            "authorName",
            "aiFlag",
            "tenantId",
            "_id",
            "status",
        ] {
            assert!(public[0].get(k).is_none())
        }
        post(
            &r,
            "os",
            EDIT,
            command("edit", 3, json!({"key":1,"body":"Pemilik lain"})),
            422,
        )
        .await;
        post(
            &r,
            "ed",
            EDIT,
            command("edit", 3, json!({"key":1,"body":"Dinding kaca"})),
            200,
        )
        .await;
        assert!(visible(&r, "portfolio/ruang-sela").await.is_empty());
        post(
            &r,
            "ed",
            EDIT,
            command("remove", 4, json!({"key":1,"confirm":"REMOVE"})),
            200,
        )
        .await;
        assert_eq!(read(&r, "ed", ADMIN).await["desk"]["comments"], json!([]));
    }
    #[tokio::test]
    async fn legacy_parent_without_system_id_thread_and_ancestor_visibility() {
        let r = app(None);
        post(&r, "os", EDIT, approve(1, 0), 200).await;
        post(
            &r,
            "ed",
            EDIT,
            command("add", 2, json!({"body":"Kertas lokal","parent":0})),
            200,
        )
        .await;
        let data = read(&r, "os", ARCHIVE).await;
        let rows = &data["tables"]["comment_threads"];
        assert!(rows[0]["_id"].is_string());
        assert_eq!(rows[0]["_id"], rows[1]["parentId"]);
        assert_eq!(visible(&r, "portfolio/ruang-sela").await.len(), 1);
        post(&r, "os", EDIT, approve(3, 1), 200).await;
        let v = visible(&r, "portfolio/ruang-sela").await;
        assert_eq!(v[1]["depth"], 1);
        assert_eq!(v[1]["parent"], 0);
        post(
            &r,
            "os",
            EDIT,
            command("moderate", 4, json!({"key":0,"status":"spam"})),
            200,
        )
        .await;
        assert!(visible(&r, "portfolio/ruang-sela").await.is_empty());
        post(
            &r,
            "ed",
            EDIT,
            command("add", 5, json!({"body":"anak spam","parent":1})),
            422,
        )
        .await;
        post(&r, "os", EDIT, approve(5, 0), 200).await;
        assert_eq!(visible(&r, "portfolio/ruang-sela").await.len(), 2);
        post(
            &r,
            "ed",
            EDIT,
            command("remove", 6, json!({"key":0,"confirm":"REMOVE"})),
            422,
        )
        .await;
        post(&r, "os", EDIT, command("remove", 6, json!({"key":0})), 422).await;
        post(
            &r,
            "os",
            EDIT,
            command("remove", 6, json!({"key":0,"confirm":"REMOVE"})),
            200,
        )
        .await;
        assert!(visible(&r, "portfolio/ruang-sela").await.is_empty());
        let data = read(&r, "os", ARCHIVE).await;
        assert!(data["tables"]["comment_threads"][0]["deletedAt"].is_u64());
        assert_eq!(data["tables"]["comment_threads"][1]["body"], "Kertas lokal");
        post(&r, "os", EDIT, approve(7, 0), 422).await;
    }
    #[tokio::test]
    async fn closed_threads_block_replies_and_reopen_once() {
        let r = app(None);
        post(&r, "os", EDIT, approve(1, 0), 200).await;
        let close = command("resolve", 2, json!({"key":0,"resolved":true}));
        post(&r, "ed", EDIT, close.clone(), 403).await;
        post(&r, "os", EDIT, close.clone(), 200).await;
        post(&r, "os", EDIT, close, 200).await;
        assert_eq!(visible(&r, "portfolio/ruang-sela").await[0]["reply"], false);
        post(
            &r,
            "ed",
            EDIT,
            command("add", 3, json!({"body":"Pengujian","parent":0})),
            422,
        )
        .await;
        post(
            &r,
            "os",
            EDIT,
            command("resolve", 3, json!({"key":0,"resolved":false})),
            200,
        )
        .await;
        assert_eq!(visible(&r, "portfolio/ruang-sela").await[0]["reply"], true);
    }
    #[tokio::test]
    async fn target_identity_and_cross_profile_guard() {
        let r = app(None);
        let before = read(&r, "os", ARCHIVE).await;
        for f in [
            json!({"body":" "}),
            json!({"body":"a".repeat(2001)}),
            json!({"body":"ok","actorId":"foreign"}),
            json!({"body":"ok","tenantId":"foreign"}),
            json!({"body":"ok","status":"approved"}),
            json!({"body":"ok","targetSubId":"foreign"}),
            json!({"body":"ok","parentId":"foreign"}),
            json!({"body":"ok","parent":0}),
            json!({"body":"ok","kind":"page"}),
            json!({"body":"ok","slug":"rancangan-internal"}),
            json!({"body":"ok","kind":"journal","slug":"proses-belum-terbit"}),
        ] {
            post(&r, "ed", EDIT, command("add", 1, f), 422).await;
        }
        assert_eq!(read(&r, "os", ARCHIVE).await, before);
        post(&r, "os", EDIT, approve(1, 0), 200).await;
        for other in ["lajur-pagi", "menguji-di-kertas"] {
            let kind = if other == "lajur-pagi" {
                "portfolio"
            } else {
                "journal"
            };
            post(
                &r,
                "ed",
                EDIT,
                command(
                    "add",
                    2,
                    json!({"kind":kind,"slug":other,"parent":0,"body":"salah"}),
                ),
                422,
            )
            .await;
            post(
                &r,
                "os",
                EDIT,
                command(
                    "moderate",
                    2,
                    json!({"key":0,"kind":kind,"slug":other,"status":"spam"}),
                ),
                422,
            )
            .await;
            assert!(visible(&r, &format!("{kind}/{other}")).await.is_empty());
        }
        for profile in brand_pilot::fleet::SCOPES
            .keys()
            .filter(|p| p.as_str() != "agency-studio-os")
        {
            let endpoint = format!("{profile}/archive");
            let prev = read(&r, "os", &endpoint).await;
            let action = format!("{profile}/change");
            post(
                &r,
                "ed",
                &action,
                command("add", 1, json!({"body":"test"})),
                403,
            )
            .await;
            post(
                &r,
                "os",
                &format!("{profile}/import"),
                replace(&before, 1),
                422,
            )
            .await;
            assert_eq!(read(&r, "os", &endpoint).await, prev)
        }
    }
    #[tokio::test]
    async fn import_rejects_foreign_tenant_anchor_cycle_or_missing_parent_atomically() {
        let r = app(None);
        let before = read(&r, "os", ARCHIVE).await;
        let mut parent = before["tables"]["comment_threads"][0].clone();
        parent["_id"] = json!("p");
        for bad in [
            json!({"tenantId":"other"}),
            json!({"targetSubId":"anchor","parentId":"p"}),
            json!({"targetId":"lajur-pagi","parentId":"p"}),
            json!({"parentId":"c"}),
            json!({"parentId":"missing"}),
        ] {
            let mut input = before.clone();
            let mut child = parent.clone();
            child["_id"] = json!("c");
            child
                .as_object_mut()
                .unwrap()
                .extend(bad.as_object().unwrap().clone());
            input["tables"]["comment_threads"] = json!([parent, child]);
            post(&r, "os", IMPORT, replace(&input, 1), 422).await;
        }
        assert_eq!(read(&r, "os", ARCHIVE).await, before);
        let mut original = before.clone();
        original["tables"]["comment_threads"][0]
            .as_object_mut()
            .unwrap()
            .remove("status");
        post(&r, "os", IMPORT, replace(&original, 1), 200).await;
        assert!(visible(&r, "portfolio/ruang-sela").await.is_empty());
        assert_eq!(
            read(&r, "os", ADMIN).await["desk"]["comments"][0]["status"],
            "pending"
        );
    }
    #[tokio::test]
    async fn published_journal_withdrawal_and_legacy_v1_preserves_discussion() {
        let r = app(None);
        let target = json!({"kind":"journal","slug":"menguji-di-kertas","body":"Artikel berguna."});
        post(&r, "ed", EDIT, command("add", 1, target), 200).await;
        post(
            &r,
            "os",
            EDIT,
            command(
                "moderate",
                2,
                json!({"kind":"journal","slug":"menguji-di-kertas","key":1,"status":"approved"}),
            ),
            200,
        )
        .await;
        assert_eq!(visible(&r, "journal/menguji-di-kertas").await.len(), 1);
        let old = read(&r, "os", "agency-studio-os/backup").await;
        assert!(old["tables"].get("comment_threads").is_none());
        let prior = read(&r, "os", ARCHIVE).await;
        post(&r, "os", IMPORT, replace(&old, 3), 200).await;
        assert_eq!(read(&r, "os", ARCHIVE).await, prior);
        let withdraw = json!({"op":"agency.article.unpublish","slug":"menguji-di-kertas","requestId":"withdraw-agency-0001","revision":4});
        post(&r, "os", EDIT, withdraw, 200).await;
        assert!(
            !read(&r, "", PUBLIC)
                .await
                .to_string()
                .contains("Artikel berguna.")
        );
        assert!(
            !read(&r, "ed", ADMIN)
                .await
                .to_string()
                .contains("Artikel berguna.")
        );
        let publish = json!({"op":"agency.article.publish","slug":"menguji-di-kertas","requestId":"restore-agency-0001","revision":5});
        post(&r, "os", EDIT, publish, 200).await;
        assert_eq!(visible(&r, "journal/menguji-di-kertas").await.len(), 1);
    }
    #[tokio::test]
    async fn v2_thread_recovery_rollback_restart_and_retry() {
        let dir = std::env::temp_dir().join(format!(
            "agency-restoration-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("state.json");
        let r = app(Some(path.clone()));
        let seed = read(&r, "os", ARCHIVE).await;
        post(&r, "os", EDIT, approve(1, 0), 200).await;
        let msg = command("add", 2, json!({"parent":0,"body":"Uji pemulihan"}));
        post(&r, "ed", EDIT, msg.clone(), 200).await;
        let r = app(Some(path.clone()));
        post(&r, "ed", EDIT, msg, 200).await;
        let original = read(&r, "os", ARCHIVE).await;
        let restored = post(&r, "os", IMPORT, replace(&seed, 3), 200).await;
        assert_eq!(restored["revision"], 4);
        assert_eq!(read(&r, "os", ARCHIVE).await, seed);
        let r = app(Some(path.clone()));
        post(
            &r,
            "os",
            "agency-studio-os/rollback",
            json!({"revision":4,"confirm":"ROLLBACK"}),
            200,
        )
        .await;
        let r = app(Some(path.clone()));
        assert_eq!(
            serde_json::to_vec(&read(&r, "os", ARCHIVE).await).unwrap(),
            serde_json::to_vec(&original).unwrap()
        );
        fs::remove_file(path.with_extension("agency-studio-os.json")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

// Two synthetic 4x4 tiles (opaque WebP). The browser tests also cover ICC + alpha.
const TILE: &str = "524946463a00000057454250565038202e000000d001009d012a0400040001402225a00274ba01f80003b000fef09b43ff29545aa6df27ff6d0feb43fad0ffb20000";
const TILE2: &str = "524946462c0000005745425056503820200000005001009d012a0400040001402225004e80280000fef5b7fabfe22d2dcdd30000";
fn tile(rev: u64, target: &str) -> Value {
    json!({"target":target,"tenant":"studio","revision":rev,"image":TILE,"requestId":format!("media-request-{rev}")})
}
async fn image_request(r: &Router, url: &str, role: &str, code: u16) -> Vec<u8> {
    let res = r
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/v1{url}"))
                .header("authorization", format!("Bearer {}", role.repeat(20)))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status().as_u16(), code);
    assert_eq!(res.headers()["cache-control"], "no-store");
    if code == 200 {
        assert_eq!(res.headers()["content-type"], "image/webp");
        assert_eq!(res.headers()["x-content-type-options"], "nosniff");
    }
    to_bytes(res.into_body(), MAX).await.unwrap().to_vec()
}
#[tokio::test]
async fn media_owner_retry_dedup_remove_and_last_reference() {
    let r = app(None);
    let d = tile(1, "logoUrl");
    post(&r, "", "media", d.clone(), 401).await;
    post(&r, "ed", "media", d.clone(), 403).await;
    post(&r, "os", "agency-studio-os/media", d.clone(), 404).await;
    let receipt = post(&r, "os", "media", d.clone(), 200).await;
    assert_eq!(receipt, post(&r, "os", "media", d, 200).await);
    post(&r, "os", "media", tile(1, "faviconUrl"), 409).await;
    post(&r, "os", "media", tile(2, "faviconUrl"), 200).await;
    let a = read(&r, "os", "archive").await;
    assert_eq!(a["media"].as_object().unwrap().len(), 1);
    let url = a["tables"]["siteSettings"][0]["logoUrl"].as_str().unwrap();
    let mut removal = tile(3, "logoUrl");
    removal["image"] = Value::Null;
    post(&r, "os", "media", removal, 200).await;
    assert_eq!(image_request(&r, url, "", 200).await.len(), TILE.len() / 2);
    post(
        &r,
        "os",
        "brand",
        json!({"revision":4,"kit":{"faviconUrl":"https://example.invalid/icon"}}),
        200,
    )
    .await;
    image_request(&r, url, "os", 404).await;
    assert!(read(&r, "os", "archive").await.get("media").is_none());
}
#[tokio::test]
async fn media_validation_never_partially_updates() {
    let r = app(None);
    let original = read(&r, "os", "archive").await;
    for hex in [
        "",
        "abcd",
        "not-an-image",
        &TILE[..TILE.len() - 4],
        &TILE.replace("9d012a", "000000"),
        &TILE.replace("04000400", "00100400"),
        &"aa".repeat(262145),
    ] {
        let mut d = tile(1, "logoUrl");
        d["image"] = json!(hex);
        post(&r, "os", "media", d, 422).await;
    }
    post(&r, "os", "media", tile(1, "analyticsId"), 422).await;
    post(&r, "os", "media", tile(1, "portfolio"), 422).await;
    post(
        &r,
        "os",
        "brand",
        json!({"kit":{"logoUrl":"/media/bad/ghost.webp"},"revision":1}),
        422,
    )
    .await;
    assert_eq!(original, read(&r, "os", "archive").await)
}
#[tokio::test]
async fn media_access_tracks_publication_and_retraction() {
    let r = app(None);
    let mut s = story(1, "draft");
    s["image"] = json!(TILE);
    s["tenant"] = json!("studio");
    s["requestId"] = json!("draft-upload-1");
    post(&r, "ed", "posts", s, 200).await;
    let a = read(&r, "os", "archive").await;
    let url = a["tables"]["posts"][0]["cover"].as_str().unwrap();
    image_request(&r, url, "ed", 200).await;
    image_request(&r, url, "", 404).await;
    post(&r, "ed", "posts", story(2, "published"), 403).await;
    post(&r, "os", "posts", story(2, "published"), 200).await;
    image_request(&r, url, "", 200).await;
    post(&r, "os", "posts", story(3, "draft"), 200).await;
    image_request(&r, url, "", 404).await;
}
#[tokio::test]
async fn media_tenant_binding_even_with_identical_image() {
    let r = app(None);
    let b = brand_pilot::tenant_router("kedua", "os".repeat(20), "ed".repeat(20), None);
    let mut d = tile(1, "profileImageUrl");
    post(&r, "os", "media", d.clone(), 200).await;
    post(&b, "os", "media", d.clone(), 403).await;
    d["tenant"] = json!("kedua");
    post(&b, "os", "media", d, 200).await;
    let a = read(&r, "os", "archive").await;
    let orig = read(&b, "os", "archive").await;
    for (src, dst) in [(&a, &b), (&orig, &r)] {
        let url = src["tables"]["siteSettings"][0]["profileImageUrl"]
            .as_str()
            .unwrap();
        image_request(dst, url, "os", 404).await;
        for op in ["check", "import"] {
            post(
                dst,
                "os",
                op,
                json!({"revision":2,"snapshot":src,"confirm":"REPLACE"}),
                422,
            )
            .await;
        }
    }
    let legacy = read(&r, "os", "backup").await;
    post(
        &b,
        "os",
        "import",
        json!({"revision":2,"snapshot":legacy,"sourceReviewed":true,"confirm":"REPLACE"}),
        422,
    )
    .await;
    assert_eq!(read(&b, "os", "archive").await, orig);
}
#[tokio::test]
async fn media_restore_rejects_missing_modified_or_detached_bytes() {
    let r = app(None);
    post(&r, "os", "media", tile(1, "logoUrl"), 200).await;
    let a = read(&r, "os", "archive").await;
    let key = a["tables"]["siteSettings"][0]["logoUrl"].as_str().unwrap();
    for mut v in [Value::Null, json!(TILE2), json!("broken")] {
        let mut bad = a.clone();
        if v.is_null() {
            bad.as_object_mut().unwrap().remove("media");
        } else {
            bad["media"][key] = v.take()
        }
        post(
            &r,
            "os",
            "import",
            json!({"revision":2,"snapshot":bad,"confirm":"REPLACE"}),
            422,
        )
        .await;
    }
    let mut orphan = a.clone();
    orphan["tables"]["siteSettings"][0]["logoUrl"] = json!("");
    post(
        &r,
        "os",
        "check",
        json!({"revision":2,"snapshot":orphan}),
        422,
    )
    .await;
    assert_eq!(read(&r, "os", "archive").await, a);
}
#[tokio::test]
async fn media_restore_rollback_and_restart() {
    let path = std::env::temp_dir().join(format!("pb-test-media-{}.json", std::process::id()));
    let new = || app(Some(path.clone()));
    let r = new();
    post(&r, "os", "media", tile(1, "logoUrl"), 200).await;
    let a = read(&r, "os", "archive").await;
    let v1 = read(&r, "os", "backup").await;
    assert!(v1.get("media").is_none());
    post(
        &r,
        "os",
        "import",
        json!({"revision":2,"snapshot":v1,"sourceReviewed":true,"confirm":"REPLACE"}),
        200,
    )
    .await;
    assert_eq!(read(&new(), "os", "archive").await, a);
    let mut other = tile(3, "logoUrl");
    other["image"] = json!(TILE2);
    post(&r, "os", "media", other, 200).await;
    let b = read(&r, "os", "archive").await;
    post(
        &r,
        "os",
        "import",
        json!({"revision":4,"snapshot":a,"confirm":"REPLACE"}),
        200,
    )
    .await;
    assert_eq!(read(&new(), "os", "archive").await, a);
    post(
        &new(),
        "os",
        "rollback",
        json!({"revision":5,"confirm":"ROLLBACK"}),
        200,
    )
    .await;
    assert_eq!(read(&new(), "os", "archive").await, b);
    fs::remove_file(path).unwrap();
}
