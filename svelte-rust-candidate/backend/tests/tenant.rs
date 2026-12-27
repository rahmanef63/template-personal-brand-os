use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{fleet::SCOPES, snapshot::MAX, tenant_router};
use serde_json::{Value, json};
use tower::ServiceExt;
fn app(tenant: &str) -> Router {
    tenant_router(tenant, "oa".repeat(20), "ea".repeat(20), None)
}
async fn call(app: &Router, slug: &str, action: &str, data: Option<Value>, expected: u16) -> Value {
    let req = Request::builder()
        .uri(format!("/v1/{slug}/{action}"))
        .method(if data.is_none() { "GET" } else { "POST" })
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", "oa".repeat(20)))
        .body(data.map_or_else(Body::empty, |d| Body::from(d.to_string())))
        .unwrap();
    let r = app.clone().oneshot(req).await.unwrap();
    let code = r.status().as_u16();
    let raw = to_bytes(r.into_body(), MAX + 65536).await.unwrap();
    let result = serde_json::from_slice(&raw).unwrap();
    assert_eq!(code, expected, "{slug}/{action}");
    result
}
#[tokio::test]
async fn eight_profiles_deny_foreign_or_invalid_scopes_before_replacement() {
    let source = app("ambar");
    let dest = app("biru");
    for slug in SCOPES.keys() {
        let foreign = call(&source, slug, "archive", None, 200).await;
        let original = call(&dest, slug, "archive", None, 200).await;
        assert_eq!(foreign["compositionTenant"], "ambar");
        assert_eq!(original["compositionTenant"], "biru");
        let mut blank = original.clone();
        blank["compositionTenant"] = Value::Null;
        for item in [foreign, blank] {
            for op in ["check", "import"] {
                call(&dest,slug,op,Some(json!({"revision":1,"confirm":"REPLACE","snapshot":item,"sourceReviewed":true})),422).await;
            }
        }
        assert_eq!(call(&dest, slug, "archive", None, 200).await, original);
        let state = call(&dest, slug, "admin", None, 200).await;
        assert_eq!(state["revision"], 1);
        assert_eq!(state["rollback"], false);
    }
}
#[tokio::test]
async fn per_row_tenant_is_checked_even_with_matching_envelope() {
    let api = app("ambar");
    let mut count = 0;
    for slug in SCOPES.keys() {
        let orig = call(&api, slug, "archive", None, 200).await;
        let mut c = orig.clone();
        let Some(threads) = c["tables"]["comment_threads"].as_array_mut() else {
            continue;
        };
        assert!(!threads.is_empty());
        for row in threads {
            row["tenantId"] = json!("biru");
        }
        for op in ["check", "import"] {
            call(
                &api,
                slug,
                op,
                Some(json!({"revision":1,"confirm":"REPLACE","snapshot":c})),
                422,
            )
            .await;
        }
        assert_eq!(call(&api, slug, "archive", None, 200).await, orig);
        count += 1;
    }
    assert_eq!(count, 7);
}
#[tokio::test]
async fn review_counts_equal_length_edits_without_exporting_rows() {
    let api = app("ambar");
    for (slug, scope) in SCOPES.iter() {
        let mut incoming = call(&api, slug, "archive", None, 200).await;
        incoming["tables"]["siteSettings"][0]["siteName"] = json!("Private-Label-Synthetic");
        incoming
            .as_object_mut()
            .unwrap()
            .remove("compositionTenant");
        let body = json!({"revision":1,"confirm":"REPLACE","snapshot":incoming});
        let plan = call(&api, slug, "check", Some(body.clone()), 200).await;
        assert!(!plan.to_string().contains("Private-Label-Synthetic"));
        assert_eq!(plan["review"]["changed"], 1);
        assert_eq!(plan["review"]["unmarkedV2"], true);
        let tables = plan["review"]["tables"].as_array().unwrap();
        assert_eq!(tables.len(), scope.tables.len() + scope.uncovered.len());
        let site = tables.iter().find(|r| r["name"] == "siteSettings").unwrap();
        assert_eq!(site["effect"], "changed");
        assert_eq!(site["before"], site["after"]);
        call(&api, slug, "import", Some(body.clone()), 422).await;
        let mut reviewed = body;
        reviewed["sourceReviewed"] = json!(true);
        call(&api, slug, "import", Some(reviewed), 200).await;
        let saved = call(&api, slug, "archive", None, 200).await;
        assert_eq!(saved["compositionTenant"], "ambar");
        assert_eq!(saved["tables"], incoming["tables"]);
    }
}

#[tokio::test]
async fn unmarked_v1_needs_review_and_preserves_destination_only_tables() {
    let source = app("ambar");
    let dest = app("biru");
    for (slug, scope) in SCOPES.iter() {
        let orig = call(&dest, slug, "archive", None, 200).await;
        let mut old = call(&source, slug, "backup", None, 200).await;
        old["tables"]["siteSettings"][0]["siteName"] = json!("Sumber sintetis");
        let mut body = json!({"revision":1,"tenant":"biru","snapshot":old,"confirm":"REPLACE","requestId":"legacy-approval-01"});
        let check = call(&dest, slug, "check", Some(body.clone()), 200).await;
        assert_eq!(check["legacy"], true);
        assert_eq!(check["review"]["tenant"], "biru");
        assert_eq!(check["review"]["preserved"], scope.uncovered.len());
        call(&dest, slug, "import", Some(body.clone()), 422).await;
        for invalid in [json!(false), json!("true"), Value::Null] {
            body["sourceReviewed"] = invalid;
            call(&dest, slug, "import", Some(body.clone()), 422).await;
        }
        body["sourceReviewed"] = json!(true);
        body["tenant"] = json!("ambar");
        call(&dest, slug, "import", Some(body.clone()), 403).await;
        assert_eq!(orig, call(&dest, slug, "archive", None, 200).await);
        let view = call(&dest, slug, "admin", None, 200).await;
        assert_eq!(view["tenant"], "biru");
        assert_eq!(view["revision"], 1);
        assert_eq!(view["rollback"], false);
        body["tenant"] = json!("biru");
        for _ in 0..2 {
            call(&dest, slug, "import", Some(body.clone()), 200).await;
        }
        let restored = call(&dest, slug, "archive", None, 200).await;
        assert_eq!(
            restored["tables"]["siteSettings"][0]["siteName"],
            "Sumber sintetis"
        );
        for table in &scope.uncovered {
            assert_eq!(orig["tables"][table], restored["tables"][table]);
        }
        let rollback =
            json!({"revision":2,"tenant":"biru","confirm":"ROLLBACK","requestId":"legacy-undo-01"});
        call(&dest, slug, "rollback", Some(rollback), 200).await;
        assert_eq!(orig, call(&dest, slug, "archive", None, 200).await);
    }
}
