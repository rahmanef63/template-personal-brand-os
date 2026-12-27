mod discussion;
use crate::{fleet::Tables, snapshot::valid_slug};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const PROJECTS: &str = "agencyProjects";
const ARTICLES: &str = "agencyArticles";
const PROCESS: &str = "agencyProcessSteps";

fn rows<'a>(tables: &'a Tables, table: &str) -> &'a [Value] {
    tables.get(table).map(Vec::as_slice).unwrap_or_default()
}
fn pick(row: &Value, keys: &[&str]) -> Value {
    Value::Object(
        keys.iter()
            .filter_map(|key| row.get(*key).map(|value| ((*key).into(), value.clone())))
            .collect(),
    )
}
fn text<'a>(data: &'a Value, key: &str, max: usize) -> Result<&'a str, &'static str> {
    data[key]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= max && !s.contains('\0'))
        .ok_or("Periksa isian dan panjang teks.")
}
fn slug(data: &Value) -> Result<&str, &'static str> {
    text(data, "slug", 120).and_then(|s| {
        if valid_slug(s) {
            Ok(s)
        } else {
            Err("Slug tidak valid.")
        }
    })
}
fn due(row: &Value, now: u64) -> bool {
    row["publishedAt"]
        .as_f64()
        .is_some_and(|at| at > 0.0 && at <= now as f64)
}
fn process(t: &Tables) -> Vec<Value> {
    let mut steps = rows(t, PROCESS).iter().enumerate().collect::<Vec<_>>();
    steps.sort_by(|(_, a), (_, b)| {
        a["order"]
            .as_f64()
            .unwrap_or(0.)
            .total_cmp(&b["order"].as_f64().unwrap_or(0.))
    });
    steps
        .into_iter()
        .map(|(slot, row)| {
            let mut step = pick(
                row,
                &["phase", "index", "blurb", "duration", "deliverables"],
            );
            step["slot"] = json!(slot);
            step
        })
        .collect()
}
pub fn validate(t: &Tables) -> Result<(), &'static str> {
    discussion::validate(t)?;
    for table in [PROJECTS, ARTICLES, "agencyServices"] {
        let mut seen = BTreeSet::new();
        for row in rows(t, table) {
            let key = slug(row)?;
            if !seen.insert(key) {
                return Err("Slug ganda dalam koleksi studio.");
            }
        }
    }
    Ok(())
}
const SECTIONS: &[(&str, &str, &str)] = &[
    (
        "portfolio",
        "Portofolio",
        "Proyek pilihan dan keputusan desain di baliknya.",
    ),
    (
        "services",
        "Layanan",
        "Lingkup kerja, durasi, dan hasil yang bisa dibawa pulang.",
    ),
    (
        "process",
        "Proses",
        "Tahapan kerja kami dari pertemuan pertama sampai serah terima.",
    ),
    (
        "journal",
        "Jurnal studio",
        "Catatan lapangan dari meja kerja studio.",
    ),
    ("team", "Tim", "Orang-orang di balik setiap proyek."),
    (
        "about",
        "Tentang studio",
        "Praktik desain independen untuk identitas dan produk digital.",
    ),
    (
        "contact",
        "Kontak",
        "Terangkan masalah yang ingin dipecahkan bersama studio.",
    ),
];
fn project(row: &Value) -> Value {
    let mut item = pick(
        row,
        &[
            "slug",
            "title",
            "client",
            "category",
            "brief",
            "outcome",
            "featured",
            "cover",
            "publishedAt",
        ],
    );
    item["path"] = json!(format!(
        "portfolio/{}",
        row["slug"].as_str().unwrap_or_default()
    ));
    item["kind"] = json!("project");
    item["summary"] = row["blurb"].clone();
    item
}
fn article(row: &Value) -> Value {
    let mut item = pick(
        row,
        &[
            "slug",
            "title",
            "body",
            "category",
            "author",
            "readMinutes",
            "publishedAt",
            "tags",
        ],
    );
    item["path"] = json!(format!(
        "journal/{}",
        row["slug"].as_str().unwrap_or_default()
    ));
    item["kind"] = json!("article");
    item["summary"] = row["excerpt"].clone();
    item
}
pub fn public(t: &Tables, now: u64) -> Value {
    let mut items: Vec<_> = SECTIONS.iter().map(|(path, title, summary)| json!({"path":path,"title":title,"summary":summary,"kind":"section"})).collect();
    let mut projects: Vec<_> = rows(t, PROJECTS)
        .iter()
        .filter(|r| r["status"] != "archived" && due(r, now))
        .map(project)
        .collect();
    projects.sort_by(|a, b| {
        b["featured"]
            .as_bool()
            .cmp(&a["featured"].as_bool())
            .then_with(|| {
                b["publishedAt"]
                    .as_f64()
                    .partial_cmp(&a["publishedAt"].as_f64())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    let mut articles: Vec<_> = rows(t, ARTICLES)
        .iter()
        .filter(|r| r["status"] != "draft" && due(r, now))
        .map(article)
        .collect();
    articles.sort_by(|a, b| {
        b["publishedAt"]
            .as_f64()
            .partial_cmp(&a["publishedAt"].as_f64())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    items.extend(projects);
    items.extend(articles);
    discussion::attach(t, &mut items);
    let services: Vec<_> = rows(t, "agencyServices")
        .iter()
        .map(|r| pick(r, &["name", "blurb", "priceLabel", "duration", "bullets"]))
        .collect();
    let mut team = rows(t, "agencyTeam").to_vec();
    team.sort_by(|a, b| {
        a["order"]
            .as_f64()
            .partial_cmp(&b["order"].as_f64())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let team: Vec<_> = team
        .iter()
        .map(|r| pick(r, &["name", "role", "bio", "initials", "location"]))
        .collect();
    let site = rows(t, "siteSettings")
        .first()
        .map(|r| {
            pick(
                r,
                &["siteName", "tagline", "aboutHeadline", "seoDescription"],
            )
        })
        .unwrap_or_else(|| json!({}));
    json!({"items":items,"services":services,"team":team,"steps":process(t),"studio":site})
}
pub fn desk(t: &Tables, role: &str) -> Value {
    let projects: Vec<_> = rows(t, PROJECTS)
        .iter()
        .map(|r| {
            pick(
                r,
                &[
                    "slug",
                    "title",
                    "client",
                    "category",
                    "blurb",
                    "brief",
                    "outcome",
                    "status",
                    "publishedAt",
                ],
            )
        })
        .collect();
    let articles: Vec<_> = rows(t, ARTICLES)
        .iter()
        .map(|r| {
            pick(
                r,
                &[
                    "slug",
                    "title",
                    "excerpt",
                    "body",
                    "author",
                    "category",
                    "readMinutes",
                    "status",
                    "publishedAt",
                ],
            )
        })
        .collect();
    json!({"projects":projects,"articles":articles,"process":process(t),"comments":discussion::desk(t,role,crate::now())})
}
fn edit(t: &mut Tables, data: &Value, table: &str, create: bool) -> Result<(), &'static str> {
    let key = slug(data)?;
    let entry = t.entry(table.into()).or_default();
    let prev = entry.iter().position(|r| r["slug"] == key);
    let mut row = match (create, prev) {
        (true, Some(_)) => return Err("Slug sudah digunakan."),
        (false, None) => return Err("Dokumen tidak ditemukan."),
        (false, Some(i)) => {
            if entry[i]["publishedAt"].as_f64().unwrap_or_default() > 0.
                && (table == PROJECTS || entry[i]["status"] != "draft")
            {
                return Err("Tarik publikasi sebelum menyunting.");
            }
            entry[i].clone()
        }
        (true, None) if table == PROJECTS => {
            json!({"slug":key,"featured":false,"cover":"","publishedAt":0,"status":"discovery","brief":"","outcome":""})
        }
        (true, None) => {
            json!({"slug":key,"status":"draft","publishedAt":0,"readMinutes":1,"category":"field-notes"})
        }
    };
    let required = if table == PROJECTS {
        &["title", "client", "category", "blurb"][..]
    } else {
        &["title", "author", "excerpt", "body"][..]
    };
    for field in required {
        if create || data.get(*field).is_some() {
            row[*field] = json!(text(
                data,
                field,
                if *field == "body" {
                    30_000
                } else if matches!(*field, "blurb" | "excerpt") {
                    1500
                } else {
                    180
                }
            )?);
        }
    }
    if table == PROJECTS {
        for field in ["brief", "outcome"] {
            if let Some(value) = data.get(field) {
                row[field] = json!(
                    value
                        .as_str()
                        .filter(|v| v.len() <= 15_000 && !v.contains('\0'))
                        .ok_or("Isi proyek terlalu panjang.")?
                        .trim()
                );
            }
        }
    } else {
        if let Some(value) = data.get("category") {
            if !matches!(value.as_str(), Some("field-notes" | "case-study" | "essay")) {
                return Err("Kategori jurnal tidak dikenal.");
            }
            row["category"] = value.clone();
        }
        let words = row["body"]
            .as_str()
            .unwrap_or("")
            .split_whitespace()
            .count();
        row["readMinutes"] = json!(words.div_ceil(200).max(1));
    }
    match prev {
        Some(i) => entry[i] = row,
        None => entry.push(row),
    }
    Ok(())
}
fn publish(
    t: &mut Tables,
    data: &Value,
    table: &str,
    live: bool,
    now: u64,
) -> Result<(), &'static str> {
    let key = slug(data)?;
    let row = t
        .get_mut(table)
        .and_then(|r| r.iter_mut().find(|v| v["slug"] == key))
        .ok_or("Dokumen tidak ditemukan.")?;
    if live && table == PROJECTS && row["status"] == "archived" {
        return Err("Proyek arsip tidak dapat diterbitkan.");
    }
    if live {
        if !due(row, now) || row["status"] == "draft" {
            row["publishedAt"] = json!(now);
        }
    } else {
        row["publishedAt"] = json!(0);
    }
    if table == ARTICLES {
        row["status"] = json!(if live { "published" } else { "draft" });
    }
    Ok(())
}
fn reorder(t: &mut Tables, data: &Value) -> Result<(), &'static str> {
    let slots = data["order"].as_array().ok_or("Urutan diperlukan.")?;
    let steps = t.get_mut(PROCESS).ok_or("Tahapan tidak ditemukan.")?;
    let order = slots
        .iter()
        .map(|n| {
            n.as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .filter(|&s| s < steps.len())
                .ok_or("Urutan tidak valid.")
        })
        .collect::<Result<Vec<_>, _>>()?;
    if order.len() != steps.len() || order.iter().collect::<BTreeSet<_>>().len() != steps.len() {
        return Err("Urutan harus memuat setiap tahap tepat sekali.");
    }
    for (i, slot) in order.into_iter().enumerate() {
        steps[slot]["order"] = json!(i + 1);
    }
    Ok(())
}
fn inquiry(t: &mut Tables, data: &Value, now: u64) -> Result<(), &'static str> {
    let name = text(data, "name", 160)?;
    let company = text(data, "company", 160)?;
    let email = text(data, "email", 254)?.to_ascii_lowercase();
    let topic = text(data, "topic", 2400)?;
    let (local, domain) = email.split_once('@').ok_or("Alamat email tidak valid.")?;
    if local.is_empty()
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains('@')
        || email.chars().any(char::is_whitespace)
    {
        return Err("Alamat email tidak valid.");
    }
    let leads = t.entry("agencyLeads".into()).or_default();
    let recent: Vec<_> = leads
        .iter()
        .filter(|r| {
            r["email"]
                .as_str()
                .is_some_and(|e| e.eq_ignore_ascii_case(&email))
                && r["ts"]
                    .as_u64()
                    .is_some_and(|ts| now.saturating_sub(ts) < 3_600_000)
        })
        .collect();
    if recent
        .iter()
        .any(|r| r["name"] == name && r["company"] == company && r["topic"] == topic)
    {
        return Ok(());
    }
    if recent.len() >= 3 {
        return Err("Terlalu banyak permintaan. Coba lagi nanti.");
    }
    leads.push(json!({"name":name,"company":company,"email":email,"topic":topic,"status":"new","source":"contact","ts":now}));
    Ok(())
}
pub fn change(t: &mut Tables, data: &Value, role: &str, now: u64) -> Result<(), &'static str> {
    let op = data["op"].as_str().unwrap_or("");
    if op == "agency.inquiry" {
        return inquiry(t, data, now);
    }
    if !matches!(role, "owner" | "editor") {
        return Err("Masuk untuk menyunting studio.");
    }
    match op {
        op if op.starts_with("agency.comment.") => discussion::change(t, data, role, now),
        "agency.project.create" | "agency.project.edit" => {
            edit(t, data, PROJECTS, op.ends_with("create"))
        }
        "agency.article.create" | "agency.article.edit" => {
            edit(t, data, ARTICLES, op.ends_with("create"))
        }
        "agency.process.reorder" if role == "owner" => reorder(t, data),
        "agency.project.publish" | "agency.project.unpublish" if role == "owner" => {
            publish(t, data, PROJECTS, op == "agency.project.publish", now)
        }
        "agency.article.publish" | "agency.article.unpublish" if role == "owner" => {
            publish(t, data, ARTICLES, op == "agency.article.publish", now)
        }
        _ => Err("Tindakan studio tidak tersedia untuk peran ini."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Tables {
        serde_json::from_str(include_str!("../../../fixtures/variants/agency.json")).unwrap()
    }
    const NOW: u64 = 1_720_000_000_000;
    #[test]
    fn ag_projection_preserves_legacy_published_articles_and_filters_nonpublic_records() {
        let mut t = fixture();
        validate(&t).unwrap();
        let result = public(&t, NOW);
        let payload = result.to_string();
        for private in [
            "ruang@example.invalid",
            "UPAYA_PRIVAT",
            "DRAF_AGENSI_PRIVAT",
            "INSTRUKSI_PRIVAT",
            "KOMENTAR_TERTUNDA",
            "rancangan-internal",
        ] {
            assert!(!payload.contains(private), "{private}");
        }
        let paths: Vec<_> = result["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["path"].as_str().unwrap())
            .collect();
        assert!(paths.contains(&"portfolio/lajur-pagi"));
        assert!(paths.contains(&"journal/menguji-di-kertas"));
        t.get_mut(PROJECTS).unwrap()[0]["status"] = json!("archived");
        t.get_mut(ARTICLES).unwrap()[0]["publishedAt"] = json!(NOW + 1);
        let redacted = public(&t, NOW).to_string();
        assert!(!redacted.contains("portfolio/ruang-sela"));
        assert!(!redacted.contains("journal/menguji-di-kertas"));
    }
    #[test]
    fn ag_draft_edit_release_withdraw_roles_and_retry() {
        let mut t = fixture();
        let mut cmd = json!({"op":"agency.project.create","slug":"pasar-baru","title":"Pasar Baru","client":"Tim","category":"Wayfinding","blurb":"Teaser"});
        assert!(change(&mut t, &cmd, "guest", NOW).is_err());
        change(&mut t, &cmd, "editor", NOW).unwrap();
        assert!(change(&mut t, &cmd, "editor", NOW).is_err());
        assert!(!public(&t, NOW).to_string().contains("portfolio/pasar-baru"));
        cmd = json!({"op":"agency.project.edit","slug":"pasar-baru","outcome":"Panel tercetak."});
        change(&mut t, &cmd, "editor", NOW).unwrap();
        cmd["op"] = json!("agency.project.publish");
        assert!(change(&mut t, &cmd, "editor", NOW).is_err());
        change(&mut t, &cmd, "owner", NOW).unwrap();
        let before = t.clone();
        change(&mut t, &cmd, "owner", NOW + 1).unwrap();
        assert_eq!(before, t);
        assert!(public(&t, NOW).to_string().contains("Panel tercetak."));
        cmd["op"] = json!("agency.project.edit");
        assert!(change(&mut t, &cmd, "editor", NOW).is_err());
        cmd["op"] = json!("agency.project.unpublish");
        change(&mut t, &cmd, "owner", NOW).unwrap();
        assert!(!public(&t, NOW).to_string().contains("portfolio/pasar-baru"));
    }
    #[test]
    fn ag_journal_and_permutation_are_atomic_and_replayable() {
        let mut t = fixture();
        change(&mut t,&json!({"op":"agency.article.create","slug":"satu","title":"Satu","author":"Tim","excerpt":"Inti","body":"Cerita"}),"editor",NOW).unwrap();
        change(
            &mut t,
            &json!({"op":"agency.article.publish","slug":"satu"}),
            "owner",
            NOW,
        )
        .unwrap();
        assert!(public(&t, NOW).to_string().contains("journal/satu"));
        let cmd = json!({"op":"agency.process.reorder","order":[2,0,1]});
        assert!(change(&mut t, &cmd, "editor", NOW).is_err());
        change(&mut t, &cmd, "owner", NOW).unwrap();
        assert_eq!(process(&t)[0]["phase"], "Serah terima");
        let before = t.clone();
        change(&mut t, &cmd, "owner", NOW).unwrap();
        assert_eq!(t, before);
        for order in [
            json!([1, 1, 0]),
            json!([2, 5, 0]),
            json!([1]),
            json!([1.5, 1, 2]),
        ] {
            assert!(
                change(
                    &mut t,
                    &json!({"op":"agency.process.reorder","order":order}),
                    "owner",
                    NOW
                )
                .is_err()
            );
            assert_eq!(before, t);
        }
        let dup = t[PROJECTS][0].clone();
        t.get_mut(PROJECTS).unwrap().push(dup);
        assert!(validate(&t).is_err());
    }
    #[test]
    fn ag_contact_is_local_private_server_stamped_and_bounded() {
        let mut t = fixture();
        let mut cmd = json!({"op":"agency.inquiry","name":"Contoh","company":"Lokakarya","email":"DEMO@example.invalid","topic":"Simulasi","status":"won","ts":0});
        change(&mut t, &cmd, "guest", NOW).unwrap();
        let before = t.clone();
        change(&mut t, &cmd, "guest", NOW + 1).unwrap();
        assert_eq!(before, t);
        let last = t["agencyLeads"].last().unwrap();
        assert_eq!(last["ts"], NOW);
        assert_eq!(last["status"], "new");
        assert!(!public(&t, NOW).to_string().contains("demo@example.invalid"));
        for topic in ["Dua", "Tiga"] {
            cmd["topic"] = json!(topic);
            change(&mut t, &cmd, "guest", NOW + 10).unwrap();
        }
        cmd["topic"] = json!("Empat");
        assert!(change(&mut t, &cmd, "guest", NOW + 11).is_err());
        cmd["email"] = json!("tidak-valid");
        assert!(change(&mut t, &cmd, "guest", NOW + 12).is_err());
    }
}
