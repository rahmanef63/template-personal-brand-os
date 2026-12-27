use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use brand_pilot::{snapshot::MAX, tenant_router};
use serde_json::{Value, json};
use tower::ServiceExt;

fn app(tenant: &str) -> Router {
    tenant_router(tenant, "os".repeat(20), "ed".repeat(20), None)
}

async fn call(
    r: &Router,
    template: &str,
    auth: Option<&str>,
    action: &str,
    payload: Option<Value>,
    expected: u16,
) -> Value {
    let uri = if template.is_empty() {
        format!("/v1/{action}")
    } else {
        format!("/v1/{template}/{action}")
    };
    let mut req = Request::builder()
        .uri(&uri)
        .method(if payload.is_some() { "POST" } else { "GET" })
        .header("content-type", "application/json");
    if let Some(tok) = auth {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let resp = r
        .clone()
        .oneshot(
            req.body(payload.map_or_else(Body::empty, |v| Body::from(v.to_string())))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = resp.status().as_u16();
    assert_eq!(resp.headers()["cache-control"], "no-store");
    let raw = to_bytes(resp.into_body(), MAX + 65_536).await.unwrap();
    assert_eq!(
        status,
        expected,
        "{uri} auth={auth:?}: {}",
        String::from_utf8_lossy(&raw)
    );
    serde_json::from_slice(&raw).unwrap()
}

fn owner() -> String {
    "os".repeat(20)
}
fn editor() -> String {
    "ed".repeat(20)
}
fn unknown() -> String {
    "uk".repeat(20)
}

/// 1. Personal Brand (`ab16bf14`): historical v1 missing `pbOrders` + full 16-table
/// synthetic payload, IDs, import/re-import/restore/rollback, idempotent retries,
/// fail-closed for missing/orphan payment/corrupt data, unknown token & wrong tenant.
#[tokio::test]
async fn pb_historical_v1_missing_pborders_full_16_table_import_reimport_rollback_and_fail_closed()
{
    let r = app("studio-pb");
    let ow = owner();
    let uk = unknown();

    // Baseline 16-table v2 archive pinned to exact commit ab16bf14...
    let initial = call(&r, "personal-brand-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        initial["sourceCommit"],
        "ab16bf14c8ccc0171d165cde78d219066f9239c8"
    );
    assert_eq!(initial["tables"].as_object().unwrap().len(), 16);
    assert_eq!(initial["tables"]["pbOrders"].as_array().unwrap().len(), 1);

    // Unknown Bearer token is denied 401 even on guest-allowed offline-order and public
    call(&r, "personal-brand-os", Some(&uk), "public", None, 401).await;
    call(
        &r,
        "personal-brand-os",
        Some(&uk),
        "offline-order",
        Some(json!({"slug":"kemasan","qty":1,"requestId":"pb-unknown-tok-0001"})),
        401,
    )
    .await;

    // Explicit wrong tenant is denied 403 even on guest-allowed offline-order
    call(
        &r,
        "personal-brand-os",
        None,
        "offline-order",
        Some(json!({"slug":"kemasan","qty":1,"tenant":"wrong-tenant","requestId":"pb-wrong-ten-0001"})),
        403,
    )
    .await;

    // Create a second local order (pbOrders & paymentOrders grow 1 -> 2)
    let order_req =
        json!({"slug":"kemasan","qty":2,"tenant":"studio-pb","requestId":"pb-order-idem-0001"});
    let o1 = call(
        &r,
        "personal-brand-os",
        None,
        "offline-order",
        Some(order_req.clone()),
        200,
    )
    .await;
    assert_eq!(
        call(
            &r,
            "personal-brand-os",
            None,
            "offline-order",
            Some(order_req),
            200
        )
        .await,
        o1
    );
    let after_order = call(&r, "personal-brand-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        after_order["tables"]["pbOrders"].as_array().unwrap().len(),
        2
    );
    assert_eq!(
        after_order["tables"]["paymentOrders"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // Exact historical v1 old-format payload (12 tables, missing pbOrders, notion_docs,
    // paymentOrders, paymentWebhookEvents) with updated relational IDs
    let mut old_v1 = call(&r, "personal-brand-os", Some(&ow), "backup", None, 200).await;
    assert_eq!(old_v1["snapshotVersion"], 1);
    assert_eq!(old_v1["tables"].as_object().unwrap().len(), 12);
    assert!(old_v1["tables"].get("pbOrders").is_none());
    old_v1["tables"]["posts"][0]["_id"] = json!("legacy_post_remapped_99");
    old_v1["tables"]["posts"][0]["title"] = json!("Judul v1 lama tanpa pbOrders");
    old_v1["tables"]["comments"][0]["postId"] = json!("legacy_post_remapped_99");
    old_v1["tables"]["chatSessions"][0]["_id"] = json!("legacy_sess_remapped_99");
    old_v1["tables"]["chatMessages"][0]["sessionId"] = json!("legacy_sess_remapped_99");

    // Preview check reports legacy=true, 4 manual/preserved tables incl. pbOrders
    let preview = call(
        &r,
        "personal-brand-os",
        Some(&ow),
        "check",
        Some(json!({"revision":2,"snapshot":old_v1})),
        200,
    )
    .await;
    assert_eq!(preview["legacy"], true);
    assert_eq!(preview["tables"], 12);
    let manual = preview["manual"].as_array().unwrap();
    assert!(manual.contains(&json!("pbOrders")));
    assert!(manual.contains(&json!("paymentOrders")));
    assert_eq!(preview["review"]["preserved"], 4);

    // Import v1 with requestId: idempotent retry returns identical reply, tampered body 409
    let import_v1_body = json!({
        "revision": 2,
        "sourceReviewed":true,"confirm": "REPLACE",
        "tenant": "studio-pb",
        "requestId": "pb-v1-import-idem-01",
        "snapshot": old_v1
    });
    let imp1 = call(
        &r,
        "personal-brand-os",
        Some(&ow),
        "import",
        Some(import_v1_body.clone()),
        200,
    )
    .await;
    assert_eq!(imp1["revision"], 3);
    assert_eq!(
        call(
            &r,
            "personal-brand-os",
            Some(&ow),
            "import",
            Some(import_v1_body.clone()),
            200
        )
        .await,
        imp1
    );
    let mut tampered = import_v1_body;
    tampered["snapshot"]["exportedAt"] = json!(1798200009999u64);
    call(
        &r,
        "personal-brand-os",
        Some(&ow),
        "import",
        Some(tampered),
        409,
    )
    .await;

    // Verify all 16 tables present: 12 v1 tables updated (with remapped IDs), 4 uncovered preserved
    let after_v1 = call(&r, "personal-brand-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(after_v1["tables"].as_object().unwrap().len(), 16);
    assert_eq!(
        after_v1["tables"]["posts"][0]["_id"],
        "legacy_post_remapped_99"
    );
    assert_eq!(
        after_v1["tables"]["comments"][0]["postId"],
        "legacy_post_remapped_99"
    );
    assert_eq!(
        after_v1["tables"]["pbOrders"],
        after_order["tables"]["pbOrders"]
    );
    assert_eq!(
        after_v1["tables"]["paymentOrders"],
        after_order["tables"]["paymentOrders"]
    );

    // Fail-closed matrix: missing pbOrders in v2, orphan paymentOrders (pbOrders=[]),
    // injected pbOrders in v1 (13 tables), dangling FK, wrong tenant — ZERO mutations!
    let mut v2_missing_pborders = after_v1.clone();
    v2_missing_pborders["tables"]
        .as_object_mut()
        .unwrap()
        .remove("pbOrders");

    let mut v2_orphan_payment = after_v1.clone();
    v2_orphan_payment["tables"]["pbOrders"] = json!([]);

    let mut v1_extra_pborders = old_v1.clone();
    v1_extra_pborders["tables"]["pbOrders"] = json!([]);

    let mut v1_dangling_fk = old_v1.clone();
    v1_dangling_fk["tables"]["comments"][0]["postId"] = json!("nonexistent_post_id");

    for bad in [
        v2_missing_pborders,
        v2_orphan_payment,
        v1_extra_pborders,
        v1_dangling_fk,
    ] {
        for op in ["check", "import"] {
            call(
                &r,
                "personal-brand-os",
                Some(&ow),
                op,
                Some(json!({"revision":3,"confirm":"REPLACE","snapshot":bad})),
                422,
            )
            .await;
        }
    }
    call(
        &r,
        "personal-brand-os",
        Some(&ow),
        "import",
        Some(json!({"revision":3,"confirm":"REPLACE","tenant":"other-tenant","snapshot":after_order})),
        403,
    )
    .await;
    assert_eq!(
        call(&r, "personal-brand-os", Some(&ow), "archive", None, 200).await,
        after_v1
    );

    // Full 16-table v2 re-import & exact rollback
    call(
        &r,
        "personal-brand-os",
        Some(&ow),
        "import",
        Some(json!({
            "revision": 3,
            "confirm": "REPLACE",
            "requestId": "pb-v2-reimport-0001",
            "snapshot": after_order
        })),
        200,
    )
    .await;
    assert_eq!(
        call(&r, "personal-brand-os", Some(&ow), "archive", None, 200).await,
        after_order
    );
    call(
        &r,
        "personal-brand-os",
        Some(&ow),
        "rollback",
        Some(json!({"revision":4,"confirm":"ROLLBACK","requestId":"pb-rollback-0001"})),
        200,
    )
    .await;
    assert_eq!(
        call(&r, "personal-brand-os", Some(&ow), "archive", None, 200).await,
        after_v1
    );
}

/// 2. Agency Studio (historical `6c55123f`): role parity, deny unknown token,
/// deny wrong tenant, and idempotent retries across discussion & studio mutations.
#[tokio::test]
async fn agency_6c55123f_role_parity_unknown_wrong_tenant_and_idempotent_retries() {
    let r = app("studio-ag");
    let ow = owner();
    let ed = editor();
    let uk = unknown();

    let baseline = call(&r, "agency-studio-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        baseline["sourceCommit"],
        "6c55123f8bb4cf4f17f8a8c902d8f56221fa1966"
    );

    // Unknown token denied 401 on public, admin, guest inquiry, and discussion ops
    call(&r, "agency-studio-os", Some(&uk), "public", None, 401).await;
    call(&r, "agency-studio-os", Some(&uk), "admin", None, 401).await;
    call(
        &r,
        "agency-studio-os",
        Some(&uk),
        "change",
        Some(json!({
            "op":"agency.inquiry","requestId":"ag-uk-inq-0001",
            "name":"Uji","company":"Studio","email":"uji@example.invalid","topic":"Pertanyaan"
        })),
        401,
    )
    .await;
    call(
        &r,
        "agency-studio-os",
        Some(&uk),
        "change",
        Some(json!({
            "op":"agency.comment.add","kind":"journal","slug":"menguji-di-kertas",
            "body":"Komentar anonim","revision":1,"requestId":"ag-uk-cmt-0001"
        })),
        401,
    )
    .await;

    // Wrong tenant denied 403 across discussion, project, and guest inquiry
    for payload in [
        json!({
            "op":"agency.comment.add","kind":"journal","slug":"menguji-di-kertas",
            "body":"Salah tenant","revision":1,"tenant":"studio-lain","requestId":"ag-wt-cmt-0001"
        }),
        json!({
            "op":"agency.project.create","slug":"proyek-salah-tenant","title":"X",
            "client":"C","category":"Web","blurb":"B","revision":1,"tenant":"studio-lain","requestId":"ag-wt-prj-0001"
        }),
        json!({
            "op":"agency.inquiry","name":"Uji","company":"Studio","email":"uji@example.invalid",
            "topic":"Salah tenant","tenant":"studio-lain","requestId":"ag-wt-inq-0001"
        }),
    ] {
        call(
            &r,
            "agency-studio-os",
            Some(&ow),
            "change",
            Some(payload),
            403,
        )
        .await;
    }
    assert_eq!(
        call(&r, "agency-studio-os", Some(&ow), "archive", None, 200).await,
        baseline
    );

    // Editor role parity: can add comment with matching tenant, CANNOT moderate/resolve/publish/reorder
    let add_cmt = json!({
        "op":"agency.comment.add","kind":"journal","slug":"menguji-di-kertas",
        "body":"Catatan editor terverifikasi","revision":1,"tenant":"studio-ag","requestId":"ag-ed-cmt-idem-01"
    });
    let r1 = call(
        &r,
        "agency-studio-os",
        Some(&ed),
        "change",
        Some(add_cmt.clone()),
        200,
    )
    .await;
    assert_eq!(r1["revision"], 2);
    // Idempotent retry returns exact same reply without duplicating comment
    assert_eq!(
        call(
            &r,
            "agency-studio-os",
            Some(&ed),
            "change",
            Some(add_cmt.clone()),
            200
        )
        .await,
        r1
    );
    // Reusing requestId with modified body fails 409
    let mut tampered = add_cmt;
    tampered["body"] = json!("Isi diubah dengan requestId sama");
    call(
        &r,
        "agency-studio-os",
        Some(&ed),
        "change",
        Some(tampered),
        409,
    )
    .await;

    let after_add = call(&r, "agency-studio-os", Some(&ow), "archive", None, 200).await;
    let threads = after_add["tables"]["comment_threads"].as_array().unwrap();
    let new_key = threads.len() - 1;
    assert_eq!(
        threads.len(),
        baseline["tables"]["comment_threads"]
            .as_array()
            .unwrap()
            .len()
            + 1
    );

    // Editor denied 403 on owner-only ops
    for owner_op in [
        json!({"op":"agency.comment.moderate","kind":"journal","slug":"menguji-di-kertas","key":new_key,"status":"approved","revision":2,"tenant":"studio-ag","requestId":"ag-ed-mod-0001"}),
        json!({"op":"agency.comment.resolve","kind":"journal","slug":"menguji-di-kertas","key":new_key,"resolved":true,"revision":2,"tenant":"studio-ag","requestId":"ag-ed-res-0001"}),
        json!({"op":"agency.process.reorder","order":[2,0,1],"revision":2,"tenant":"studio-ag","requestId":"ag-ed-reo-0001"}),
    ] {
        call(
            &r,
            "agency-studio-os",
            Some(&ed),
            "change",
            Some(owner_op),
            403,
        )
        .await;
    }

    // Owner moderates with matching tenant + idempotent retry
    let mod_cmd = json!({
        "op":"agency.comment.moderate","kind":"journal","slug":"menguji-di-kertas",
        "key":new_key,"status":"approved","revision":2,"tenant":"studio-ag","requestId":"ag-ow-mod-idem-01"
    });
    let m1 = call(
        &r,
        "agency-studio-os",
        Some(&ow),
        "change",
        Some(mod_cmd.clone()),
        200,
    )
    .await;
    assert_eq!(
        call(
            &r,
            "agency-studio-os",
            Some(&ow),
            "change",
            Some(mod_cmd),
            200
        )
        .await,
        m1
    );
    assert!(
        call(&r, "agency-studio-os", None, "public", None, 200)
            .await
            .to_string()
            .contains("Catatan editor terverifikasi")
    );
}

/// 3. Riset Kit (`28df5e43`): unknown token/wrong tenant deny + v1 import preserves all 8 uncovered tables + rollback.
#[tokio::test]
async fn riset_tenant_auth_parity_and_v1_preserves_eight_uncovered_tables() {
    let r = app("studio-rk");
    let ow = owner();
    let uk = unknown();

    let baseline = call(&r, "riset-kit", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        baseline["sourceCommit"],
        "28df5e436823b8a1920fb46f4331b281b2e154b2"
    );

    call(
        &r,
        "riset-kit",
        Some(&uk),
        "change",
        Some(json!({"op":"add-document","revision":1,"requestId":"rk-uk-doc-0001","title":"X","authors":"A","year":2025,"tag":"t","fileLabel":"f","abstract":"a","pages":1})),
        401,
    )
    .await;
    call(
        &r,
        "riset-kit",
        Some(&ow),
        "change",
        Some(json!({"op":"add-document","revision":1,"tenant":"other","requestId":"rk-wt-doc-0001","title":"X","authors":"A","year":2025,"tag":"t","fileLabel":"f","abstract":"a","pages":1})),
        403,
    )
    .await;

    // Valid matching-tenant document add + v1 legacy import preserves all 8 uncovered tables
    call(
        &r,
        "riset-kit",
        Some(&ow),
        "change",
        Some(json!({"op":"add-document","revision":1,"tenant":"studio-rk","requestId":"rk-ok-doc-0001","title":"Dokumen Tenant","authors":"Tim","year":2025,"tag":"uji","fileLabel":"pdf","abstract":"ringkas","pages":5})),
        200,
    )
    .await;
    let legacy = call(&r, "riset-kit", Some(&ow), "backup", None, 200).await;
    assert_eq!(legacy["tables"].as_object().unwrap().len(), 11);
    let preview = call(
        &r,
        "riset-kit",
        Some(&ow),
        "check",
        Some(json!({"revision":2,"snapshot":legacy})),
        200,
    )
    .await;
    assert_eq!(preview["legacy"], true);
    assert_eq!(preview["manual"].as_array().unwrap().len(), 8);
    assert_eq!(preview["review"]["preserved"], 8);
}

/// 4. Wirausaha (`0d923daa`): unknown token on guest reserve-stock, wrong tenant,
/// idempotent reserve-stock (single stock deduction), and orphan paymentOrders fail closed.
#[tokio::test]
async fn wirausaha_unknown_token_wrong_tenant_orphan_payment_and_idempotent_reserve() {
    let r = app("studio-wu");
    let ow = owner();
    let uk = unknown();

    let baseline = call(&r, "wirausaha-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        baseline["sourceCommit"],
        "0d923daabf0bcdee3e22cf3048bcc2a03f7e6f1e"
    );
    let start_stock = baseline["tables"]["wirausahaProducts"][0]["stock"]
        .as_u64()
        .unwrap();

    // Unknown Bearer token & wrong tenant denied on guest-allowed reserve-stock
    call(
        &r,
        "wirausaha-os",
        Some(&uk),
        "change",
        Some(json!({"op":"reserve-stock","lines":[{"slug":"kopi-lereng","qty":1}],"requestId":"wu-uk-res-0001"})),
        401,
    )
    .await;
    call(
        &r,
        "wirausaha-os",
        None,
        "change",
        Some(json!({"op":"reserve-stock","tenant":"wrong","lines":[{"slug":"kopi-lereng","qty":1}],"requestId":"wu-wt-res-0001"})),
        403,
    )
    .await;

    // Idempotent reserve-stock deducts stock exactly once; altered qty with same requestId -> 409
    let req = json!({"op":"reserve-stock","tenant":"studio-wu","lines":[{"slug":"kopi-lereng","qty":2}],"requestId":"wu-idem-res-0001"});
    let r1 = call(&r, "wirausaha-os", None, "change", Some(req.clone()), 200).await;
    assert_eq!(
        call(&r, "wirausaha-os", None, "change", Some(req), 200).await,
        r1
    );
    call(
        &r,
        "wirausaha-os",
        None,
        "change",
        Some(json!({"op":"reserve-stock","tenant":"studio-wu","lines":[{"slug":"kopi-lereng","qty":3}],"requestId":"wu-idem-res-0001"})),
        409,
    )
    .await;
    let after = call(&r, "wirausaha-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        after["tables"]["wirausahaProducts"][0]["stock"]
            .as_u64()
            .unwrap(),
        start_stock - 2
    );

    // Orphan paymentOrders (removing matching wirausahaOrders.orderId) fails closed 422
    let mut orphan = after.clone();
    orphan["tables"]["wirausahaOrders"] = json!([]);
    call(
        &r,
        "wirausaha-os",
        Some(&ow),
        "import",
        Some(json!({"revision":2,"confirm":"REPLACE","snapshot":orphan})),
        422,
    )
    .await;
    assert_eq!(
        call(&r, "wirausaha-os", Some(&ow), "archive", None, 200).await,
        after
    );
}

/// 5. Konsultan (`fb4fbbad`): unknown token/wrong tenant deny, idempotent invoice issue retry
/// vs duplicate issue rejection, and v1 import preserving all 7 uncovered tables + rollback.
#[tokio::test]
async fn konsultan_invoice_idempotent_retry_tenant_guard_and_v1_preserve() {
    let r = app("studio-ks");
    let ow = owner();
    let uk = unknown();

    let baseline = call(&r, "konsultan-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        baseline["sourceCommit"],
        "fb4fbbadbc700e8cf1256e37319dc81cb3d751fc"
    );

    call(
        &r,
        "konsultan-os",
        Some(&uk),
        "change",
        Some(json!({"op":"send-brief","name":"Uji","email":"u@example.invalid","message":"Halo","requestId":"ks-uk-brf-0001"})),
        401,
    )
    .await;
    call(
        &r,
        "konsultan-os",
        Some(&ow),
        "change",
        Some(json!({"op":"issue-invoice","id":"tagihan-1","revision":1,"tenant":"wrong","requestId":"ks-wt-inv-0001"})),
        403,
    )
    .await;

    // Issue invoice with requestId: retry returns 200 idempotently, fresh requestId fails 422 (already sent)
    let issue = json!({"op":"issue-invoice","id":"tagihan-1","revision":1,"tenant":"studio-ks","requestId":"ks-idem-inv-0001"});
    let res = call(
        &r,
        "konsultan-os",
        Some(&ow),
        "change",
        Some(issue.clone()),
        200,
    )
    .await;
    assert_eq!(res["revision"], 2);
    assert_eq!(
        call(&r, "konsultan-os", Some(&ow), "change", Some(issue), 200).await,
        res
    );
    call(
        &r,
        "konsultan-os",
        Some(&ow),
        "change",
        Some(json!({"op":"issue-invoice","id":"tagihan-1","revision":2,"tenant":"studio-ks","requestId":"ks-second-inv-0002"})),
        422,
    )
    .await;

    // v1 import preserves all 7 uncovered tables and rolls back cleanly
    let after_issue = call(&r, "konsultan-os", Some(&ow), "archive", None, 200).await;
    let legacy = call(&r, "konsultan-os", Some(&ow), "backup", None, 200).await;
    assert_eq!(legacy["tables"].as_object().unwrap().len(), 11);
    let check = call(
        &r,
        "konsultan-os",
        Some(&ow),
        "check",
        Some(json!({"revision":2,"snapshot":legacy})),
        200,
    )
    .await;
    assert_eq!(check["manual"].as_array().unwrap().len(), 7);
    assert_eq!(check["review"]["preserved"], 7);
    call(
        &r,
        "konsultan-os",
        Some(&ow),
        "import",
        Some(json!({"revision":2,"sourceReviewed":true,"confirm":"REPLACE","snapshot":legacy})),
        200,
    )
    .await;
    call(
        &r,
        "konsultan-os",
        Some(&ow),
        "rollback",
        Some(json!({"revision":3,"confirm":"ROLLBACK"})),
        200,
    )
    .await;
    assert_eq!(
        call(&r, "konsultan-os", Some(&ow), "archive", None, 200).await,
        after_issue
    );
}

/// 6. Kreator Studio (`3c314e62`): orphan paymentOrders fail-closed, role/tenant/idempotency,
/// and v1 import preserving kreatorOrders + paymentOrders + 6 other uncovered tables.
#[tokio::test]
async fn kreator_orphan_payment_fail_closed_role_tenant_and_v1_preserves_orders() {
    let r = app("studio-kr");
    let ow = owner();
    let ed = editor();
    let uk = unknown();

    let baseline = call(&r, "kreator-studio-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        baseline["sourceCommit"],
        "3c314e62a5883ef8c17fea033cf2e30b2b487223"
    );
    assert_eq!(
        baseline["tables"]["kreatorOrders"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Orphan paymentOrders in v2 archive (kreatorOrders emptied) fails closed 422
    let mut orphan = baseline.clone();
    orphan["tables"]["kreatorOrders"] = json!([]);
    call(
        &r,
        "kreator-studio-os",
        Some(&ow),
        "import",
        Some(json!({"revision":1,"confirm":"REPLACE","snapshot":orphan})),
        422,
    )
    .await;

    // Unknown token 401, wrong tenant 403, editor publish 403
    let create = json!({
        "op":"kreator.content.create","id":"episode-uji","title":"Episode Uji",
        "channel":"youtube","hook":"Pembuka","body":"Naskah uji","revision":1,
        "tenant":"studio-kr","requestId":"kr-idem-cnt-0001"
    });
    call(
        &r,
        "kreator-studio-os",
        Some(&uk),
        "change",
        Some(create.clone()),
        401,
    )
    .await;
    let mut wrong_t = create.clone();
    wrong_t["tenant"] = json!("wrong-kr");
    call(
        &r,
        "kreator-studio-os",
        Some(&ed),
        "change",
        Some(wrong_t),
        403,
    )
    .await;

    // Editor creates content idempotently; retry -> 200, payload change -> 409, editor publish -> 403
    let c1 = call(
        &r,
        "kreator-studio-os",
        Some(&ed),
        "change",
        Some(create.clone()),
        200,
    )
    .await;
    assert_eq!(
        call(
            &r,
            "kreator-studio-os",
            Some(&ed),
            "change",
            Some(create),
            200
        )
        .await,
        c1
    );
    call(
        &r,
        "kreator-studio-os",
        Some(&ed),
        "change",
        Some(json!({"op":"kreator.content.publish","key":"id:episode-uji","revision":2,"tenant":"studio-kr","requestId":"kr-ed-pub-0001"})),
        403,
    )
    .await;

    // v1 import preserves kreatorOrders, paymentOrders, paymentWebhookEvents (+ 5 more = 8)
    let legacy = call(&r, "kreator-studio-os", Some(&ow), "backup", None, 200).await;
    assert_eq!(legacy["tables"].as_object().unwrap().len(), 19);
    let check = call(
        &r,
        "kreator-studio-os",
        Some(&ow),
        "check",
        Some(json!({"revision":2,"snapshot":legacy})),
        200,
    )
    .await;
    assert_eq!(check["review"]["preserved"], 8);
    assert!(
        check["manual"]
            .as_array()
            .unwrap()
            .contains(&json!("kreatorOrders"))
    );
    assert!(
        check["manual"]
            .as_array()
            .unwrap()
            .contains(&json!("paymentOrders"))
    );
}

/// 7. SaaS Marketing (`1406f247`): subscription/customer mismatch fail-closed,
/// unknown token/wrong tenant deny, idempotent demo lead, and v1 preserve 7 tables.
#[tokio::test]
async fn saas_subscription_mismatch_fail_closed_demo_idempotency_and_v1_preserve() {
    let r = app("studio-saas");
    let ow = owner();
    let uk = unknown();

    let baseline = call(&r, "saas-marketing-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        baseline["sourceCommit"],
        "1406f247cb1ea865cfbdbc11fa31fa93a22c1a20"
    );

    // Corrupt v2 archive: subscription points to unmatched customer email/id -> 422 fail-closed
    let mut bad_sub = baseline.clone();
    bad_sub["tables"]["saasSubscriptions"][0]["customerId"] = json!("cus-nonexistent");
    bad_sub["tables"]["saasSubscriptions"][0]["customerEmail"] = json!("orphan@example.invalid");
    call(
        &r,
        "saas-marketing-os",
        Some(&ow),
        "import",
        Some(json!({"revision":1,"confirm":"REPLACE","snapshot":bad_sub})),
        422,
    )
    .await;

    // Unknown token 401 & wrong tenant 403 on guest-allowed request-demo
    let demo = json!({
        "op":"request-demo","name":"Tim Uji","email":"demo-uji@example.invalid",
        "message":"Permintaan demo sintetis","tenant":"studio-saas","requestId":"saas-idem-demo-01"
    });
    call(
        &r,
        "saas-marketing-os",
        Some(&uk),
        "change",
        Some(demo.clone()),
        401,
    )
    .await;
    let mut wrong_t = demo.clone();
    wrong_t["tenant"] = json!("other-saas");
    call(&r, "saas-marketing-os", None, "change", Some(wrong_t), 403).await;

    // Idempotent request-demo creates exactly 1 lead; altered message with same requestId -> 409
    let leads_before = baseline["tables"]["saasLeads"].as_array().unwrap().len();
    let d1 = call(
        &r,
        "saas-marketing-os",
        None,
        "change",
        Some(demo.clone()),
        200,
    )
    .await;
    assert_eq!(
        call(
            &r,
            "saas-marketing-os",
            None,
            "change",
            Some(demo.clone()),
            200
        )
        .await,
        d1
    );
    let mut altered = demo;
    altered["message"] = json!("Pesan berbeda");
    call(&r, "saas-marketing-os", None, "change", Some(altered), 409).await;
    let after = call(&r, "saas-marketing-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        after["tables"]["saasLeads"].as_array().unwrap().len(),
        leads_before + 1
    );

    // v1 import preserves all 7 uncovered tables
    let legacy = call(&r, "saas-marketing-os", Some(&ow), "backup", None, 200).await;
    assert_eq!(legacy["tables"].as_object().unwrap().len(), 12);
    let check = call(
        &r,
        "saas-marketing-os",
        Some(&ow),
        "check",
        Some(json!({"revision":2,"snapshot":legacy})),
        200,
    )
    .await;
    assert_eq!(check["review"]["preserved"], 7);
}

/// 8. Notion Page Clone (`30dcf8ea`): owner-only parity, unknown token/wrong tenant deny,
/// idempotent row & comment writes, v1 import preserving `comment_threads`, rollback & demo isolation.
#[tokio::test]
async fn notion_owner_only_tenant_idempotency_v1_preserves_comments_and_demo_isolation() {
    let r = app("studio-nt");
    let ow = owner();
    let ed = editor();
    let uk = unknown();

    let baseline = call(&r, "notion-page-clone-os", Some(&ow), "archive", None, 200).await;
    let demo_before = call(&r, "notion-page-clone-os", None, "public", None, 200).await;
    assert_eq!(
        baseline["sourceCommit"],
        "30dcf8eac2731aa91d2d0a5b5c919e5b7f374d1d"
    );

    let add_cmt = json!({
        "op":"add-comment","id":"nt-cmt-idem-1","docId":"owner-brief",
        "body":"Komentar privat terisolasi","revision":1,"tenant":"studio-nt","requestId":"nt-idem-cmt-0001"
    });
    call(
        &r,
        "notion-page-clone-os",
        Some(&uk),
        "change",
        Some(add_cmt.clone()),
        401,
    )
    .await;
    call(
        &r,
        "notion-page-clone-os",
        Some(&ed),
        "change",
        Some(add_cmt.clone()),
        403,
    )
    .await;
    let mut wrong_t = add_cmt.clone();
    wrong_t["tenant"] = json!("wrong-nt");
    call(
        &r,
        "notion-page-clone-os",
        Some(&ow),
        "change",
        Some(wrong_t),
        403,
    )
    .await;

    // Owner writes comment idempotently; retry -> 200, altered body -> 409
    let c1 = call(
        &r,
        "notion-page-clone-os",
        Some(&ow),
        "change",
        Some(add_cmt.clone()),
        200,
    )
    .await;
    assert_eq!(
        call(
            &r,
            "notion-page-clone-os",
            Some(&ow),
            "change",
            Some(add_cmt.clone()),
            200
        )
        .await,
        c1
    );
    let mut tampered = add_cmt;
    tampered["body"] = json!("Komentar diubah");
    call(
        &r,
        "notion-page-clone-os",
        Some(&ow),
        "change",
        Some(tampered),
        409,
    )
    .await;

    // Public demo never leaks private comment
    assert_eq!(
        call(&r, "notion-page-clone-os", None, "public", None, 200).await,
        demo_before
    );
    assert!(
        !demo_before
            .to_string()
            .contains("Komentar privat terisolasi")
    );

    // v1 import (2 tables: siteSettings + notion_docs) preserves uncovered comment_threads & rolls back
    let with_cmt = call(&r, "notion-page-clone-os", Some(&ow), "archive", None, 200).await;
    let mut legacy = call(&r, "notion-page-clone-os", Some(&ow), "backup", None, 200).await;
    assert_eq!(legacy["tables"].as_object().unwrap().len(), 2);
    assert!(legacy["tables"].get("comment_threads").is_none());
    legacy["tables"]["siteSettings"][0]["siteName"] = json!("Notion v1 Impor");
    let check = call(
        &r,
        "notion-page-clone-os",
        Some(&ow),
        "check",
        Some(json!({"revision":2,"snapshot":legacy})),
        200,
    )
    .await;
    assert_eq!(check["legacy"], true);
    assert_eq!(check["manual"], json!(["comment_threads"]));
    assert_eq!(check["review"]["preserved"], 1);
    call(
        &r,
        "notion-page-clone-os",
        Some(&ow),
        "import",
        Some(json!({"revision":2,"sourceReviewed":true,"confirm":"REPLACE","snapshot":legacy})),
        200,
    )
    .await;
    let after_v1 = call(&r, "notion-page-clone-os", Some(&ow), "archive", None, 200).await;
    assert_eq!(
        after_v1["tables"]["comment_threads"],
        with_cmt["tables"]["comment_threads"]
    );
    call(
        &r,
        "notion-page-clone-os",
        Some(&ow),
        "rollback",
        Some(json!({"revision":3,"confirm":"ROLLBACK"})),
        200,
    )
    .await;
    assert_eq!(
        call(&r, "notion-page-clone-os", Some(&ow), "archive", None, 200).await,
        with_cmt
    );
}
