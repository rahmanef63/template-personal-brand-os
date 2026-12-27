use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

pub const TABLES: [&str; 12] = [
    "posts",
    "portfolio",
    "services",
    "resources",
    "leads",
    "comments",
    "subscribers",
    "chatSessions",
    "chatMessages",
    "pages",
    "landingSections",
    "siteSettings",
];
pub const MAX: usize = 1_048_576;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Snapshot {
    pub snapshot_version: u32,
    pub exported_at: u64,
    pub tables: BTreeMap<String, Vec<Value>>,
}
fn fields(table: &str) -> (&'static str, &'static str) {
    match table {
        "posts" => (
            "slug title excerpt body cover tag author status publishedAt views readMin",
            "",
        ),
        "portfolio" => (
            "slug title category cover blurb problem approach result publishedAt",
            "",
        ),
        "services" => (
            "slug name description priceLabel period bullets featured",
            "priceNumber",
        ),
        "resources" => ("title description fileLabel gated downloads", ""),
        "leads" => ("name email topic source ts status", "message"),
        "comments" => ("postId postTitle author email body status ts", "aiFlag"),
        "subscribers" => ("email status source ts", ""),
        "chatSessions" => ("visitorId startedAt flagged", ""),
        "chatMessages" => ("sessionId role content ts", ""),
        "pages" => ("entryId slug data", ""),
        "landingSections" => ("sectionId data", ""),
        "siteSettings" => (
            "",
            "siteName tagline ownerName ownerRole ownerInitials profileImageUrl contactEmail contactPhone contactAddress brandColor themeDefault themePreset logoUrl faviconUrl socials seoDescription analyticsId aboutContent onboardedAt",
        ),
        _ => unreachable!(),
    }
}
pub fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 120
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        && !s.starts_with('-')
        && !s.ends_with('-')
}
fn valid_value(table: &str, k: &str, v: &Value) -> bool {
    match k {
        "_creationTime" | "publishedAt" | "views" | "readMin" | "priceNumber" | "downloads"
        | "ts" | "startedAt" | "onboardedAt" => {
            v.as_f64().is_some_and(|n| n.is_finite() && n >= 0.)
        }
        "featured" | "gated" | "flagged" => v.is_boolean(),
        "bullets" => v
            .as_array()
            .is_some_and(|arr| arr.iter().all(Value::is_string)),
        "aiFlag" => v.is_null() || matches!(v.as_str(), Some("spam" | "toxic")),
        "data" => v.is_object() || v.is_array(),
        "slug" if table != "pages" => v.as_str().is_some_and(valid_slug),
        "role" => matches!(v.as_str(), Some("user" | "assistant")),
        "status" => match table {
            "posts" => matches!(v.as_str(), Some("draft" | "scheduled" | "published")),
            "comments" => matches!(v.as_str(), Some("pending" | "approved" | "spam")),
            "leads" => matches!(v.as_str(), Some("new" | "contacted" | "closed")),
            "subscribers" => matches!(v.as_str(), Some("pending" | "confirmed" | "unsubscribed")),
            _ => false,
        },
        "_id" | "postId" | "sessionId" | "entryId" | "sectionId" => {
            v.as_str().is_some_and(|s| !s.trim().is_empty())
        }
        _ => v.is_string(),
    }
}
impl Snapshot {
    pub fn seed() -> Self {
        serde_json::from_str(include_str!("../../fixtures/personal-brand-v1.json")).unwrap()
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.snapshot_version != 1 {
            return Err("Versi cadangan tidak didukung.");
        }
        if self.tables.len() != TABLES.len() || !TABLES.iter().all(|k| self.tables.contains_key(*k))
        {
            return Err("Harus ada tepat 12 tabel Personal Brand v1.");
        }
        if self.tables["siteSettings"].len() > 1 {
            return Err("Konfigurasi situs ganda.");
        }
        if serde_json::to_vec(self)
            .map_err(|_| "JSON tidak valid.")?
            .len()
            > MAX
        {
            return Err("Batas cadangan 1 MiB.");
        }
        let mut ids = HashSet::new();
        for name in TABLES {
            let (req, opt) = fields(name);
            let mut keys = HashSet::new();
            for item in &self.tables[name] {
                let row = item.as_object().ok_or("Baris bukan objek.")?;
                if !req.split_whitespace().all(|key| row.contains_key(key)) {
                    return Err("Kolom wajib tidak lengkap.");
                }
                for (key, val) in row {
                    if !["_id", "_creationTime"].contains(&key.as_str())
                        && !req
                            .split_whitespace()
                            .chain(opt.split_whitespace())
                            .any(|f| f == key)
                    {
                        return Err("Kolom di luar skema.");
                    }
                    if !valid_value(name, key, val) {
                        return Err("Tipe atau nilai kolom tidak sesuai.");
                    }
                    if ["slug", "entryId", "sectionId"].contains(&key.as_str())
                        && !keys.insert((key, val.as_str().unwrap()))
                    {
                        return Err("Identitas konten ganda.");
                    }
                }
                if let Some(id) = row.get("_id").and_then(Value::as_str)
                    && !ids.insert((name, id))
                {
                    return Err("ID ganda.");
                }
            }
        }
        for (child, key, parent) in [
            ("comments", "postId", "posts"),
            ("chatMessages", "sessionId", "chatSessions"),
        ] {
            if self.tables[child]
                .iter()
                .any(|v| !ids.contains(&(parent, v[key].as_str().unwrap())))
            {
                return Err("Relasi induk hilang. Pemulihan dibatalkan.");
            }
        }
        Ok(())
    }
    pub fn public(&self, now: u64) -> Value {
        let mut result = json!({});
        let mut site = json!({"siteName":"Studio","ownerName":"Studio","ownerInitials":"ST","ownerRole":"","tagline":"","brandColor":"#b43c24","seoDescription":"","themeDefault":"light"});
        if let Some(settings) = self.tables["siteSettings"].first() {
            for k in crate::media::SITE {
                if settings[k]
                    .as_str()
                    .is_some_and(|s| s.starts_with("/media/") || crate::compose::preset(s))
                {
                    site[k] = settings[k].clone()
                }
            }
            for k in [
                "siteName",
                "ownerName",
                "ownerInitials",
                "ownerRole",
                "tagline",
                "brandColor",
                "seoDescription",
                "themeDefault",
            ] {
                if let Some(v) = settings.get(k) {
                    site[k] = v.clone()
                }
            }
        }
        result["site"] = site;
        for k in ["posts", "services", "portfolio", "resources"] {
            let mut items: Vec<Value> = self.tables[k]
                .iter()
                .filter(|v| {
                    k != "posts"
                        || (v["status"] == "published"
                            && v["publishedAt"].as_f64().unwrap_or(f64::MAX) <= now as f64)
                })
                .cloned()
                .collect();
            for v in &mut items {
                v.as_object_mut().unwrap().remove("_id");
                v.as_object_mut().unwrap().remove("_creationTime");
                // Never leak unresolved provider URLs, query strings or opaque
                // storage IDs through a published post or portfolio cover.
                if matches!(k, "posts" | "portfolio")
                    && !v["cover"].as_str().is_some_and(|s| {
                        crate::compose::renderable(s)
                            || (s.starts_with('/')
                                && !s.starts_with("//")
                                && !s.contains(['?', '#', '\\'])
                                && !s.contains("..")
                                && !s.starts_with("/api/"))
                    })
                {
                    v["cover"] = json!("");
                }
            }
            if k == "posts" || k == "portfolio" {
                items.sort_by(|a, b| {
                    b["publishedAt"]
                        .as_f64()
                        .partial_cmp(&a["publishedAt"].as_f64())
                        .unwrap()
                });
            }
            result[k] = Value::Array(items);
        }
        result
    }
}
