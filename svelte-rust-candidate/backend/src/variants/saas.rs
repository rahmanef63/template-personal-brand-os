use crate::fleet::Tables;
use crate::snapshot::valid_slug;
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn rows<'a>(t: &'a Tables, name: &str) -> &'a [Value] {
    t.get(name).map(Vec::as_slice).unwrap_or_default()
}
fn ordered<'a>(t: &'a Tables, name: &str) -> Vec<&'a Value> {
    let mut ordered = rows(t, name).iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| {
        a["order"]
            .as_f64()
            .unwrap_or(0.)
            .total_cmp(&b["order"].as_f64().unwrap_or(0.))
    });
    ordered
}
pub fn validate(t: &Tables) -> Result<(), &'static str> {
    let mut slugs = BTreeSet::new();
    for post in rows(t, "saasPosts") {
        let slug = post["slug"].as_str().ok_or("Slug kosong.")?;
        if !valid_slug(slug) || !slugs.insert(slug) {
            return Err("Slug artikel tidak valid atau ganda.");
        }
    }
    // Legacy subscriptions carry the seed reference cus-N plus a snapshot of
    // the customer email. The email is the original recoverable join if IDs were stripped.
    for sub in rows(t, "saasSubscriptions") {
        if !sub["mrrCents"]
            .as_f64()
            .is_some_and(|v| v >= 0. && v.fract() == 0.)
        {
            return Err("MRR langganan tidak valid.");
        }
        let id = sub["customerId"]
            .as_str()
            .ok_or("Identitas pelanggan kosong.")?;
        let email = sub["customerEmail"]
            .as_str()
            .ok_or("Surel pelanggan kosong.")?;
        let customers = rows(t, "saasCustomers");
        if let Some(c) = customers.iter().find(|c| c["_id"] == id) {
            if !c["email"]
                .as_str()
                .is_some_and(|e| e.eq_ignore_ascii_case(email))
            {
                return Err("Identitas langganan tidak sesuai dengan pelanggan.");
            }
        } else if customers
            .iter()
            .filter(|c| {
                c["email"]
                    .as_str()
                    .is_some_and(|e| e.eq_ignore_ascii_case(email))
            })
            .count()
            != 1
        {
            return Err("Pelanggan langganan tidak dapat dicocokkan.");
        }
    }
    Ok(())
}

fn group(items: &mut Vec<Value>, path: &str, title: &str, summary: &str) {
    items.push(json!({"kind":"group","path":path,"title":title,"summary":summary}));
}
fn post_visible(p: &Value, now: u64) -> bool {
    matches!(
        p.get("status").and_then(Value::as_str),
        None | Some("published" | "scheduled")
    ) && p["publishedAt"].as_f64().is_some_and(|n| n <= now as f64)
}
pub fn public(t: &Tables, now: u64) -> Value {
    let matrix=ordered(t,"saasPricingMatrix").into_iter().map(|r|json!({"category":r["category"],"label":r["label"],"free":r["free"],"team":r["team"],"scale":r["scale"]})).collect::<Vec<_>>();
    let faq = ordered(t, "saasPricingFaq")
        .into_iter()
        .map(|r| json!({"question":r["q"],"answer":r["a"]}))
        .collect::<Vec<_>>();
    let features = rows(t, "saasFeatures")
        .iter()
        .map(|r| json!({"title":r["title"],"body":r["blurb"]}))
        .collect::<Vec<_>>();
    let feature_matrix=ordered(t,"saasFeatureMatrix").into_iter().map(|r|json!({"category":r["category"],"title":r["title"],"body":r["body"],"plan":r["plan"]})).collect::<Vec<_>>();
    let use_cases=ordered(t,"saasUseCases").into_iter().map(|r|json!({"industry":r["industry"],"problem":r["problem"],"solution":r["solution"],"outcome":r["outcome"]})).collect::<Vec<_>>();
    let mut changes = rows(t, "saasChangelog")
        .iter()
        .filter(|r| r["date"].as_f64().is_some_and(|n| n <= now as f64))
        .collect::<Vec<_>>();
    changes.sort_by(|a, b| {
        b["date"]
            .as_f64()
            .unwrap_or(0.)
            .total_cmp(&a["date"].as_f64().unwrap_or(0.))
    });
    let changes = changes
        .into_iter()
        .map(|r| json!({"version":r["version"],"title":r["title"],"body":r["body"]}))
        .collect::<Vec<_>>();
    let has_features = !features.is_empty() || !feature_matrix.is_empty() || !use_cases.is_empty();
    let mut items = Vec::new();
    let mut posts = rows(t, "saasPosts")
        .iter()
        .filter(|p| post_visible(p, now))
        .collect::<Vec<_>>();
    posts.sort_by(|a, b| {
        b["publishedAt"]
            .as_f64()
            .unwrap_or(0.)
            .total_cmp(&a["publishedAt"].as_f64().unwrap_or(0.))
    });
    for p in posts {
        if let Some(slug) = p["slug"].as_str().filter(|s| valid_slug(s)) {
            items.push(json!({"kind":"post","path":format!("blog/{slug}"),"title":p["title"],"summary":p["excerpt"],"body":p["body"],"author":p["author"],"tags":p["tags"]}));
        }
    }
    if !items.is_empty() {
        group(
            &mut items,
            "blog",
            "Jurnal produk",
            "Catatan dari tim produk.",
        );
    }
    if !rows(t, "saasPricing").is_empty() || !matrix.is_empty() || !faq.is_empty() {
        group(
            &mut items,
            "pricing",
            "Paket dan harga",
            "Bandingkan batas penggunaan dan dukungan.",
        );
    }
    if has_features {
        group(
            &mut items,
            "features",
            "Fitur",
            "Cara produk mendukung tim Anda.",
        );
    }
    if !changes.is_empty() {
        group(
            &mut items,
            "changelog",
            "Catatan versi",
            "Perubahan produk yang telah terbit.",
        );
    }
    group(
        &mut items,
        "contact",
        "Hubungi tim",
        "Simpan pertanyaan untuk tim produk.",
    );
    let plans=rows(t,"saasPricing").iter().map(|r|{
        // Only link to known public sections on this mounted template.
        let href=r["cta"]["href"].as_str().and_then(|s|s.strip_prefix('/')).filter(|p|items.iter().any(|i|i["path"]==*p));
        json!({"name":r["name"],"price":r["price"],"period":r["period"],"summary":r["blurb"],"bullets":r["bullets"],"featured":r["featured"],"ctaLabel":r["cta"]["label"],"ctaPath":href})
    }).collect::<Vec<_>>();
    let site = rows(t, "siteSettings").first();
    json!({"items":items,"plans":plans,"matrix":matrix,"faq":faq,"features":features,"featureMatrix":feature_matrix,"useCases":use_cases,"changes":changes,"title":site.map(|s|&s["siteName"]),"intro":site.map(|s|&s["tagline"])})
}
pub fn desk(t: &Tables) -> Value {
    let drafts=rows(t,"saasPosts").iter().filter(|p|p["status"]=="draft").map(|r|json!({"slug":r["slug"],"title":r["title"],"excerpt":r["excerpt"],"body":r["body"]})).collect::<Vec<_>>();
    json!({"drafts":drafts})
}

fn reorder(t: &mut Tables, d: &Value) -> Result<(), &'static str> {
    let order = d["order"].as_array().ok_or("Urutan baris harus lengkap.")?;
    let matrix = rows(t, "saasPricingMatrix");
    if matrix.len() != order.len() || matrix.is_empty() {
        return Err("Sertakan seluruh baris perbandingan.");
    }
    let mut seen = BTreeSet::new();
    let mut indices = Vec::with_capacity(order.len());
    for key in order {
        let category = key["category"].as_str().ok_or("Kategori baris kosong.")?;
        let label = key["label"].as_str().ok_or("Nama baris kosong.")?;
        let mut matches = matrix
            .iter()
            .enumerate()
            .filter(|(_, r)| r["category"] == category && r["label"] == label);
        let (i, _) = matches.next().ok_or("Baris tidak dikenal.")?;
        if matches.next().is_some() || !seen.insert(i) {
            return Err("Identitas baris perbandingan ganda.");
        }
        indices.push(i);
    }
    let matrix = t
        .get_mut("saasPricingMatrix")
        .ok_or("Belum ada perbandingan.")?;
    for (position, index) in indices.into_iter().enumerate() {
        matrix[index]["order"] = json!((position + 1) * 10);
    }
    Ok(())
}
fn text<'a>(v: &'a Value, key: &str, max: usize) -> Result<&'a str, &'static str> {
    v[key]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().count() <= max && !s.contains('\0'))
        .ok_or("Isian kosong atau terlalu panjang.")
}

pub fn change(t: &mut Tables, d: &Value, role: &str, now: u64) -> Result<(), &'static str> {
    match d["op"].as_str() {
        Some("reorder-matrix") if role == "owner" => reorder(t, d),
        Some("publish-post" | "save-post") if matches!(role, "owner" | "editor") => {
            let publishing = d["op"] == "publish-post";
            if publishing && role != "owner" {
                return Err("Publikasi memerlukan pemilik.");
            }
            let slug = text(d, "slug", 120)?;
            let p = t
                .get_mut("saasPosts")
                .and_then(|list| list.iter_mut().find(|r| r["slug"] == slug))
                .ok_or("Artikel tidak ditemukan.")?;
            if p["status"] != "draft" {
                return Err("Hanya draf yang dapat disunting.");
            }
            if publishing {
                let when = match d.get("when") {
                    None => now,
                    Some(v) => v
                        .as_u64()
                        .filter(|n| *n >= now && *n <= 9_007_199_254_740_991)
                        .ok_or("Jadwal publikasi tidak valid.")?,
                };
                p["status"] = json!(if when > now { "scheduled" } else { "published" });
                p["publishedAt"] = json!(when);
            } else {
                let excerpt = text(d, "excerpt", 1500)?;
                let body = text(d, "body", 20000)?;
                p["excerpt"] = json!(excerpt);
                p["body"] = json!(body);
            }
            Ok(())
        }
        Some("request-demo") if matches!(role, "guest" | "editor" | "owner") => {
            let name = text(d, "name", 200)?;
            let email = text(d, "email", 320)?.to_lowercase();
            let message = text(d, "message", 5000)?;
            let mut parts = email.split('@');
            let local = parts.next().unwrap_or_default();
            let domain = parts.next().unwrap_or_default();
            if local.is_empty()
                || !domain.contains('.')
                || domain.split('.').any(str::is_empty)
                || parts.next().is_some()
                || email.chars().any(|c| c.is_whitespace() || c.is_control())
            {
                return Err("Surel tidak valid.");
            }
            let recent = rows(t, "saasLeads").iter().filter(|r| {
                r["ts"]
                    .as_u64()
                    .is_some_and(|ts| now.saturating_sub(ts) < 60_000)
            });
            if recent.clone().count() >= 24
                || recent
                    .filter(|r| {
                        r["email"]
                            .as_str()
                            .is_some_and(|e| e.eq_ignore_ascii_case(&email))
                    })
                    .count()
                    >= 3
            {
                return Err("Batas pengiriman menit ini tercapai.");
            }
            t.entry("saasLeads".into()).or_default().push(json!({"name":name,"email":email,"message":message,"source":"website","status":"new","ts":now}));
            Ok(())
        }
        _ => Err("Aksi atau peran tidak diizinkan."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Tables {
        serde_json::from_str(include_str!("../../../fixtures/variants/saas.json")).unwrap()
    }
    #[test]
    fn reordering_is_complete_atomic_and_owner_only() {
        let mut t = fixture();
        let initial = t.clone();
        let matrix = public(&t, 2000)["matrix"].as_array().unwrap().clone();
        let reverse = matrix.iter().rev().cloned().collect::<Vec<_>>();
        let action = json!({"op":"reorder-matrix","order":reverse});
        for r in ["guest", "editor"] {
            assert!(change(&mut t, &action, r, 2000).is_err());
            assert_eq!(t, initial);
        }
        let dup = json!({"op":"reorder-matrix","order":[matrix[0],matrix[1],matrix[1]]});
        assert!(change(&mut t, &dup, "owner", 2000).is_err());
        assert_eq!(t, initial);
        change(&mut t, &action, "owner", 2000).unwrap();
        assert_eq!(public(&t, 2000)["matrix"][0]["label"], "Pendampingan");
        let once = t.clone();
        change(&mut t, &action, "owner", 2000).unwrap();
        assert_eq!(t, once);
    }
    #[test]
    fn publication_respects_schedule_and_legacy_state() {
        let mut t = fixture();
        let save = json!({"op":"save-post","slug":"lembar-review","excerpt":"Versi pendek","body":"Artikel terjadwal"});
        change(&mut t, &save, "editor", 2000).unwrap();
        let publish = json!({"op":"publish-post","slug":"lembar-review","when":2200});
        assert!(change(&mut t, &publish, "editor", 2000).is_err());
        change(&mut t, &publish, "owner", 2000).unwrap();
        assert!(!public(&t, 2199).to_string().contains("Artikel terjadwal"));
        assert!(public(&t, 2200).to_string().contains("Artikel terjadwal"));
        t.get_mut("saasPosts").unwrap()[0]
            .as_object_mut()
            .unwrap()
            .remove("status");
        assert!(
            public(&t, 2200)
                .to_string()
                .contains("catatan-rilis-ringkas")
        );
    }
    #[test]
    fn legacy_link_and_projection() {
        let mut t = fixture();
        t.get_mut("saasCustomers").unwrap()[0]["_id"] = json!("convex-real");
        validate(&t).unwrap();
        let lead = json!({"op":"request-demo","name":"Contoh","email":"demo@example.test","message":"Pertanyaan privat"});
        change(&mut t, &lead, "guest", 2000).unwrap();
        let public = public(&t, 2000).to_string();
        for hidden in [
            "@example.test",
            "webhookUrl",
            "mrrCents",
            "Pertanyaan privat",
            "lembar-review",
        ] {
            assert!(!public.contains(hidden));
        }
        t.get_mut("saasSubscriptions").unwrap()[0]["customerEmail"] = json!("unknown@example.test");
        assert!(validate(&t).is_err());
    }
}
