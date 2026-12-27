use crate::fleet::Tables;
use crate::snapshot::valid_slug;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;

fn rows<'a>(t: &'a Tables, name: &str) -> &'a [Value] {
    t.get(name).map(Vec::as_slice).unwrap_or_default()
}

fn case_slug(name: &str) -> String {
    // Same NFKD, punctuation removal, whitespace collapse and 64-character limit as slugify in the source.
    let mut result = String::new();
    for c in name.to_lowercase().nfkd() {
        if c.is_ascii_alphanumeric() || c == '_' {
            result.push(c);
        } else if (c.is_whitespace() || c == '-') && !result.is_empty() && !result.ends_with('-') {
            result.push('-');
        }
    }
    result.trim_matches('-').chars().take(64).collect()
}

fn known_parent<'a>(
    t: &'a Tables,
    table: &str,
    reference: &Value,
) -> Result<Option<&'a Value>, &'static str> {
    let parents = rows(t, table);
    let id = reference
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("Referensi kosong.")?;
    if let Some(parent) = parents.iter().find(|r| r["_id"] == id) {
        return Ok(Some(parent));
    }
    // Source v1 strips Convex IDs even from parent rows. Preserve those archives
    // without guessing links; creating or issuing a bill still needs an exact match.
    if parents.iter().any(|r| r.get("_id").is_none()) {
        return Ok(None);
    }
    Err("Referensi induk tidak ditemukan.")
}

pub fn validate(t: &Tables) -> Result<(), &'static str> {
    for table in [
        "konsultanProposals",
        "konsultanContracts",
        "konsultanProjects",
        "konsultanInvoices",
    ] {
        for row in rows(t, table) {
            known_parent(t, "konsultanClients", &row["clientId"])?;
            let relationship = match table {
                "konsultanContracts" => Some(("konsultanProposals", "proposalId")),
                "konsultanProjects" => Some(("konsultanContracts", "contractId")),
                "konsultanInvoices" => Some(("konsultanProjects", "projectId")),
                _ => None,
            };
            if let Some((target, field)) = relationship
                && let Some(parent) = known_parent(t, target, &row[field])?
                && parent["clientId"] != row["clientId"]
            {
                return Err("Klien tidak sesuai dengan relasi proyek.");
            }
        }
    }
    for entry in rows(t, "konsultanDocuments") {
        known_parent(t, "konsultanProjects", &entry["projectId"])?;
    }
    for entry in rows(t, "konsultanCalendarEvents") {
        if let Some(cid) = entry.get("clientId") {
            known_parent(t, "konsultanClients", cid)?;
        }
        if let Some(pid) = entry.get("projectId")
            && let Some(project) = known_parent(t, "konsultanProjects", pid)?
            && entry
                .get("clientId")
                .is_some_and(|cid| *cid != project["clientId"])
        {
            return Err("Klien agenda tidak sesuai.");
        }
    }
    for table in ["konsultanKbArticles", "konsultanServices", "konsultanTeam"] {
        let mut slugs = BTreeSet::new();
        for r in rows(t, table) {
            let slug = r["slug"].as_str().ok_or("Slug kosong.")?;
            if !valid_slug(slug) || !slugs.insert(slug) {
                return Err("Slug publik tidak valid atau ganda.");
            }
        }
    }
    let mut cases = BTreeSet::new();
    for project in rows(t, "konsultanProjects") {
        if !project["progress"]
            .as_f64()
            .is_some_and(|p| (0.0..=100.0).contains(&p))
        {
            return Err("Persentase proyek tidak valid.");
        }
        if project["status"] == "delivered" {
            let slug = case_slug(project["name"].as_str().unwrap_or_default());
            if slug.is_empty() || !cases.insert(slug) {
                return Err("Alamat studi kasus tidak unik.");
            }
        }
    }
    Ok(())
}

fn ordered<'a>(t: &'a Tables, name: &str) -> Vec<&'a Value> {
    let mut list = rows(t, name).iter().collect::<Vec<_>>();
    list.sort_by(|a, b| {
        a["order"]
            .as_f64()
            .unwrap_or(0.)
            .total_cmp(&b["order"].as_f64().unwrap_or(0.))
    });
    list
}
fn group(items: &mut Vec<Value>, path: &str, title: &str, summary: &str) {
    items.push(json!({"kind":"group","path":path,"title":title,"summary":summary}));
}
pub fn public(t: &Tables, _now: u64) -> Value {
    let mut items = Vec::new();
    for p in rows(t, "konsultanProjects")
        .iter()
        .filter(|p| p["status"] == "delivered")
    {
        let slug = case_slug(p["name"].as_str().unwrap_or_default());
        if !slug.is_empty() {
            items.push(json!({"kind":"case","path":format!("case-studies/{slug}"),"title":p["name"],"summary":p["description"],"category":"Studi kasus"}));
        }
    }
    if !items.is_empty() {
        group(
            &mut items,
            "case-studies",
            "Studi kasus",
            "Pendampingan yang telah diselesaikan.",
        );
    }
    for a in rows(t, "konsultanKbArticles")
        .iter()
        .filter(|a| a["status"] == "published")
    {
        if let Some(slug) = a["slug"].as_str().filter(|s| valid_slug(s)) {
            items.push(json!({"kind":"insight","path":format!("insights/{slug}"),"title":a["title"],"summary":a["summary"],"category":a["category"],"body":a["body"],"author":a["author"]}));
        }
    }
    if items.iter().any(|i| i["kind"] == "insight") {
        group(
            &mut items,
            "insights",
            "Catatan praktik",
            "Cara kami meneliti dan mendampingi tim.",
        );
    }
    for s in ordered(t, "konsultanServices") {
        if let Some(slug) = s["slug"].as_str().filter(|s| valid_slug(s)) {
            items.push(json!({"kind":"service","path":format!("services/{slug}"),"title":s["name"],"summary":s["tagline"],"category":"Layanan","duration":s["durationLabel"],"price":s["priceLabel"],"bullets":s["bullets"],"outcomes":s["outcomes"]}));
        }
    }
    if items.iter().any(|i| i["kind"] == "service") {
        group(
            &mut items,
            "services",
            "Layanan",
            "Pilih bentuk pendampingan.",
        );
    }
    let team = ordered(t, "konsultanTeam")
        .into_iter()
        .map(|r| json!({"name":r["name"],"role":r["role"],"city":r["city"],"bio":r["bio"]}))
        .collect::<Vec<_>>();
    if !team.is_empty() {
        group(&mut items, "team", "Tim", "Orang di balik praktik.");
    }
    let faq = ordered(t, "konsultanFaqs")
        .into_iter()
        .map(|r| json!({"question":r["question"],"answer":r["answer"]}))
        .collect::<Vec<_>>();
    if !faq.is_empty() {
        group(
            &mut items,
            "faq",
            "Pertanyaan umum",
            "Persiapan sebelum memulai pendampingan.",
        );
    }
    group(
        &mut items,
        "contact",
        "Kirim brief",
        "Ceritakan proses yang ingin ditinjau.",
    );
    let site = rows(t, "siteSettings").first();
    json!({"items":items,"team":team,"faq":faq,"title":site.map(|s|&s["siteName"]),"intro":site.map(|s|&s["tagline"])})
}

pub fn desk(t: &Tables) -> Value {
    let drafts=rows(t,"konsultanKbArticles").iter().filter(|r|r["status"]=="draft").map(|r|json!({"slug":r["slug"],"title":r["title"],"summary":r["summary"],"body":r["body"]})).collect::<Vec<_>>();
    json!({"drafts":drafts})
}

fn text<'a>(v: &'a Value, key: &str, limit: usize) -> Result<&'a str, &'static str> {
    v[key]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().count() <= limit && !s.contains('\0'))
        .ok_or("Isian kosong atau terlalu panjang.")
}

fn issue_invoice(t: &mut Tables, d: &Value, now: u64) -> Result<(), &'static str> {
    let id = text(d, "id", 160)?;
    let invoice = rows(t, "konsultanInvoices")
        .iter()
        .find(|r| r["_id"] == id)
        .ok_or("Tagihan tidak ditemukan.")?;
    if invoice["status"] != "draft" {
        return Err("Hanya draf yang dapat diterbitkan.");
    }
    let project = known_parent(t, "konsultanProjects", &invoice["projectId"])?
        .ok_or("Identitas proyek belum terverifikasi.")?;
    let contract = known_parent(t, "konsultanContracts", &project["contractId"])?
        .ok_or("Identitas kontrak belum terverifikasi.")?;
    let proposal = known_parent(t, "konsultanProposals", &contract["proposalId"])?
        .ok_or("Identitas proposal belum terverifikasi.")?;
    known_parent(t, "konsultanClients", &invoice["clientId"])?
        .ok_or("Identitas klien belum terverifikasi.")?;
    if contract["status"] != "signed"
        || proposal["status"] != "accepted"
        || contract["clientId"] != invoice["clientId"]
        || project["clientId"] != invoice["clientId"]
        || proposal["clientId"] != invoice["clientId"]
    {
        return Err("Tagihan memerlukan kontrak yang ditandatangani klien ini.");
    }
    if !invoice["dueAt"].as_f64().is_some_and(|n| n >= now as f64) {
        return Err("Tanggal jatuh tempo telah lewat.");
    }
    if rows(t, "konsultanInvoices")
        .iter()
        .any(|v| v["_id"] != id && v["number"] == invoice["number"])
    {
        return Err("Nomor tagihan ganda.");
    }
    let target = t
        .get_mut("konsultanInvoices")
        .and_then(|r| r.iter_mut().find(|r| r["_id"] == id))
        .ok_or("Tagihan tidak ditemukan.")?;
    target["status"] = json!("sent");
    target["issuedAt"] = json!(now);
    Ok(())
}

pub fn change(t: &mut Tables, d: &Value, role: &str, now: u64) -> Result<(), &'static str> {
    match d["op"].as_str() {
        Some("issue-invoice") if role == "owner" => issue_invoice(t, d, now),
        Some("save-insight" | "publish-insight") if matches!(role, "owner" | "editor") => {
            let publishing = d["op"] == "publish-insight";
            if publishing && role != "owner" {
                return Err("Publikasi memerlukan pemilik.");
            }
            let slug = text(d, "slug", 120)?;
            let row = t
                .get_mut("konsultanKbArticles")
                .and_then(|list| list.iter_mut().find(|r| r["slug"] == slug))
                .ok_or("Artikel tidak ditemukan.")?;
            if row["status"] != "draft" {
                return Err("Hanya draf yang dapat disunting.");
            }
            if publishing {
                row["status"] = json!("published");
            } else {
                let summary = text(d, "summary", 1500)?;
                let body = text(d, "body", 20000)?;
                row["summary"] = json!(summary);
                row["body"] = json!(body);
            }
            row["updatedAt"] = json!(now);
            Ok(())
        }
        Some("send-brief") if matches!(role, "owner" | "editor" | "guest") => {
            let name = text(d, "name", 200)?;
            let email = text(d, "email", 320)?.to_lowercase();
            let message = text(d, "message", 5000)?;
            let mut parts = email.split('@');
            let local = parts.next().unwrap_or_default();
            let domain = parts.next().unwrap_or_default();
            if local.is_empty()
                || domain.split('.').count() < 2
                || domain.split('.').any(str::is_empty)
                || parts.next().is_some()
                || email.chars().any(|c| c.is_whitespace() || c.is_control())
            {
                return Err("Surel tidak valid.");
            }
            let recent = rows(t, "konsultanContactSubmissions").iter().filter(|r| {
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
            t.entry("konsultanContactSubmissions".into())
                .or_default()
                .push(json!({"name":name,"email":email,"message":message,"status":"new","ts":now}));
            Ok(())
        }
        _ => Err("Aksi atau peran tidak diizinkan."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Tables {
        serde_json::from_str(include_str!("../../../fixtures/variants/konsultan.json")).unwrap()
    }
    #[test]
    fn billing_requires_owner_and_matching_signed_relationships() {
        let mut t = fixture();
        let action = json!({"op":"issue-invoice","id":"tagihan-1"});
        assert!(validate(&t).is_ok());
        let before = t.clone();
        assert!(change(&mut t, &action, "editor", 3000).is_err());
        assert_eq!(t, before);
        change(&mut t, &action, "owner", 3000).unwrap();
        assert_eq!(t["konsultanInvoices"][0]["status"], "sent");
        let after = t.clone();
        assert!(change(&mut t, &action, "owner", 4000).is_err());
        assert_eq!(t, after);
        let mut broken = fixture();
        broken.get_mut("konsultanProjects").unwrap()[1]["clientId"] = json!("other");
        assert!(validate(&broken).is_err());
        assert!(change(&mut broken, &action, "owner", 3000).is_err());
    }
    #[test]
    fn orphaned_legacy_ids_survive_archiving_but_cannot_issue_bills() {
        let mut t = fixture();
        for p in t.get_mut("konsultanProjects").unwrap() {
            p.as_object_mut().unwrap().remove("_id");
        }
        assert!(validate(&t).is_ok());
        assert!(
            change(
                &mut t,
                &json!({"op":"issue-invoice","id":"tagihan-1"}),
                "owner",
                3000
            )
            .is_err()
        );
    }
    #[test]
    fn draft_and_inbox_are_private() {
        let mut t = fixture();
        let invalid =
            json!({"op":"send-brief","email":"a@@b.test","name":"Uji","message":"Kirim privat"});
        assert!(change(&mut t, &invalid, "guest", 3000).is_err());
        let contact = json!({"op":"send-brief","email":"A@example.test","name":"Uji","message":"Kirim privat"});
        change(&mut t, &contact, "guest", 3000).unwrap();
        let p = public(&t, 3000).to_string();
        for hidden in [
            "Kirim privat",
            "@example.test",
            "Ketentuan privat",
            "Rincian proyek privat",
            "catatan-draft",
        ] {
            assert!(!p.contains(hidden));
        }
        let save = json!({"op":"save-insight","slug":"catatan-draft","summary":"Ringkasan untuk tinjauan","body":"Isi akhir"});
        change(&mut t, &save, "editor", 3000).unwrap();
        let publish = json!({"op":"publish-insight","slug":"catatan-draft"});
        assert!(change(&mut t, &publish, "editor", 3000).is_err());
        change(&mut t, &publish, "owner", 3000).unwrap();
        assert!(public(&t, 3000).to_string().contains("Isi akhir"));
    }
    #[test]
    fn legacy_case_name_slug() {
        assert_eq!(case_slug(" Café—ABC / Opsi_2  "), "cafeabc-opsi_2");
    }
}
