mod compose;
pub mod fleet;
mod media;
pub mod snapshot;
mod storage;
mod variants;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode},
    routing::get,
};
use fleet::{Archive, PERSONAL, SCOPES};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use snapshot::{MAX, valid_slug};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Store {
    revision: u64,
    current: Archive,
    checkpoint: Option<Archive>,
    receipts: Vec<Receipt>,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Receipt {
    id: String,
    digest: String,
    reply: Value,
}
#[derive(Clone)]
struct Context {
    tenant: String,
    data: Arc<Mutex<Store>>,
    owner: String,
    editor: String,
    state: Option<PathBuf>,
}
type ApiError = (StatusCode, Json<Value>);
type Outcome = Result<Json<Value>, ApiError>;
fn fail(code: StatusCode, msg: &str) -> ApiError {
    (code, Json(json!({"error":msg})))
}
fn invalid(msg: &str) -> ApiError {
    fail(StatusCode::UNPROCESSABLE_ENTITY, msg)
}
fn forbidden() -> ApiError {
    fail(StatusCode::FORBIDDEN, "Akses tidak diizinkan.")
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn field<'a>(data: &'a Value, k: &str, limit: usize) -> Result<&'a str, ApiError> {
    data[k]
        .as_str()
        .map(str::trim)
        .filter(|v| !v.is_empty() && v.len() <= limit && !v.contains('\0'))
        .ok_or_else(|| invalid("Periksa kembali isian dan panjang teks."))
}
impl Context {
    fn role(&self, h: &HeaderMap) -> &'static str {
        let token = h
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "));
        if token == Some(self.owner.as_str()) {
            "owner"
        } else if token == Some(self.editor.as_str()) {
            "editor"
        } else {
            "guest"
        }
    }
    fn commit(&self, next: &Store) -> Result<(), ApiError> {
        if let Some(path) = &self.state {
            let io = |_| {
                fail(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Gagal menyimpan. Versi lama tetap aktif.",
                )
            };
            let mut staging = path.clone();
            staging.add_extension("tmp");
            let data = serde_json::to_vec(next).map_err(|_| invalid("Cadangan tidak terbaca."))?;
            fs::write(&staging, data).map_err(io)?;
            fs::rename(&staging, path).map_err(io)?;
        }
        Ok(())
    }
}
fn gate(role: &str) -> Result<(), ApiError> {
    if role == "guest" {
        Err(fail(StatusCode::UNAUTHORIZED, "Masuk untuk melanjutkan."))
    } else {
        Ok(())
    }
}
async fn read(
    State(ctx): State<Context>,
    Path(action): Path<String>,
    headers: HeaderMap,
) -> Outcome {
    let role = ctx.role(&headers);
    if action != "health" && headers.contains_key("authorization") && role == "guest" {
        return Err(fail(
            StatusCode::UNAUTHORIZED,
            "Token otorisasi tidak dikenal.",
        ));
    }
    let db = ctx.data.lock().unwrap();
    let id = db.current.template_id.as_str();
    let body = match action.as_str() {
        "public" => db.current.public(now()),
        "health" => {
            json!({"ok":true,"service":id,"runtime":"rust","template":if id==PERSONAL{"1.1.0"}else{"1.0.0"},"snapshotVersion":2,"preview":true})
        }
        "admin" if id != PERSONAL => {
            gate(role)?;
            let mut view = json!({"role":role,"revision":db.revision,"desk":variants::desk(id,&db.current.tables,role),"rollback":role=="owner" && db.checkpoint.is_some()});
            if role == "owner" {
                view["tables"] = json!(db.current.tables);
                view["tenant"] = json!(ctx.tenant);
            }
            view
        }
        "admin" => {
            gate(role)?;
            let public = db.current.public(now());
            let is_owner = role == "owner";
            json!({"role":role,"revision":db.revision,"site":public["site"],"tenant":ctx.tenant,"portfolio":public["portfolio"],"composer":compose::desk(&db.current,is_owner),"imageCount":media::available(&db.current,role).len(),"onboarded":db.current.tables["siteSettings"].first().is_some_and(|v| v.get("onboardedAt").is_some()),"posts":db.current.tables["posts"],"rollback":is_owner && db.checkpoint.is_some(),
 "leads":if is_owner{json!(db.current.tables["leads"])}else{Value::Null},
 "orders":if is_owner{order_summary(&db.current)}else{Value::Null}, "subscribers":if is_owner{json!(db.current.tables["subscribers"].len())}else{Value::Null},
 "version":"1.1.0","core":"1.1.0","release":"local-preview","updates":"manual"})
        }
        "backup" | "archive" => {
            gate(role)?;
            if role != "owner" {
                return Err(forbidden());
            }
            if action == "archive" {
                json!(db.current)
            } else {
                json!(db.current.legacy())
            }
        }
        _ => return Err(fail(StatusCode::NOT_FOUND, "Rute tidak tersedia.")),
    };
    Ok(Json(body))
}
fn order_summary(current: &Archive) -> Value {
    let payments = &current.tables["paymentOrders"];
    Value::Array(current.tables["pbOrders"].iter().map(|o|{
        let p=payments.iter().find(|p|p["orderId"]==o["orderId"]);
        json!({"orderId":o["orderId"],"status":o["status"],"totalLabel":o["totalLabel"],"ts":o["ts"],"paymentStatus":p.map(|v|&v["status"])})
    }).collect())
}

fn offline_order(
    t: &mut fleet::Tables,
    data: &Value,
    stamp: u64,
    revision: u64,
) -> Result<(), ApiError> {
    let service = field(data, "slug", 120)?;
    let qty = data["qty"]
        .as_u64()
        .filter(|q| (1..=99).contains(q))
        .ok_or_else(|| invalid("Gunakan 1 hingga 99 unit."))?;
    let item = t["services"]
        .iter()
        .find(|v| v["slug"] == service)
        .ok_or_else(|| invalid("Layanan tidak tersedia."))?;
    let price = item["priceNumber"]
        .as_u64()
        .filter(|v| *v > 0)
        .ok_or_else(|| invalid("Harga perlu penawaran."))?;
    let amount = price
        .checked_mul(qty)
        .filter(|n| *n <= 9_007_199_254_740_991)
        .ok_or_else(|| invalid("Nominal di luar batas."))?;
    let id = format!("LOCAL-{stamp}-{revision}");
    let line = json!({"slug":service,"name":item["name"],"price":price,"qty":qty,"priceLabel":item["priceLabel"]});
    t.get_mut("pbOrders").unwrap().insert(0,json!({"orderId":id,"buyer":{"name":"Uji lokal","email":"uji@example.invalid"},"items":[line],"totalLabel":format!("Rp {amount}"),"status":"new","ts":stamp}));
    t.get_mut("paymentOrders").unwrap().push(json!({"orderId":id,"amount":amount,"currency":"IDR","provider":"doku","status":"pending","createdAt":stamp,"metadata":{"fixture":true}}));
    Ok(())
}

fn validate_socials(text: &str) -> Result<(), ApiError> {
    let social: Value =
        serde_json::from_str(text).map_err(|_| invalid("Format sosial tidak valid."))?;
    if !social.as_object().is_some_and(|o| {
        o.iter().all(|(name, v)| {
            matches!(
                name.as_str(),
                "github" | "linkedin" | "twitter" | "youtube" | "instagram"
            ) && v.as_str().is_some_and(|s| !s.trim().is_empty())
        })
    }) {
        return Err(invalid("Format sosial tidak valid."));
    }
    Ok(())
}
async fn mutate(
    State(ctx): State<Context>,
    Path(action): Path<String>,
    headers: HeaderMap,
    Json(data): Json<Value>,
) -> Outcome {
    let role = ctx.role(&headers);
    if headers.contains_key("authorization") && role == "guest" {
        return Err(fail(
            StatusCode::UNAUTHORIZED,
            "Token otorisasi tidak dikenal.",
        ));
    }
    let mut store = ctx.data.lock().unwrap();
    let id = store.current.template_id.clone();
    let op = data["op"].as_str().unwrap_or("");
    let guest = matches!(
        (id.as_str(), action.as_str(), op),
        (PERSONAL, "contact" | "newsletter" | "offline-order", _)
            | (
                "wirausaha-os",
                "change",
                "reserve-stock" | "send-market-inquiry"
            )
            | ("agency-studio-os", "change", "agency.inquiry")
            | ("saas-marketing-os", "change", "request-demo")
            | ("konsultan-os", "change", "send-brief")
    );
    if !guest {
        gate(role)?;
        let editorial = (id == PERSONAL
            && (action == "posts" || (action == "compose" && op == "gallery")))
            || (action == "change"
                && matches!(
                    (id.as_str(), op),
                    (
                        "agency-studio-os",
                        "agency.project.create"
                            | "agency.project.edit"
                            | "agency.article.create"
                            | "agency.article.edit"
                            | "agency.comment.add"
                            | "agency.comment.edit"
                            | "agency.comment.remove"
                    ) | (
                        "kreator-studio-os",
                        "kreator.content.create"
                            | "kreator.content.edit"
                            | "kreator.journal.create"
                            | "kreator.journal.edit"
                    ) | ("riset-kit", "save-publication")
                        | ("saas-marketing-os", "save-post")
                        | ("wirausaha-os", "set-stock")
                        | ("konsultan-os", "save-insight")
                ));
        if role != "owner" && !editorial {
            return Err(forbidden());
        }
    }
    if id != PERSONAL
        && !matches!(
            action.as_str(),
            "check" | "import" | "rollback" | "change" | "brand"
        )
    {
        return Err(fail(
            StatusCode::NOT_FOUND,
            "Operasi bukan milik template ini.",
        ));
    }
    let image_edit = action == "media" || (action == "posts" && data.get("image").is_some());
    let composition = action == "compose";
    if (composition || image_edit || data.get("tenant").is_some()) && data["tenant"] != ctx.tenant {
        return Err(forbidden());
    }
    let receipt = if composition
        || image_edit
        || data.get("requestId").is_some()
        || matches!(action.as_str(), "change" | "offline-order")
    {
        let key = field(&data, "requestId", 100)?;
        if key.len() < 12
            || !key
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
        {
            return Err(invalid("Identitas permintaan tidak valid."));
        }
        let rid = format!("{role}/{action}/{key}");
        let digest = format!("{:x}", Sha256::digest(serde_json::to_vec(&data).unwrap()));
        if let Some(existing) = store.receipts.iter().find(|r| r.id == rid) {
            return if existing.digest == digest {
                Ok(Json(existing.reply.clone()))
            } else {
                Err(fail(
                    StatusCode::CONFLICT,
                    "Identitas permintaan telah digunakan.",
                ))
            };
        }
        Some((rid, digest))
    } else {
        None
    };
    if !guest && Some(store.revision) != data["revision"].as_u64() {
        return Err(fail(
            StatusCode::CONFLICT,
            "Versi berubah. Muat ulang sebelum menyimpan.",
        ));
    }
    if guest && serde_json::to_vec(&data).map_or(true, |v| v.len() > 16384) {
        return Err(fail(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Kiriman terlalu besar.",
        ));
    }
    let mut next = store.clone();
    let stamp = now();
    let tables = &mut next.current.tables;
    match action.as_str() {
        "change" if id != PERSONAL => {
            variants::change(&id, tables, &data, role, stamp).map_err(invalid)?
        }
        "brand" => {
            let input = data["kit"]
                .as_object()
                .filter(|m| !m.is_empty())
                .ok_or_else(|| invalid("Brand Kit kosong."))?;
            let mut site = tables["siteSettings"]
                .first()
                .cloned()
                .unwrap_or_else(|| json!({}));
            for key in input.keys() {
                let limit = match key.as_str() {
                    "siteName" | "ownerName" => 80,
                    "tagline" => 240,
                    "seoDescription" => 320,
                    "contactEmail" | "contactPhone" | "logoUrl" | "faviconUrl" | "themePreset"
                    | "socials" | "brandColor" => 4096,
                    _ => return Err(invalid("Bidang Brand Kit tidak sesuai.")),
                };
                if key == "contactPhone"
                    && matches!(
                        id.as_str(),
                        "riset-kit" | "notion-page-clone-os" | "kreator-studio-os"
                    )
                {
                    return Err(invalid(
                        "Template ini tidak mendukung telepon. Hapus isian itu saat mengekspor Brand Kit.",
                    ));
                }
                let value = field(&data["kit"], key, limit)?;
                if key == "brandColor"
                    && (value.len() != 7
                        || !value.starts_with('#')
                        || !value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit))
                {
                    return Err(invalid("Warna harus berupa kode heksadesimal."));
                }
                if key == "socials" {
                    validate_socials(value)?;
                }
                site[key] = json!(value);
            }
            site["onboardedAt"] = json!(stamp);
            tables.insert("siteSettings".into(), vec![site]);
        }
        "offline-order" => offline_order(tables, &data, stamp, store.revision)?,
        "setup" => {
            let mut site = tables["siteSettings"]
                .first()
                .cloned()
                .unwrap_or_else(|| json!({}));
            for (k, n) in [
                ("siteName", 80),
                ("ownerName", 80),
                ("ownerRole", 120),
                ("tagline", 240),
                ("seoDescription", 320),
            ] {
                site[k] = json!(field(&data, k, n)?);
            }
            let initials: String = site["ownerName"]
                .as_str()
                .unwrap()
                .split_whitespace()
                .take(2)
                .filter_map(|s| s.chars().next())
                .collect();
            site["ownerInitials"] = json!(initials.to_uppercase());
            let color = field(&data, "brandColor", 7)?;
            if color.len() != 7
                || !color.starts_with('#')
                || !color.as_bytes()[1..].iter().all(|b| b.is_ascii_hexdigit())
            {
                return Err(invalid("Warna harus berupa kode heksadesimal."));
            }
            site["brandColor"] = json!(color);
            // The portal writes only nonempty strings. Preserve fields which are absent.
            for key in [
                "contactEmail",
                "contactPhone",
                "logoUrl",
                "faviconUrl",
                "themePreset",
                "socials",
            ] {
                if data.get(key).is_none() {
                    continue;
                }
                let text = field(&data, key, 4096)?;
                if key == "socials" {
                    validate_socials(text)?;
                }
                site[key] = json!(text);
            }
            site["onboardedAt"] = json!(stamp);
            tables.insert("siteSettings".into(), vec![site]);
        }
        "compose" => compose::save(&mut next.current, &ctx.tenant, role, &data, stamp)?,
        "media" => {}
        "posts" => {
            let slug = field(&data, "slug", 120)?;
            if !valid_slug(slug) {
                return Err(invalid("Gunakan slug huruf kecil, angka dan tanda hubung."));
            }
            let author = tables["siteSettings"]
                .first()
                .and_then(|s| s["ownerName"].as_str())
                .unwrap_or("Editor")
                .to_string();
            let posts = tables.get_mut("posts").unwrap();
            let idx = posts.iter().position(|p| p["slug"] == slug);
            if idx.is_some() && data["create"] == true {
                return Err(fail(
                    StatusCode::CONFLICT,
                    "Slug sudah ada. Pilih slug baru atau sunting tulisan lama.",
                ));
            }
            let status = field(&data, "status", 20)?;
            if !["published", "draft"].contains(&status) {
                return Err(invalid("Gunakan draft atau published."));
            }
            if role != "owner"
                && (status != "draft" || idx.is_some_and(|i| posts[i]["status"] != "draft"))
            {
                return Err(forbidden());
            }
            if idx.is_some_and(|i| posts[i]["status"] == "scheduled") {
                return Err(invalid("Jadwal lama dilindungi. Tinjau secara manual."));
            }
            let mut post=idx.map(|i|posts[i].clone()).unwrap_or_else(||json!({"_id":format!("pilot-{stamp}-{}",store.revision),"_creationTime":stamp,"slug":slug,"author":author,"views":0,"cover":"","publishedAt":stamp}));
            if status == "published" && post["status"] != "published" {
                post["publishedAt"] = json!(stamp);
            }
            post["status"] = json!(status);
            for (k, n) in [
                ("title", 180),
                ("tag", 80),
                ("excerpt", 700),
                ("body", 32000),
            ] {
                if post.get(k) != data.get(k) || idx.is_none() {
                    post[k] = json!(field(&data, k, n)?);
                }
            }
            // Changing only a cover must not overwrite imported reading-time metadata.
            if idx.is_none_or(|i| posts[i]["body"] != post["body"]) {
                post["readMin"] = json!(
                    post["body"]
                        .as_str()
                        .unwrap()
                        .split_whitespace()
                        .count()
                        .div_ceil(200)
                );
            }
            if let Some(i) = idx {
                posts[i] = post;
            } else {
                posts.insert(0, post)
            }
        }
        "contact" | "newsletter" => {
            let email = field(&data, "email", 254)?.to_ascii_lowercase();
            if !email
                .split_once('@')
                .is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.contains('@'))
                || email.contains(char::is_whitespace)
            {
                return Err(invalid("Format email belum tepat."));
            }
            if action == "contact" {
                let name = field(&data, "name", 110)?;
                let msg = field(&data, "message", 3000)?;
                let topic = data["topic"]
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && s.len() <= 120)
                    .unwrap_or("Kontak");
                tables.get_mut("leads").unwrap().insert(0,json!({"name":name,"email":email,"topic":topic,"source":"pilot","message":msg,"ts":stamp,"status":"new"}));
            } else {
                let subs = tables.get_mut("subscribers").unwrap();
                if subs.iter().any(|s| {
                    s["email"]
                        .as_str()
                        .is_some_and(|p| p.eq_ignore_ascii_case(&email))
                }) {
                    return Ok(Json(json!({"ok":true})));
                }
                subs.push(json!({"email":email,"status":"pending","source":"pilot","ts":stamp}));
            }
        }
        "check" | "import" => {
            let raw = &data["snapshot"];
            let (mut incoming, mut report) = if raw.get("storageFormat").is_some() {
                storage::incoming(&store.current, raw, &ctx.tenant)
            } else {
                store.current.incoming(raw)
            }
            .map_err(invalid)?;
            let source = if raw.get("storageFormat").is_some() {
                &raw["snapshot"]
            } else {
                raw
            };
            let unmarked =
                source["snapshotVersion"] == 2 && source.get("compositionTenant").is_none();
            incoming.bind_tenant(&ctx.tenant).map_err(invalid)?;
            incoming.validate(&id).map_err(invalid)?;
            media::validate(&incoming, &ctx.tenant).map_err(invalid)?;
            report["images"] = json!(incoming.media.len());
            if action == "check" {
                report["review"] =
                    store
                        .current
                        .replacement_review(&incoming, report["legacy"] == true, unmarked);
                report["revision"] = json!(store.revision);
                return Ok(Json(report));
            }
            if (unmarked || report["legacy"] == true) && data["sourceReviewed"] != true {
                return Err(invalid(
                    "Periksa asal cadangan tanpa penanda tenant sebelum mengganti data.",
                ));
            }
            if data["confirm"] != "REPLACE" {
                return Err(invalid("Konfirmasi penggantian belum diberikan."));
            }
            next.checkpoint = Some(store.current.clone());
            next.current = incoming;
        }
        "rollback" => {
            if data["confirm"] != "ROLLBACK" {
                return Err(invalid("Konfirmasi pemulihan belum diberikan."));
            }
            next.current = next
                .checkpoint
                .take()
                .ok_or_else(|| fail(StatusCode::CONFLICT, "Tidak ada titik pemulihan aktif."))?;
        }
        _ => return Err(fail(StatusCode::NOT_FOUND, "Rute tidak tersedia.")),
    }
    if !matches!(action.as_str(), "import" | "rollback") {
        next.current.exported_at = stamp;
        // Avoid discarding any new submissions through a stale rollback.
        next.checkpoint = None;
    }
    if image_edit {
        media::attach(
            &mut next.current,
            &ctx.tenant,
            role,
            &data,
            action == "posts",
        )
        .map_err(invalid)?;
    }
    let identity = id == PERSONAL && matches!(action.as_str(), "setup" | "brand");
    if identity {
        media::prune(&mut next.current);
    }
    next.current.validate(&id).map_err(invalid)?;
    if image_edit || identity || composition {
        media::validate(&next.current, &ctx.tenant).map_err(invalid)?;
    }
    next.revision = store
        .revision
        .checked_add(1)
        .ok_or_else(|| invalid("Versi tidak valid."))?;
    let reply = if guest {
        json!({"ok":true})
    } else {
        json!({"ok":true,"revision":next.revision})
    };
    if let Some((id, digest)) = receipt {
        if next.receipts.len() >= 256 {
            next.receipts.remove(0);
        }
        next.receipts.push(Receipt {
            id,
            digest,
            reply: reply.clone(),
        });
    }
    ctx.commit(&next)?;
    *store = next;
    Ok(Json(reply))
}
fn local(tenant: &str, id: &str, owner: String, editor: String, path: Option<PathBuf>) -> Router {
    let mut store: Store = if let Some(ref p) = path
        && p.exists()
    {
        serde_json::from_slice(&fs::read(p).expect("read local store"))
            .expect("Invalid or old local store. Use explicit v1 import into a separate candidate.")
    } else {
        Store {
            revision: 1,
            current: Archive::fixture(id),
            checkpoint: None,
            receipts: vec![],
        }
    };
    store
        .current
        .bind_tenant(tenant)
        .expect("wrong tenant for local store");
    store
        .current
        .validate(id)
        .unwrap_or_else(|e| panic!("{id}: {e}"));
    media::validate(&store.current, tenant).expect("invalid local media");
    if let Some(v) = &mut store.checkpoint {
        v.bind_tenant(tenant).expect("wrong tenant for checkpoint");
        v.validate(id).expect("invalid checkpoint");
        media::validate(v, tenant).expect("invalid rollback media");
    }
    let ctx = Context {
        tenant: tenant.to_owned(),
        data: Arc::new(Mutex::new(store)),
        owner,
        editor,
        state: path,
    };
    let mut routes = Router::new().route("/{action}", get(read).post(mutate));
    if id == PERSONAL {
        routes = routes.route("/media/{tenant}/{file}", get(media::serve));
    }
    routes.with_state(ctx)
}

pub fn router(owner: String, editor: String, path: Option<PathBuf>) -> Router {
    tenant_router("studio", owner, editor, path)
}
fn apply_layers(root: Router) -> Router {
    root.layer(DefaultBodyLimit::max(MAX + 16384))
        .layer(axum::middleware::map_response(
            |mut r: axum::response::Response| async move {
                r.headers_mut()
                    .insert("cache-control", "no-store".parse().unwrap());
                r.headers_mut()
                    .insert("x-content-type-options", "nosniff".parse().unwrap());
                r
            },
        ))
}
pub fn template_router(
    template_id: &str,
    tenant: &str,
    owner: String,
    editor: String,
    path: Option<PathBuf>,
) -> Router {
    assert!(SCOPES.contains_key(template_id), "unknown template_id");
    assert!(tenant.len() <= 40 && valid_slug(tenant));
    assert!(owner.len() >= 32 && editor.len() >= 32 && owner != editor);
    let api = local(tenant, template_id, owner, editor, path);
    let mut root = Router::new().nest(&format!("/v1/{template_id}"), api.clone());
    if template_id == PERSONAL {
        root = root.nest("/v1", api);
    }
    apply_layers(root)
}
pub fn tenant_router(tenant: &str, owner: String, editor: String, path: Option<PathBuf>) -> Router {
    assert!(tenant.len() <= 40 && valid_slug(tenant));
    assert!(owner.len() >= 32 && editor.len() >= 32 && owner != editor);
    let mut root = Router::new();
    for id in SCOPES.keys() {
        let p = if id == PERSONAL {
            path.clone()
        } else {
            path.as_ref()
                .map(|p| p.with_extension(format!("{id}.json")))
        };
        let api = local(tenant, id, owner.clone(), editor.clone(), p);
        if id == PERSONAL {
            root = root.nest("/v1", api.clone());
        }
        root = root.nest(&format!("/v1/{id}"), api);
    }
    apply_layers(root)
}
