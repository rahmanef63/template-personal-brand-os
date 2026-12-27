// Local Personal Brand media. Only the server selects the tenant. Assets live
// in the same atomic store as their reference and the rollback checkpoint.
use crate::{ApiError, Archive, Context, PERSONAL, fail, fleet::Check, now};
use axum::{
    body::Body,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, os::raw::c_int};

const MAX_BYTES: usize = 256 * 1024;
const PREFIX: &str = "/media/";
pub const SITE: [&str; 3] = ["logoUrl", "profileImageUrl", "faviconUrl"];
const BAD: &str = "WebP tidak valid. Pilih gambar statis hingga 2048 piksel dan 256 KiB.";
// Debian 13 runtime ABI. No compiler headers or vendored binaries required.
#[link(name = "libwebp.so.7", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn WebPGetInfo(data: *const u8, size: usize, w: *mut c_int, h: *mut c_int) -> c_int;
    fn WebPDecodeRGBAInto(
        data: *const u8,
        size: usize,
        out: *mut u8,
        len: usize,
        stride: c_int,
    ) -> *mut u8;
}

fn bytes(hex: &str) -> Result<Vec<u8>, &'static str> {
    if !(40..=MAX_BYTES * 2).contains(&hex.len())
        || !hex.len().is_multiple_of(2)
        || !hex
            .bytes()
            .all(|x| x.is_ascii_hexdigit() && !x.is_ascii_uppercase())
    {
        return Err(BAD);
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| BAD))
        .collect()
}
pub(crate) fn webp(hex: &str) -> Result<Vec<u8>, &'static str> {
    let b = bytes(hex)?;
    let size = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize;
    if &b[..4] != b"RIFF" || size(4) + 8 != b.len() || &b[8..12] != b"WEBP" {
        return Err(BAD);
    }
    // Reject animation, EXIF/XMP, trailing data and inconsistent chunk lengths.
    let mut pos = 12;
    let mut chunks = Vec::new();
    while pos + 8 <= b.len() && chunks.len() < 4 {
        let n = size(pos + 4);
        if n == 0 || pos + 8 + n + n % 2 > b.len() {
            return Err(BAD);
        }
        chunks.push(&b[pos..pos + 4]);
        pos += 8 + n + n % 2;
    }
    if pos != b.len()
        || !matches!(
            chunks.as_slice(),
            [b"VP8 "]
                | [b"VP8L"]
                | [b"VP8X", b"ALPH", b"VP8 "]
                | [b"VP8X", b"ICCP", b"VP8 "]
                | [b"VP8X", b"ICCP", b"ALPH", b"VP8 "]
                | [b"VP8X", b"ICCP", b"VP8L"]
        )
    {
        return Err(BAD);
    }
    let (mut w, mut h) = (0, 0);
    // SAFETY: b is live and immutable for the call. Output integers are separate.
    if unsafe { WebPGetInfo(b.as_ptr(), b.len(), &mut w, &mut h) } != 1
        || !(1..=2048).contains(&w)
        || !(1..=2048).contains(&h)
    {
        return Err(BAD);
    }
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    // SAFETY: dimensions bounded above, stride is width*4, destination distinct
    // from b and sized for all h rows. Both slices live until decode returns.
    if unsafe {
        WebPDecodeRGBAInto(
            b.as_ptr(),
            b.len(),
            pixels.as_mut_ptr(),
            pixels.len(),
            w * 4,
        )
    }
    .is_null()
    {
        return Err(BAD);
    }
    Ok(b)
}
pub(crate) fn url(tenant: &str, b: &[u8]) -> String {
    format!("{PREFIX}{tenant}/{:x}.webp", Sha256::digest(b))
}
pub fn available<'a>(a: &'a Archive, role: &str) -> BTreeSet<&'a str> {
    let public = role == "guest";
    let mut refs = BTreeSet::new();
    if a.template_id != PERSONAL {
        return refs;
    }
    let stamp = now() as f64;
    for table in ["posts", "portfolio", "siteSettings"] {
        for row in &a.tables[table] {
            if public
                && table == "posts"
                && (row["status"] != "published"
                    || row["publishedAt"].as_f64().is_none_or(|t| t > stamp))
            {
                continue;
            }
            let keys: &[&str] = if table == "siteSettings" {
                &SITE
            } else {
                &["cover"]
            };
            for k in keys {
                if let Some(path) = row[*k].as_str().filter(|s| s.starts_with(PREFIX)) {
                    refs.insert(path);
                }
            }
        }
    }
    crate::compose::references(a, role, &mut refs);
    refs
}
pub fn prune(a: &mut Archive) {
    let refs: BTreeSet<String> = available(a, "owner")
        .into_iter()
        .map(String::from)
        .collect();
    a.media.retain(|k, _| refs.contains(k));
}
pub fn validate(a: &Archive, tenant: &str) -> Check {
    if a.composition_tenant.as_deref().is_some_and(|v| v != tenant) {
        return Err("Tenant komposisi tidak cocok.");
    }
    if a.template_id == PERSONAL {
        crate::compose::check_scope(&a.tables, tenant)?;
    }
    let refs = available(a, "owner");
    if refs.len() != a.media.len() || a.media.len() > 32 {
        return Err("Isi dan referensi media tidak cocok atau melebihi 32 gambar.");
    }
    for path in refs {
        let hex = a.media.get(path).ok_or("Berkas media tidak ditemukan.")?;
        if path != url(tenant, &webp(hex)?) {
            return Err("Tenant atau checksum gambar tidak cocok.");
        }
    }
    Ok(())
}
pub fn resolve(
    a: &mut Archive,
    tenant: &str,
    role: &str,
    v: &Value,
) -> Result<String, &'static str> {
    if let Some(hex) = v["upload"].as_str() {
        let key = url(tenant, &webp(hex)?);
        a.media.insert(key.clone(), hex.into());
        return Ok(key);
    }
    let s = v.as_str().ok_or(BAD)?;
    if crate::compose::preset(s)
        || s == "/hero.webp"
        || (a.media.contains_key(s) && available(a, role).contains(s))
    {
        return Ok(s.to_owned());
    }
    Err("Pilih gambar lokal yang tersedia untuk sesi ini.")
}
pub fn attach(a: &mut Archive, tenant: &str, role: &str, d: &Value, is_post: bool) -> Check {
    if d["tenant"] != tenant {
        return Err("Tenant media tidak cocok.");
    }
    let path = if d["image"].is_null() && d.get("image").is_some() {
        String::new()
    } else if d["image"].is_object() {
        resolve(a, tenant, role, &d["image"]["source"])?
    } else {
        let hex = d["image"].as_str().ok_or(BAD)?;
        let key = url(tenant, &webp(hex)?);
        a.media.insert(key.clone(), hex.into());
        key
    };
    let target = if is_post {
        "posts"
    } else {
        d["target"].as_str().unwrap_or("")
    };
    let (table, key) = match target {
        "posts" if is_post => ("posts", "cover"),
        "portfolio" => ("portfolio", "cover"),
        k if SITE.contains(&k) => ("siteSettings", k),
        _ => return Err("Lokasi media tidak dikenal."),
    };
    let rows = a.tables.get_mut(table).unwrap();
    let row = if table == "siteSettings" {
        rows.first_mut()
    } else {
        rows.iter_mut().find(|r| r["slug"] == d["slug"])
    };
    row.ok_or("Konten belum tersedia.")?[key] = Value::String(path);
    prune(a);
    Ok(())
}
pub async fn serve(
    State(ctx): State<Context>,
    Path((tenant, file)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let missing = || fail(StatusCode::NOT_FOUND, "Gambar tidak tersedia.");
    if tenant != ctx.tenant {
        return Err(missing());
    }
    let path = format!("{PREFIX}{tenant}/{file}");
    let db = ctx.data.lock().unwrap();
    let hex = db.current.media.get(&path).ok_or_else(missing)?;
    if !available(&db.current, ctx.role(&headers)).contains(path.as_str()) {
        return Err(missing());
    }
    Ok(Response::builder()
        .header("content-type", "image/webp")
        .header("cross-origin-resource-policy", "same-origin")
        .body(Body::from(bytes(hex).map_err(|_| missing())?))
        .unwrap())
}
