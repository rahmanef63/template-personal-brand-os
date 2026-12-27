use crate::{fleet::Tables, snapshot::valid_slug};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const PLANNER: &str = "kreatorContents";
const JOURNAL: &str = "kreatorJournal";
const CHANNELS: &[&str] = &[
    "instagram",
    "tiktok",
    "youtube",
    "twitter",
    "newsletter",
    "linkedin",
];
const SECTIONS: &[(&str, &str, &str)] = &[
    (
        "posts",
        "Arsip buletin",
        "Baca kembali pengantar edisi yang telah dikirim.",
    ),
    (
        "journal",
        "Jurnal produksi",
        "Pengamatan, percobaan, dan pelajaran dari balik produksi.",
    ),
    (
        "showcase",
        "Karya pilihan",
        "Cerita yang kami buat bersama mitra kreatif.",
    ),
    (
        "pricing",
        "Paket kolaborasi",
        "Lingkup, waktu pengerjaan, dan harga setiap paket.",
    ),
    (
        "testimonials",
        "Kata mitra",
        "Pengalaman mereka yang bekerja bersama studio.",
    ),
    (
        "about",
        "Tentang studio",
        "Prinsip dan perjalanan praktik kreatif kami.",
    ),
    (
        "checkout",
        "Rincian paket",
        "Hitung perkiraan biaya paket untuk simulasi lokal.",
    ),
];
fn rows<'a>(t: &'a Tables, table: &str) -> &'a [Value] {
    t.get(table).map(Vec::as_slice).unwrap_or_default()
}
fn pick(row: &Value, keys: &[&str]) -> Value {
    Value::Object(
        keys.iter()
            .filter_map(|k| row.get(*k).map(|v| ((*k).into(), v.clone())))
            .collect(),
    )
}
fn text<'a>(data: &'a Value, key: &str, limit: usize) -> Result<&'a str, &'static str> {
    data[key]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= limit && !s.contains('\0'))
        .ok_or("Periksa isian dan panjang teks.")
}
fn slug<'a>(data: &'a Value, key: &str) -> Result<&'a str, &'static str> {
    let value = data
        .get(key)
        .and_then(Value::as_str)
        .ok_or("Slug diperlukan.")?;
    if valid_slug(value) {
        Ok(value)
    } else {
        Err("Slug tidak valid.")
    }
}
fn due(row: &Value, key: &str, now: u64) -> bool {
    row[key]
        .as_f64()
        .is_some_and(|v| v > 0.0 && v <= now as f64)
}
fn newest(mut list: Vec<Value>, field: &str) -> Vec<Value> {
    list.sort_by(|a, b| {
        b[field]
            .as_f64()
            .unwrap_or(0.)
            .total_cmp(&a[field].as_f64().unwrap_or(0.))
    });
    list
}
fn planner_key(row: &Value, slot: usize) -> String {
    row["_id"]
        .as_str()
        .map(|id| format!("id:{id}"))
        .unwrap_or_else(|| format!("row:{slot}"))
}
pub fn validate(t: &Tables) -> Result<(), &'static str> {
    for table in [JOURNAL, "kreatorPackages"] {
        let mut seen = BTreeSet::new();
        for r in rows(t, table) {
            if table == "kreatorPackages" && r.get("slug").is_none() {
                continue;
            }
            if !seen.insert(slug(r, "slug")?) {
                return Err("Slug ganda dalam koleksi kreator.");
            }
        }
    }
    Ok(())
}
pub fn public(t: &Tables, now: u64) -> Value {
    let mut items: Vec<_> = SECTIONS.iter().map(|(path, title, summary)| json!({"kind":"section","path":path,"title":title,"summary":summary})).collect();
    let journal = rows(t, JOURNAL)
        .iter()
        .filter(|r| due(r, "publishedAt", now))
        .map(|r| {
            let mut item = pick(
                r,
                &[
                    "slug",
                    "title",
                    "body",
                    "category",
                    "readMinutes",
                    "publishedAt",
                ],
            );
            item["kind"] = json!("article");
            item["path"] = json!(format!(
                "journal/{}",
                r["slug"].as_str().unwrap_or_default()
            ));
            item["summary"] = r["excerpt"].clone();
            item
        })
        .collect();
    items.extend(newest(journal, "publishedAt"));
    let public_posts = rows(t, PLANNER)
        .iter()
        .filter(|r| {
            matches!(r["status"].as_str(), Some("published" | "scheduled"))
                && due(r, "scheduledAt", now)
        })
        .map(|r| pick(r, &["title", "channel", "hook", "body", "scheduledAt"]))
        .collect();
    let issues = rows(t, "kreatorNewsletters")
        .iter()
        .filter(|r| r["status"] == "sent" && due(r, "scheduledAt", now))
        .map(|r| pick(r, &["subject", "preview", "scheduledAt"]))
        .collect();
    let showcase = rows(t, "kreatorShowcase")
        .iter()
        .filter(|r| due(r, "publishedAt", now))
        .map(|r| {
            pick(
                r,
                &["title", "kind", "client", "blurb", "metric", "publishedAt"],
            )
        })
        .collect();
    let packages: Vec<_> = rows(t, "kreatorPackages")
        .iter()
        .map(|r| {
            pick(
                r,
                &[
                    "name",
                    "tagline",
                    "price",
                    "period",
                    "bullets",
                    "turnaroundDays",
                    "slug",
                    "priceNumber",
                ],
            )
        })
        .collect();
    let testimonials: Vec<_> = rows(t, "kreatorTestimonials")
        .iter()
        .map(|r| pick(r, &["author", "role", "company", "quote"]))
        .collect();
    let timeline: Vec<_> = rows(t, "kreatorTimeline")
        .iter()
        .map(|r| pick(r, &["year", "milestone"]))
        .collect();
    let clients: Vec<_> = rows(t, "kreatorFeaturedClients")
        .iter()
        .filter_map(|r| r.get("name"))
        .collect();
    let mut principles = rows(t, "kreatorPrinciples").iter().collect::<Vec<_>>();
    principles.sort_by(|a, b| {
        a["order"]
            .as_f64()
            .unwrap_or(0.)
            .total_cmp(&b["order"].as_f64().unwrap_or(0.))
    });
    let principles: Vec<_> = principles.iter().map(|r| &r["text"]).collect();
    let studio = rows(t, "siteSettings")
        .first()
        .map(|r| {
            pick(
                r,
                &["siteName", "tagline", "aboutHeadline", "seoDescription"],
            )
        })
        .unwrap_or_else(|| json!({}));
    json!({"items":items,"studio":studio,"posts":newest(public_posts,"scheduledAt"),"issues":newest(issues,"scheduledAt"),"showcase":newest(showcase,"publishedAt"),"packages":packages,"testimonials":testimonials,"principles":principles,"timeline":timeline,"clients":clients})
}
pub fn desk(t: &Tables) -> Value {
    let planner: Vec<_> = rows(t, PLANNER)
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut item = pick(
                r,
                &["title", "channel", "hook", "body", "status", "scheduledAt"],
            );
            item["key"] = json!(planner_key(r, i));
            item
        })
        .collect();
    let journal: Vec<_> = rows(t, JOURNAL)
        .iter()
        .map(|r| {
            pick(
                r,
                &[
                    "slug",
                    "title",
                    "excerpt",
                    "body",
                    "category",
                    "readMinutes",
                    "publishedAt",
                ],
            )
        })
        .collect();
    json!({"planner":planner,"journal":journal})
}
fn content(t: &mut Tables, d: &Value, action: &str, now: u64) -> Result<(), &'static str> {
    let all = t.entry(PLANNER.into()).or_default();
    let create = action == "create";
    let key = if create {
        format!("id:{}", slug(d, "id")?)
    } else {
        text(d, "key", 180)?.into()
    };
    let pos = all
        .iter()
        .enumerate()
        .position(|(i, r)| planner_key(r, i) == key);
    let mut row = match (create, pos) {
        (true, Some(_)) => return Err("ID rencana sudah digunakan."),
        (false, None) => return Err("Rencana tidak ditemukan."),
        (true, None) => {
            json!({"_id":&key[3..],"status":"draft","scheduledAt":0,"views":0,"likes":0})
        }
        (false, Some(i)) => all[i].clone(),
    };
    match action {
        "create" | "edit" => {
            if !matches!(row["status"].as_str(), Some("idea" | "draft")) {
                return Err("Tarik publikasi atau jadwal sebelum menyunting.");
            }
            for (field, limit) in [
                ("title", 180),
                ("channel", 30),
                ("hook", 1500),
                ("body", 30_000),
            ] {
                if create || d.get(field).is_some() {
                    row[field] = json!(text(d, field, limit)?);
                }
            }
            if !CHANNELS.contains(&row["channel"].as_str().unwrap_or("")) {
                return Err("Kanal tidak dikenal.");
            }
        }
        "schedule" => {
            let at = d["scheduledAt"]
                .as_u64()
                .filter(|n| *n > now && *n <= 8_640_000_000_000_000)
                .ok_or("Jadwal harus berada di masa depan.")?;
            if row["status"] == "published"
                || (row["status"] == "scheduled" && due(&row, "scheduledAt", now))
            {
                return Err("Tarik publikasi sebelum menjadwalkan ulang.");
            }
            row["scheduledAt"] = json!(at);
            row["status"] = json!("scheduled");
        }
        "publish" => {
            if !matches!(row["status"].as_str(), Some("published" | "scheduled"))
                || !due(&row, "scheduledAt", now)
            {
                row["scheduledAt"] = json!(now);
            }
            row["status"] = json!("published");
        }
        "unpublish" => {
            row["status"] = json!("draft");
            row["scheduledAt"] = json!(0);
        }
        _ => return Err("Tindakan rencana tidak dikenal."),
    }
    match pos {
        Some(i) => all[i] = row,
        None => all.push(row),
    }
    Ok(())
}
fn journal(t: &mut Tables, d: &Value, action: &str, now: u64) -> Result<(), &'static str> {
    let key = slug(d, "slug")?;
    let entry = t.entry(JOURNAL.into()).or_default();
    let pos = entry.iter().position(|r| r["slug"] == key);
    let create = action == "create";
    let mut row = match (create, pos) {
        (true, Some(_)) => return Err("Slug jurnal sudah digunakan."),
        (false, None) => return Err("Tulisan tidak ditemukan."),
        (true, None) => {
            json!({"slug":key,"publishedAt":0,"readMinutes":1,"category":"behind-the-scenes"})
        }
        (false, Some(i)) => entry[i].clone(),
    };
    match action {
        "create" | "edit" => {
            if row["publishedAt"].as_f64().unwrap_or(0.) > 0.0 {
                return Err("Tarik publikasi sebelum menyunting.");
            }
            for (field, limit) in [("title", 180), ("excerpt", 1500), ("body", 30_000)] {
                if create || d.get(field).is_some() {
                    row[field] = json!(text(d, field, limit)?);
                }
            }
            if let Some(category) = d.get("category") {
                if !matches!(
                    category.as_str(),
                    Some("behind-the-scenes" | "lesson" | "experiment" | "essay")
                ) {
                    return Err("Kategori tidak dikenal.");
                }
                row["category"] = category.clone();
            }
            row["readMinutes"] = json!(
                row["body"]
                    .as_str()
                    .unwrap_or_default()
                    .split_whitespace()
                    .count()
                    .div_ceil(200)
                    .max(1)
            );
        }
        "publish" => {
            if !due(&row, "publishedAt", now) {
                row["publishedAt"] = json!(now);
            }
        }
        "unpublish" => row["publishedAt"] = json!(0),
        _ => return Err("Tindakan jurnal tidak dikenal."),
    }
    match pos {
        Some(i) => entry[i] = row,
        None => entry.push(row),
    }
    Ok(())
}
pub fn change(t: &mut Tables, d: &Value, role: &str, now: u64) -> Result<(), &'static str> {
    if !matches!(role, "owner" | "editor") {
        return Err("Masuk untuk menyunting rencana.");
    }
    let op = d["op"].as_str().unwrap_or("");
    let (domain, action) = op
        .rsplit_once('.')
        .ok_or("Tindakan kreator tidak dikenal.")?;
    if !matches!(action, "create" | "edit") && role != "owner" {
        return Err("Hanya pemilik dapat menerbitkan atau menjadwalkan.");
    }
    match domain {
        "kreator.content" => content(t, d, action, now),
        "kreator.journal" => journal(t, d, action, now),
        _ => Err("Tindakan kreator tidak dikenal."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_720_000_000_000;
    fn fixture() -> Tables {
        serde_json::from_str(include_str!("../../../fixtures/variants/kreator.json")).unwrap()
    }
    #[test]
    fn kr_public_projection_has_sent_issues_and_separate_channels_without_private_fields() {
        let t = fixture();
        validate(&t).unwrap();
        let v = public(&t, NOW);
        assert_eq!(v["issues"].as_array().unwrap().len(), 1);
        assert_eq!(v["posts"].as_array().unwrap().len(), 1);
        assert_eq!(v["issues"][0]["subject"], "Surat dari pasar pagi");
        let s = v.to_string();
        for private in [
            "BUKAN_SURAT_PUBLIK",
            "KREATOR_RENCANA_PRIVAT",
            "JURNAL_MASA_DEPAN",
            "BALASAN_PRIVAT",
            "fixture-order-ks",
            "buyer@example.invalid",
            "PAYOUT_PRIVAT",
            "openRate",
            "recipients",
        ] {
            assert!(!s.contains(private), "{private}");
        }
        assert!(s.contains("journal/satu-pagi-satu-cerita"));
        assert!(!s.contains("journal/catatan-esok"));
    }
    #[test]
    fn kr_content_schedule_has_exact_visibility_boundary_and_role_checks() {
        let mut t = fixture();
        let cmd = json!({"op":"kreator.content.create","id":"adegan","title":"Adegan","channel":"tiktok","hook":"Pembuka","body":"Isi spesifik"});
        assert!(change(&mut t, &cmd, "guest", NOW).is_err());
        change(&mut t, &cmd, "editor", NOW).unwrap();
        assert!(change(&mut t, &cmd, "editor", NOW).is_err());
        let key = "id:adegan";
        let edit = json!({"op":"kreator.content.edit","key":key,"title":"Adegan baru"});
        change(&mut t, &edit, "editor", NOW).unwrap();
        let mut schedule = json!({"op":"kreator.content.schedule","key":key,"scheduledAt":NOW+10});
        assert!(change(&mut t, &schedule, "editor", NOW).is_err());
        schedule["scheduledAt"] = json!(NOW);
        assert!(change(&mut t, &schedule, "owner", NOW).is_err());
        schedule["scheduledAt"] = json!(NOW + 10);
        change(&mut t, &schedule, "owner", NOW).unwrap();
        assert!(!public(&t, NOW + 9).to_string().contains("Adegan baru"));
        assert!(public(&t, NOW + 10).to_string().contains("Adegan baru"));
        assert!(change(&mut t, &edit, "editor", NOW + 11).is_err());
        let pub_cmd = json!({"op":"kreator.content.publish","key":key});
        change(&mut t, &pub_cmd, "owner", NOW + 11).unwrap();
        let before = t.clone();
        change(&mut t, &pub_cmd, "owner", NOW + 20).unwrap();
        assert_eq!(before, t);
        change(
            &mut t,
            &json!({"op":"kreator.content.unpublish","key":key}),
            "owner",
            NOW + 21,
        )
        .unwrap();
        assert!(!public(&t, NOW + 22).to_string().contains("Adegan baru"));
    }
    #[test]
    fn kr_legacy_rows_without_ids_edit_and_publish_from_desk() {
        let mut t = fixture();
        t.get_mut(PLANNER).unwrap()[1]
            .as_object_mut()
            .unwrap()
            .remove("_id");
        let key = desk(&t)["planner"][1]["key"].clone();
        change(
            &mut t,
            &json!({"op":"kreator.content.edit","key":key,"channel":"newsletter"}),
            "editor",
            NOW,
        )
        .unwrap();
        let before = t.clone();
        assert!(
            change(
                &mut t,
                &json!({"op":"kreator.content.edit","key":key,"channel":"invalid"}),
                "editor",
                NOW
            )
            .is_err()
        );
        assert_eq!(before, t);
        let draft = json!({"op":"kreator.journal.create","slug":"musik-pasar","title":"Pagi pasar","body":"Suara pintu kios.","excerpt":"Catatan","category":"lesson"});
        change(&mut t, &draft, "editor", NOW).unwrap();
        let cmd = json!({"op":"kreator.journal.publish","slug":"musik-pasar"});
        assert!(change(&mut t, &cmd, "editor", NOW).is_err());
        change(&mut t, &cmd, "owner", NOW).unwrap();
        assert!(public(&t, NOW).to_string().contains("journal/musik-pasar"));
        let before = t.clone();
        change(&mut t, &cmd, "owner", NOW + 90).unwrap();
        assert_eq!(before, t);
        change(
            &mut t,
            &json!({"op":"kreator.journal.unpublish","slug":"musik-pasar"}),
            "owner",
            NOW + 100,
        )
        .unwrap();
        assert!(
            !public(&t, NOW + 100)
                .to_string()
                .contains("journal/musik-pasar")
        );
    }
}
