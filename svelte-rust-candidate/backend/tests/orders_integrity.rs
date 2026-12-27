use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{
    fleet::{Archive, PERSONAL},
    snapshot::MAX,
    tenant_router,
};
use serde_json::{Value, json};
use tower::ServiceExt;

const LIMIT: u64 = 9_007_199_254_740_991;

async fn call(app: &Router, slug: &str, action: &str, data: Option<Value>, expected: u16) -> Value {
    let req = Request::builder()
        .uri(format!("/v1/{slug}/{action}"))
        .method(if data.is_some() { "POST" } else { "GET" })
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", "os".repeat(20)))
        .body(data.map_or_else(Body::empty, |v| Body::from(v.to_string())))
        .unwrap();
    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status().as_u16(), expected, "{slug}/{action}");
    let bytes = to_bytes(response.into_body(), MAX + 65_536).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

// Keep both sides consistent so these cases cannot fail on a simple amount mismatch.
fn priced(seed: &Value, table: &str, lines: &[(u64, u64)]) -> Value {
    let mut archive = seed.clone();
    let order = &mut archive["tables"][table][0];
    let mut items = Vec::new();
    let mut total = 0;
    for &(price, qty) in lines {
        let mut item = order["items"][0].clone();
        item["price"] = json!(price);
        item["priceLabel"] = json!(format!("Rp {price}"));
        item["qty"] = json!(qty);
        items.push(item);
        total += price * qty;
    }
    order["items"] = json!(items);
    order["totalLabel"] = json!(format!("Rp {total}"));
    archive["tables"]["paymentOrders"][0]["amount"] = json!(total);
    archive
}

#[tokio::test]
async fn safe_limit_round_trips_and_unsafe_matched_totals_preserve_the_checkpoint() {
    let app = tenant_router("studio", "os".repeat(20), "ed".repeat(20), None);
    for (slug, table) in [
        (PERSONAL, "pbOrders"),
        ("kreator-studio-os", "kreatorOrders"),
        ("wirausaha-os", "wirausahaOrders"),
    ] {
        let seed = call(&app, slug, "archive", None, 200).await;
        let safe = priced(&seed, table, &[(LIMIT / 2, 2), (1, 1)]);
        let body = json!({"revision":1,"snapshot":safe,"confirm":"REPLACE"});
        let report = call(&app, slug, "check", Some(body.clone()), 200).await;
        assert_eq!(report["revision"], 1);
        let saved = call(&app, slug, "import", Some(body), 200).await;
        assert_eq!(saved["revision"], 2);
        assert_eq!(call(&app, slug, "archive", None, 200).await, safe);

        // A single price, a multiplication, or only the running sum exceeds the limit.
        for bad in [
            priced(&seed, table, &[(LIMIT + 1, 1)]),
            priced(&seed, table, &[(LIMIT.div_ceil(2), 2)]),
            priced(&seed, table, &[(LIMIT, 1), (1, 1)]),
        ] {
            let body = json!({"revision":2,"snapshot":bad,"confirm":"REPLACE"});
            for action in ["check", "import"] {
                call(&app, slug, action, Some(body.clone()), 422).await;
                assert_eq!(call(&app, slug, "archive", None, 200).await, safe);
                let desk = call(&app, slug, "admin", None, 200).await;
                assert_eq!(desk["revision"], 2);
                assert_eq!(desk["rollback"], true);
            }
        }
        let undo = json!({"revision":2,"confirm":"ROLLBACK"});
        let restored = call(&app, slug, "rollback", Some(undo), 200).await;
        assert_eq!(restored["revision"], 3);
        assert_eq!(call(&app, slug, "archive", None, 200).await, seed);
        assert_eq!(
            call(&app, slug, "admin", None, 200).await["rollback"],
            false
        );
    }
}

#[test]
fn personal_v1_preserves_a_maximum_price_order_and_payment() {
    let seed = Archive::fixture(PERSONAL);
    let full = priced(&json!(seed), "pbOrders", &[(LIMIT, 1)]);
    let (current, _) = seed.incoming(&full).unwrap();
    let mut legacy = seed.legacy();
    legacy.exported_at += 1;
    let (restored, report) = current.incoming(&json!(legacy)).unwrap();
    assert_eq!(report["legacy"], true);
    assert_eq!(restored.exported_at, legacy.exported_at);
    for table in ["pbOrders", "paymentOrders"] {
        assert_eq!(restored.tables[table], current.tables[table]);
    }
}
