use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{fleet::SCOPES, snapshot::MAX, template_router};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn send(
    r: &Router,
    uri: &str,
    auth: Option<&str>,
    body: Option<Value>,
    expected: u16,
) -> Option<Value> {
    let mut req = Request::builder()
        .uri(uri)
        .method(if body.is_some() { "POST" } else { "GET" })
        .header("content-type", "application/json");
    if let Some(tok) = auth {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let resp = r
        .clone()
        .oneshot(
            req.body(body.map_or_else(Body::empty, |v| Body::from(v.to_string())))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let bytes = to_bytes(resp.into_body(), MAX + 65_536).await.unwrap();
    assert_eq!(
        status,
        expected,
        "{uri}: {}",
        String::from_utf8_lossy(&bytes)
    );
    if bytes.is_empty() {
        None
    } else {
        serde_json::from_slice(&bytes).ok()
    }
}

#[tokio::test]
async fn single_template_router_mounts_only_selected_slug_for_all_eight_templates() {
    let ow = "os".repeat(20);
    let ed = "ed".repeat(20);
    let uk = "uk".repeat(20);
    let all: Vec<String> = SCOPES.keys().cloned().collect();
    assert_eq!(all.len(), 8);

    for slug in &all {
        let app = template_router(slug, "staging-t", ow.clone(), ed.clone(), None);
        let health = send(&app, &format!("/v1/{slug}/health"), None, None, 200)
            .await
            .unwrap();
        assert_eq!(health["ok"], true);
        assert_eq!(health["service"], slug.as_str());
        assert_eq!(health["runtime"], "rust");

        send(&app, &format!("/v1/{slug}/public"), None, None, 200).await;
        send(&app, &format!("/v1/{slug}/public"), Some(&uk), None, 401).await;
        send(&app, &format!("/v1/{slug}/archive"), Some(&ow), None, 200).await;
        send(
            &app,
            &format!("/v1/{slug}/check"),
            Some(&ow),
            Some(json!({"revision":1,"tenant":"wrong-tenant","snapshot":{}})),
            403,
        )
        .await;

        // Every other template slug must return 404 on a single-template deployment
        for other in &all {
            if other != slug {
                send(&app, &format!("/v1/{other}/health"), None, None, 404).await;
                send(&app, &format!("/v1/{other}/public"), None, None, 404).await;
            }
        }
    }
}
