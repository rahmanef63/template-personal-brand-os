use crate::fleet::Tables;
use crate::snapshot::valid_slug;
use serde_json::{Value, json};
use std::collections::HashSet;
use unicode_normalization::UnicodeNormalization;

fn rows<'a>(t: &'a Tables, table: &str) -> &'a [Value] {
    t.get(table).map(Vec::as_slice).unwrap_or_default()
}

fn text<'a>(v: &'a Value, key: &str, limit: usize) -> Result<&'a str, &'static str> {
    v[key]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().count() <= limit && !s.contains('\0'))
        .ok_or("Teks kosong atau terlalu panjang.")
}

fn has_document(t: &Tables, id: &str) -> bool {
    rows(t, "risetDocuments").iter().any(|r| r["_id"] == id)
}

pub fn validate(t: &Tables) -> Result<(), &'static str> {
    for table in ["risetPublications", "risetInsights"] {
        let mut seen = HashSet::new();
        for r in rows(t, table) {
            let slug = r["slug"].as_str().ok_or("Slug wajib diisi.")?;
            if !valid_slug(slug) || !seen.insert(slug) {
                return Err("Slug harus unik dalam koleksi dan aman untuk URL.");
            }
        }
    }
    for r in rows(t, "risetProjects") {
        if !r["progress"]
            .as_f64()
            .is_some_and(|n| (0.0..=100.0).contains(&n))
        {
            return Err("Progres proyek harus antara 0 dan 100.");
        }
    }
    // v1 seeds store aliases such as "doc-1" without ever assigning them to
    // the inserted Convex documents. Preserve these historical strings. New
    // note and citation writes below always verify the actual document ID.
    Ok(())
}

fn directories() -> Vec<Value> {
    [
        ("publications","Publikasi","Laporan dan naskah yang telah terbit."),
        ("insights","Catatan metode","Pengamatan dan praktik dari meja riset."),
        ("library","Perpustakaan","Telusuri publikasi berdasarkan judul atau kata kunci."),
        ("citations","Sitasi publik","Referensi yang disusun dari metadata publikasi terbit."),
        ("reading-list","Daftar bacaan","Bacaan pilihan beserta alasan membacanya."),
        ("about","Tentang arsip","Prinsip kerja dan riwayat studio."),
    ].iter().map(|(path,title,summary)| json!({"path":path,"title":title,"summary":summary,"kind":"directory"})).collect()
}

fn safe_href(v: &Value) -> Value {
    let Some(url) = v.as_str() else {
        return Value::Null;
    };
    let internal = url.starts_with('/') && !url.starts_with("//") && !url.contains('\\');
    // Public links are emitted as data and Svelte escapes their text.
    if (internal || url.starts_with("https://") || url.starts_with("http://"))
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
        && !url.contains('\\')
    {
        json!(url)
    } else {
        Value::Null
    }
}

// The page builder persists an unrestricted JSON blob. Return only the
// display fields for the eleven block types in its published PageBlock union.
fn page_sections(page: &Value) -> Vec<Value> {
    let mut output = Vec::new();
    for b in page["blocks"].as_array().into_iter().flatten() {
        let mut lines: Vec<&str> = Vec::new();
        let mut heading = b["heading"].as_str().unwrap_or("");
        let mut link = Value::Null;
        let mut link_label = "";
        match b["kind"].as_str() {
            Some("hero" | "cta") => {
                heading = b["headline"].as_str().unwrap_or("");
                lines.extend(b["sub"].as_str());
                link = safe_href(&b["cta"]["href"]);
                link_label = b["cta"]["label"].as_str().unwrap_or("");
            }
            Some("text") => lines.extend(b["body"].as_str()),
            Some("testimonial") => {
                lines.extend(b["quote"].as_str());
                lines.extend(b["author"].as_str());
                lines.extend(b["role"].as_str());
            }
            Some("video") => {
                lines.extend(b["caption"].as_str());
                link = safe_href(&b["src"]);
                link_label = "Buka video";
            }
            Some("image-gallery") => {
                for image in b["images"].as_array().into_iter().flatten() {
                    lines.extend(image["alt"].as_str());
                }
            }
            Some("logo-cloud") => {
                for logo in b["logos"].as_array().into_iter().flatten() {
                    lines.extend(logo["label"].as_str());
                }
            }
            Some("feature-list" | "faq" | "stats") => {
                let (title, body) = match b["kind"].as_str() {
                    Some("faq") => ("q", "a"),
                    Some("stats") => ("value", "label"),
                    _ => ("title", "body"),
                };
                for row in b["items"].as_array().into_iter().flatten() {
                    lines.extend(row[title].as_str());
                    lines.extend(row[body].as_str());
                }
            }
            Some("pricing-table") => {
                for tier in b["tiers"].as_array().into_iter().flatten() {
                    for key in ["name", "price", "period"] {
                        lines.extend(tier[key].as_str());
                    }
                    lines.extend(
                        tier["bullets"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str),
                    );
                }
            }
            _ => continue,
        }
        output.push(json!({"heading":heading,"lines":lines,"link":link,"label":link_label}));
    }
    output
}

pub fn public(t: &Tables, now: u64) -> Value {
    let mut items = Vec::new();
    let mut publications: Vec<_> = rows(t, "risetPublications")
        .iter()
        .filter(|r| r["status"] == "published")
        .collect();
    publications.sort_by(|a, b| {
        b["year"]
            .as_i64()
            .cmp(&a["year"].as_i64())
            .then_with(|| a["slug"].as_str().cmp(&b["slug"].as_str()))
    });
    for r in publications {
        let Some(slug) = r["slug"].as_str().filter(|s| valid_slug(s)) else {
            continue;
        };
        items.push(json!({"path":format!("publications/{slug}"),"kind":"publication","title":r["title"],"summary":r["abstract"],"authors":r["authors"],"year":r["year"],"venue":r["venue"],"type":r["type"],"keywords":r["keywords"],"doi":r["doi"],"pages":r["pages"],"pdf":safe_href(&r["pdfHref"])}));
    }
    let mut insights: Vec<_> = rows(t, "risetInsights")
        .iter()
        .filter(|r| {
            r["status"] == "published" && r["publishedAt"].as_f64().is_some_and(|n| n <= now as f64)
        })
        .collect();
    insights.sort_by(|a, b| {
        b["publishedAt"]
            .as_f64()
            .partial_cmp(&a["publishedAt"].as_f64())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for r in insights {
        let Some(slug) = r["slug"].as_str().filter(|s| valid_slug(s)) else {
            continue;
        };
        items.push(json!({"path":format!("insights/{slug}"),"kind":"insight","title":r["title"],"summary":r["excerpt"],"authors":r["author"],"readMinutes":r["readMinutes"],"category":r["category"],"keywords":r["tags"],"body":r["body"]}));
    }
    items.extend(directories());
    for row in rows(t, "pages") {
        let p = &row["data"];
        let Some(path) = row["slug"].as_str() else {
            continue;
        };
        if p["systemPage"] == true
            || p["status"] != "published"
            || !path.split('/').all(valid_slug)
            || !p["title"].is_string()
        {
            continue;
        }
        items.push(json!({"kind":"page","path":path,"title":p["title"],"summary":p["description"].as_str().unwrap_or(""),"sections":page_sections(p)}));
    }
    let reading:Vec<_>=rows(t,"risetReadingList").iter().filter(|r|r["status"]=="published").map(|r|json!({"title":r["title"],"source":r["source"],"why":r["why"],"year":r["year"],"href":safe_href(&r["href"])})).collect();
    let ordered = |table| {
        let mut values: Vec<_> = rows(t, table)
            .iter()
            .filter(|r| r["status"] == "published")
            .collect();
        values.sort_by(|a, b| {
            a["order"]
                .as_f64()
                .partial_cmp(&b["order"].as_f64())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        values
    };
    let principles: Vec<_> = ordered("risetAboutPrinciples")
        .iter()
        .map(|r| &r["text"])
        .collect();
    let timeline: Vec<_> = ordered("risetAboutTimeline")
        .iter()
        .map(|r| json!({"year":r["year"],"milestone":r["milestone"]}))
        .collect();
    let branding = rows(t, "siteSettings").first();
    json!({"title":branding.and_then(|b|b["siteName"].as_str()).unwrap_or("Riset Kit"),
        "intro":branding.and_then(|b|b["tagline"].as_str()).unwrap_or("Telusuri publikasi, catatan metode, dan bahan bacaan dari studio."),
        "items":items,"reading":reading,"principles":principles,"timeline":timeline})
}

pub fn desk(t: &Tables) -> Value {
    let papers:Vec<_>=rows(t,"risetPublications").iter().map(|r| json!({"slug":r["slug"],"title":r["title"],"status":r["status"],"authors":r["authors"],"abstract":r["abstract"],"year":r["year"],"venue":r["venue"],"type":r["type"]})).collect();
    let insights: Vec<_> = rows(t, "risetInsights")
        .iter()
        .map(|r| json!({"slug":r["slug"],"title":r["title"],"status":r["status"]}))
        .collect();
    json!({"papers":papers,"insights":insights})
}

fn write_paper(t: &mut Tables, d: &Value) -> Result<(), &'static str> {
    let slug = text(d, "slug", 120)?;
    if !valid_slug(slug) {
        return Err("Gunakan slug dengan huruf kecil, angka, atau tanda hubung.");
    }
    let title = text(d, "title", 240)?;
    let summary = text(d, "abstract", 12000)?;
    let authors = text(d, "authors", 600)?;
    let venue = text(d, "venue", 240)?;
    let year = d["year"]
        .as_u64()
        .filter(|y| (1..=9999).contains(y))
        .ok_or("Tahun tidak valid.")?;
    let kind = d["type"]
        .as_str()
        .filter(|k| {
            matches!(
                *k,
                "journal" | "preprint" | "conference" | "report" | "chapter"
            )
        })
        .ok_or("Jenis publikasi tidak valid.")?;
    let table = t.entry("risetPublications".into()).or_default();
    let idx = table.iter().position(|r| r["slug"] == slug);
    if idx.is_some_and(|i| table[i]["status"] != "draft") {
        return Err("Tarik publikasi sebelum menyuntingnya.");
    }
    let mut next = idx
        .map(|i| table[i].clone())
        .unwrap_or_else(|| json!({"slug":slug,"keywords":[],"doi":"","status":"draft"}));
    for (key, val) in [
        ("title", title),
        ("abstract", summary),
        ("authors", authors),
        ("venue", venue),
        ("type", kind),
    ] {
        next[key] = json!(val);
    }
    next["year"] = json!(year);
    if let Some(i) = idx {
        table[i] = next;
    } else {
        table.push(next);
    }
    Ok(())
}

fn write_private(t: &mut Tables, d: &Value, cite: bool, now: u64) -> Result<(), &'static str> {
    let doc = text(d, "docId", 160)?;
    if !has_document(t, doc) {
        return Err("Dokumen rujukan tidak ditemukan.");
    }
    let id = text(d, "id", 160)?;
    let name = if cite { "risetCitations" } else { "risetNotes" };
    let table = t.get_mut(name).ok_or("Koleksi belum tersedia.")?;
    let idx = table.iter().position(|r| r["_id"] == id);
    let mut r = idx
        .map(|i| table[i].clone())
        .unwrap_or_else(|| json!({"_id":id}));
    if cite {
        let style = d["style"]
            .as_str()
            .filter(|s| matches!(*s, "APA" | "MLA" | "IEEE" | "Chicago" | "BibTeX"))
            .ok_or("Gaya sitasi tidak valid.")?;
        r["style"] = json!(style);
        r["rendered"] = json!(text(d, "rendered", 6000)?);
        r["bibKey"] = json!(text(d, "bibKey", 120)?);
        r["docId"] = json!(doc);
        if idx.is_none() {
            r["addedAt"] = json!(now);
        }
    } else {
        r["title"] = json!(text(d, "title", 240)?);
        r["body"] = json!(text(d, "body", 12000)?);
        let mut linked: Vec<_> = r["linkedDocIds"].as_array().cloned().unwrap_or_default();
        if !linked.iter().any(|v| v == doc) {
            linked.push(json!(doc));
        }
        r["linkedDocIds"] = json!(linked);
        if idx.is_none() {
            r["tags"] = json!([]);
        }
        if idx.is_some_and(|i| table[i] == r) {
            return Ok(());
        }
        r["updatedAt"] = json!(now);
    }
    if let Some(i) = idx {
        table[i] = r;
    } else {
        table.push(r);
    }
    Ok(())
}

fn document_key(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .nfc()
        .collect()
}

fn add_document(t: &mut Tables, d: &Value, now: u64) -> Result<(), &'static str> {
    if d.as_object().is_some_and(|fields| {
        fields.keys().any(|key| {
            !matches!(
                key.as_str(),
                "op" | "requestId"
                    | "revision"
                    | "tenant"
                    | "title"
                    | "authors"
                    | "year"
                    | "fileLabel"
                    | "abstract"
                    | "tag"
                    | "pages"
            )
        })
    }) {
        return Err("Masukkan metadata dokumen yang tersedia pada formulir.");
    }
    let id = format!("rk-doc-{}", text(d, "requestId", 100)?);
    let title = text(d, "title", 240)?;
    let authors = text(d, "authors", 600)?;
    let label = text(d, "fileLabel", 160)?;
    let tag = text(d, "tag", 80)?;
    let summary = d["abstract"]
        .as_str()
        .map(str::trim)
        .filter(|s| s.chars().count() <= 12_000 && !s.contains('\0'))
        .ok_or("Abstrak tidak valid atau terlalu panjang.")?;
    let year = d["year"]
        .as_u64()
        .filter(|n| (1900..=2100).contains(n))
        .ok_or("Tahun harus antara 1900 dan 2100.")?;
    let pages = d["pages"]
        .as_u64()
        .filter(|n| *n <= 100_000)
        .ok_or("Jumlah halaman harus berupa bilangan bulat antara 0 dan 100.000.")?;
    let title_key = document_key(title);
    let authors_key = document_key(authors);
    let documents = t
        .get_mut("risetDocuments")
        .ok_or("Koleksi dokumen belum tersedia.")?;
    if documents.iter().any(|row| {
        row["_id"] == id
            || (row["year"].as_f64() == Some(year as f64)
                && document_key(row["title"].as_str().unwrap_or_default()) == title_key
                && document_key(row["authors"].as_str().unwrap_or_default()) == authors_key)
    }) {
        return Err("Dokumen dengan judul, penulis, dan tahun tersebut sudah ada.");
    }
    documents.insert(
        0,
        json!({"_id":id,"title":title,"authors":authors,"year":year,"fileLabel":label,
            "abstract":summary,"tag":tag,"status":"uploaded","uploadedAt":now,"pages":pages,
            "highlights":0}),
    );
    Ok(())
}

pub fn change(t: &mut Tables, d: &Value, role: &str, now: u64) -> Result<(), &'static str> {
    if !matches!(role, "owner" | "editor") {
        return Err("Masuk untuk menyunting.");
    }
    match d["op"].as_str() {
        Some("save-publication") => write_paper(t, d),
        Some("add-document") if role == "owner" => add_document(t, d, now),
        Some("publish-publication" | "publish-insight") if role == "owner" => {
            let table = if d["op"] == "publish-insight" {
                "risetInsights"
            } else {
                "risetPublications"
            };
            let slug = text(d, "slug", 120)?;
            let publish = d["publish"].as_bool().ok_or("Pilih status publikasi.")?;
            let r = t
                .get_mut(table)
                .and_then(|v| v.iter_mut().find(|r| r["slug"] == slug))
                .ok_or("Naskah tidak ditemukan.")?;
            r["status"] = json!(if publish { "published" } else { "draft" });
            Ok(())
        }
        Some("save-note" | "save-citation") if role == "owner" => {
            write_private(t, d, d["op"] == "save-citation", now)
        }
        _ => Err("Tindakan tidak diizinkan."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seed() -> Tables {
        serde_json::from_str(include_str!("../../../fixtures/variants/riset.json")).unwrap()
    }
    #[test]
    fn published_projection_and_closed_detail_routes() {
        let mut t = seed();
        assert!(validate(&t).is_ok());
        let before = public(&t, u64::MAX).to_string();
        for s in [
            "indeks-ruang-baca",
            "mitra@example.invalid",
            "studio2025privat",
            "Memo penelaah internal",
            "rk-doc-atlas",
        ] {
            assert!(!before.contains(s));
        }
        let publish = json!({"op":"publish-publication","slug":"indeks-ruang-baca","publish":true});
        assert!(change(&mut t, &publish, "editor", 2).is_err());
        change(&mut t, &publish, "owner", 2).unwrap();
        assert!(
            public(&t, u64::MAX)
                .to_string()
                .contains("publications/indeks-ruang-baca")
        );
        let stable = t.clone();
        change(&mut t, &publish, "owner", 3).unwrap();
        assert_eq!(t, stable);
        assert!(
            !public(&t, 0)
                .to_string()
                .contains("insights/mencatat-perubahan-naungan")
        );
    }
    #[test]
    fn builder_projects_published_display_fields_only() {
        let mut t = seed();
        let page = &mut t.get_mut("pages").unwrap()[1]["data"];
        page["blocks"][0]["privateMemo"] = json!("hidden-owner-field");
        page["blocks"][0]["cta"] = json!({"label":"Invalid","href":"javascript:bad"});
        let dto = public(&t, u64::MAX);
        let page = dto["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["path"] == "methodology")
            .unwrap();
        assert_eq!(page["sections"][0]["heading"], "Mulai dari satu ruas");
        assert!(page["sections"][0]["link"].is_null());
        assert!(!dto.to_string().contains("hidden-owner-field"));
        t.get_mut("pages").unwrap()[1]["data"]["status"] = json!("draft");
        assert!(
            !public(&t, u64::MAX)["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["path"] == "methodology")
        );
    }

    #[test]
    fn draft_edit_retains_metadata_and_requires_unpublishing() {
        let mut t = seed();
        let data = json!({"op":"save-publication","slug":"indeks-ruang-baca","title":"Revisi","abstract":"Abstrak","authors":"Tim","year":2025,"venue":"Studio","type":"report"});
        change(&mut t, &data, "editor", 1).unwrap();
        assert_eq!(t["risetPublications"][2]["keywords"], json!(["arsip"]));
        let mut invalid = data.clone();
        invalid["slug"] = json!("atlas-ruang-teduh");
        let stable = t.clone();
        assert!(change(&mut t, &invalid, "editor", 2).is_err());
        assert_eq!(t, stable);
        let duplicate = t["risetPublications"][0].clone();
        t.get_mut("risetPublications").unwrap().push(duplicate);
        assert!(validate(&t).is_err());
    }
    #[test]
    fn private_notes_and_citations_verify_links_and_preserve_retries() {
        let mut t = seed();
        let add =
            json!({"op":"save-note","id":"fresh","docId":"rk-doc-atlas","title":"A","body":"B"});
        assert!(change(&mut t, &add, "editor", 1).is_err());
        change(&mut t, &add, "owner", 1).unwrap();
        let stable = t.clone();
        change(&mut t, &add, "owner", 2).unwrap();
        assert_eq!(t, stable);
        let mut bad = add.clone();
        bad["docId"] = json!("missing");
        assert!(change(&mut t, &bad, "owner", 2).is_err());
        assert_eq!(t, stable);
        let cite = json!({"op":"save-citation","id":"b","docId":"rk-doc-atlas","style":"IEEE","bibKey":"ref1","rendered":"Referensi privat"});
        change(&mut t, &cite, "owner", 1).unwrap();
        let s = t.clone();
        change(&mut t, &cite, "owner", 3).unwrap();
        assert_eq!(s, t);
        assert!(!desk(&t).to_string().contains("Referensi privat"));
        assert!(
            !public(&t, u64::MAX)
                .to_string()
                .contains("Referensi privat")
        );
        assert_eq!(safe_href(&json!("javascript:alert(1)")), Value::Null);
        assert_eq!(safe_href(&json!("//bad.invalid")), Value::Null);
    }
}
