// The legacy allowlist comes from backup.ts, the wider contract from each
// pinned schema.ts and its feature tables. No code from Convex runs here.
use crate::snapshot::{MAX, Snapshot, valid_slug};
use crate::variants;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    sync::LazyLock,
};

pub const PERSONAL: &str = "personal-brand-os";
const MAX_SAFE_INTEGER: u64 = (1_u64 << 53) - 1;
pub type Tables = BTreeMap<String, Vec<Value>>;
pub type Check = Result<(), &'static str>;
#[derive(Deserialize)]
pub struct Scope {
    pub commit: String,
    pub tables: Vec<String>,
    pub uncovered: Vec<String>,
}
pub static SCOPES: LazyLock<BTreeMap<String, Scope>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../src/lib/scopes.json")).unwrap());
static SCHEMA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../domain.json")).unwrap());

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Archive {
    pub snapshot_version: u32,
    pub template_id: String,
    pub source_commit: String,
    pub exported_at: u64,
    pub tables: Tables,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub media: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub composition_tenant: Option<String>,
}

fn matches_field(rule: &Value, value: &Value) -> bool {
    match rule[0].as_str() {
        Some("string") => value.is_string(),
        Some("number") => value.as_f64().is_some_and(f64::is_finite),
        Some("boolean") => value.is_boolean(),
        Some("null") => value.is_null(),
        Some("literal") => value == &rule[1],
        Some("any") => true,
        Some("id") => value.as_str().is_some_and(|v| !v.trim().is_empty()),
        Some("optional") => matches_field(&rule[1], value),
        Some("array") => value
            .as_array()
            .is_some_and(|a| a.iter().all(|v| matches_field(&rule[1], v))),
        Some("object") => matches_object(&rule[1], value, false),
        Some("union") => rule.as_array().unwrap()[1..]
            .iter()
            .any(|r| matches_field(r, value)),
        _ => false,
    }
}

fn matches_object(rule: &Value, v: &Value, system: bool) -> bool {
    let Some(row) = v.as_object() else {
        return false;
    };
    let fields = rule.as_object().expect("compiled table fields");
    fields.iter().all(|(key, r)| match row.get(key) {
        Some(val) => matches_field(r, val),
        None => r[0] == "optional",
    }) && row.iter().all(|(key, val)| {
        fields.contains_key(key)
            || system
                && match key.as_str() {
                    "_id" => val.as_str().is_some_and(|s| !s.trim().is_empty()),
                    "_creationTime" => val.as_f64().is_some_and(|n| n >= 0.0),
                    _ => false,
                }
    })
}

fn validate_threads(rows: &[Value]) -> Check {
    let by_id: BTreeMap<_, _> = rows
        .iter()
        .filter_map(|r| Some((r["_id"].as_str()?, r)))
        .collect();
    let mut done = HashSet::new();
    for row in rows {
        let mut current = row;
        let mut path = HashSet::new();
        while let Some(parent) = current["parentId"].as_str() {
            let target = by_id.get(parent).ok_or("Induk komentar tidak tersedia.")?;
            if ["tenantId", "targetKind", "targetId"]
                .iter()
                .any(|k| target[*k] != current[*k])
            {
                return Err("Balasan berada di luar percakapan.");
            }
            if done.contains(parent) {
                break;
            }
            if !path.insert(parent) {
                return Err("Siklus balasan komentar.");
            }
            current = target;
        }
        done.extend(path);
    }
    Ok(())
}

// Match offline_order's IDR limit so browser backup round trips stay exact.
fn positive_amount(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .filter(|n| (1..=MAX_SAFE_INTEGER).contains(n))
}

fn validate_payments(t: &Tables) -> Check {
    let Some(payments) = t.get("paymentOrders") else {
        return Ok(());
    };
    let mut requests = HashSet::new();
    for e in &t["paymentWebhookEvents"] {
        if let Some(id) = e["requestId"].as_str()
            && (id.trim().is_empty() || !requests.insert((e["provider"].as_str(), id)))
        {
            return Err("Identitas peristiwa pembayaran ganda atau kosong.");
        }
    }
    let mut orders = BTreeMap::new();
    for p in payments {
        if p.get("snapToken").is_some() || p.get("checkoutUrl").is_some() {
            return Err("Jangan impor token atau tautan pembayaran ke lingkungan contoh.");
        }
        let amount = positive_amount(&p["amount"]).ok_or("Nominal pembayaran tidak valid.")?;
        if p["currency"] != "IDR" {
            return Err("Mata uang pembayaran tidak valid.");
        }
        orders.insert(p["orderId"].as_str().unwrap(), amount);
    }
    let mut matched = HashSet::new();
    for kind in ["pbOrders", "kreatorOrders", "wirausahaOrders"] {
        if let Some(rows) = t.get(kind) {
            for order in rows {
                if kind == "wirausahaOrders" && order.get("orderId").is_none() {
                    continue;
                }
                let lines = order["items"].as_array().unwrap();
                if lines.is_empty() {
                    return Err("Pesanan kosong.");
                }
                let mut total = 0_u64;
                for line in lines {
                    let qty = line["qty"]
                        .as_u64()
                        .filter(|n| (1..=99).contains(n))
                        .ok_or("Jumlah pesanan tidak valid.")?;
                    let price = positive_amount(&line["price"]).ok_or("Harga tidak valid.")?;
                    total = qty
                        .checked_mul(price)
                        .and_then(|n| total.checked_add(n))
                        .filter(|n| *n <= MAX_SAFE_INTEGER)
                        .ok_or("Total pesanan tidak valid.")?;
                }
                let oid = order["orderId"].as_str().unwrap();
                let payment = orders
                    .get(oid)
                    .ok_or("Referensi pembayaran tidak ditemukan.")?;
                if *payment != total {
                    return Err("Nilai pesanan dan pembayaran berbeda.");
                }
                matched.insert(oid);
            }
        }
    }
    if orders.keys().any(|oid| !matched.contains(oid)) {
        return Err("Pembayaran tanpa pesanan yang sesuai.");
    }
    Ok(())
}

impl Archive {
    pub fn fixture(id: &str) -> Self {
        let mut tables: Tables =
            serde_json::from_str(variants::fixture(id)).expect("variant fixture");
        if id == PERSONAL {
            tables.extend(Snapshot::seed().tables);
            tables.get_mut("services").unwrap()[1]["priceNumber"] = json!(3_000_000);
        }
        if id == "wirausaha-os"
            && let Some(row) = tables
                .get_mut("wirausahaOrders")
                .and_then(|orders| orders.first_mut())
        {
            row["orderId"] = json!("WU-DEMO-1");
        }
        let scope = &SCOPES[id];
        // Only seed creation can supply empty collections. Imported archives
        // must explicitly supply every table in the selected format.
        let mut common: Tables =
            serde_json::from_str(include_str!("../../fixtures/variants/common.json")).unwrap();
        for name in scope.tables.iter().chain(&scope.uncovered) {
            let rows = tables.entry(name.clone()).or_default();
            if rows.is_empty()
                && let Some(data) = common.remove(name)
            {
                *rows = data;
            }
        }
        Self {
            snapshot_version: 2,
            template_id: id.into(),
            source_commit: scope.commit.clone(),
            exported_at: 1798200000000,
            tables,
            media: BTreeMap::new(),
            composition_tenant: None,
        }
    }
    /// Preserve the established v2 wire field, even for archives without images.
    /// It identifies the intended destination, not a signature or proof of origin.
    pub fn bind_tenant(&mut self, tenant: &str) -> Check {
        if self
            .composition_tenant
            .as_deref()
            .is_some_and(|v| v != tenant)
        {
            return Err("Cadangan berasal dari tenant lain.");
        }
        if let Some(threads) = self.tables.get("comment_threads")
            && threads
                .iter()
                .any(|row| !row["tenantId"].is_null() && row["tenantId"] != tenant)
        {
            return Err("Tenant percakapan tidak cocok.");
        }
        self.composition_tenant = Some(tenant.to_owned());
        Ok(())
    }
    /// Counts only. Never send row contents in the replacement preview.
    pub fn replacement_review(&self, incoming: &Self, legacy: bool, unmarked: bool) -> Value {
        let scope = &SCOPES[&self.template_id];
        let mut changed = 0;
        let mut preserved = 0;
        let tables: Vec<Value> = self
            .tables
            .iter()
            .map(|(name, current)| {
                let proposed = &incoming.tables[name];
                let effect = if legacy && scope.uncovered.contains(name) {
                    preserved += 1;
                    "preserved"
                } else if current != proposed {
                    changed += 1;
                    "changed"
                } else {
                    "same"
                };
                json!({"name":name,"before":current.len(),"after":proposed.len(),"effect":effect})
            })
            .collect();
        json!({"tenant":incoming.composition_tenant,"changed":changed,
            "preserved":preserved,"tables":tables,"unmarkedV2":unmarked})
    }
    pub fn legacy(&self) -> Snapshot {
        let scope = &SCOPES[&self.template_id];
        Snapshot {
            snapshot_version: 1,
            exported_at: self.exported_at,
            tables: self
                .tables
                .iter()
                .filter(|(k, _)| scope.tables.contains(k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        }
    }
    pub fn incoming(&self, raw: &Value) -> Result<(Self, Value), &'static str> {
        let scope = &SCOPES[&self.template_id];
        let legacy = raw["snapshotVersion"] == 1;
        if !legacy
            && let Some(tag) = raw.get("compositionTenant")
            && (tag.as_str().is_none()
                || self
                    .composition_tenant
                    .as_ref()
                    .is_some_and(|active| tag != active))
        {
            return Err("Penanda tenant cadangan tidak cocok.");
        }
        let incoming = if legacy {
            let old: Snapshot = serde_json::from_value(raw.clone())
                .map_err(|_| "Struktur cadangan v1 tidak valid.")?;
            if self.template_id == PERSONAL {
                old.validate()?;
            }
            if old.tables.len() != scope.tables.len()
                || !scope.tables.iter().all(|k| old.tables.contains_key(k))
            {
                return Err("Tabel v1 tidak lengkap atau salah template.");
            }
            let mut merged = self.clone();
            merged.exported_at = old.exported_at;
            merged.tables.extend(old.tables);
            crate::media::prune(&mut merged);
            merged
        } else {
            serde_json::from_value(raw.clone())
                .map_err(|_| "Versi atau format cadangan tidak didukung.")?
        };
        incoming.validate(&self.template_id)?;
        let mut counts = BTreeMap::new();
        for (k, rows) in &incoming.tables {
            if !legacy || scope.tables.contains(k) {
                counts.insert(k.to_string(), rows.len());
            }
        }
        let mut report = json!({"ok":true,"tables":counts.len(),"records":counts.values().sum::<usize>(),"counts":counts,"manual":[],"legacy":legacy,"templateId":self.template_id});
        if legacy {
            report["manual"] = json!(scope.uncovered);
        }
        Ok((incoming, report))
    }
    pub fn validate(&self, id: &str) -> Check {
        let scope = SCOPES.get(id).ok_or("Template tidak dikenali.")?;
        if (id != PERSONAL && !self.media.is_empty())
            || self.snapshot_version != 2
            || self.template_id != id
            || self.source_commit != scope.commit
        {
            return Err("Template, versi, atau commit sumber tidak cocok.");
        }
        if self.exported_at > MAX_SAFE_INTEGER
            || serde_json::to_vec(self)
                .map_err(|_| "JSON tidak valid.")?
                .len()
                > MAX
        {
            return Err("Waktu ekspor tidak valid atau berkas melampaui 1 MiB.");
        }
        let fields = SCHEMA[id].as_object().unwrap();
        if self.tables.len() != fields.len() || !fields.keys().all(|k| self.tables.contains_key(k))
        {
            return Err("Tabel domain v2 tidak lengkap atau salah template.");
        }
        if self.tables["siteSettings"].len() > 1 {
            return Err("Konfigurasi situs ganda.");
        }
        for (name, rows) in &self.tables {
            let mut unique = HashSet::new();
            for row in rows {
                if !matches_object(&fields[name], row, true) {
                    #[cfg(debug_assertions)]
                    eprintln!("Schema mismatch in {id}/{name}");
                    return Err("Kolom atau tipe data tidak sesuai skema.");
                }
                for col in ["_id", "slug", "entryId", "sectionId", "orderId"] {
                    if let Some(s) = row.get(col).and_then(Value::as_str)
                        && ((s.trim().is_empty()
                            && !(name == "pages"
                                && col == "slug"
                                && row["data"]["systemPage"] == true))
                            || !unique.insert((col, s)))
                    {
                        return Err("ID atau slug kosong atau ganda.");
                    }
                }
                if name == "siteSettings" && row.get("inviteKey").is_some() {
                    return Err("Kunci undangan tidak boleh diimpor.");
                }
            }
        }
        if let Some(rows) = self.tables.get("comment_threads") {
            validate_threads(rows)?;
        }
        validate_payments(&self.tables)?;
        if id == PERSONAL {
            self.legacy().validate()?;
            return crate::compose::validate(&self.tables);
        }
        variants::validate(id, &self.tables)?;
        let projected = self.public(crate::now());
        let mut paths = HashSet::new();
        for item in projected["items"]
            .as_array()
            .ok_or("Daftar publik tidak valid.")?
        {
            let path = item["path"].as_str().ok_or("Tautan publik tidak valid.")?;
            let case_path = id == "konsultan-os"
                && path.strip_prefix("case-studies/").is_some_and(|key| {
                    (1..=64).contains(&key.len())
                        && key.bytes().all(|c| {
                            c.is_ascii_lowercase() || c.is_ascii_digit() || b"-_".contains(&c)
                        })
                });
            if !paths.insert(path)
                || !(case_path || path.split('/').all(valid_slug))
                || !item["title"].is_string()
                || !item["summary"].is_string()
            {
                return Err("Periksa judul, ringkasan dan slug halaman publik.");
            }
        }
        Ok(())
    }
    pub fn public(&self, now: u64) -> Value {
        if self.template_id == PERSONAL {
            let mut out = self.legacy().public(now);
            crate::compose::project(&self.tables, &mut out);
            out
        } else {
            let mut result = variants::public(&self.template_id, &self.tables, now);
            if let Some(site) = self.tables["siteSettings"].first() {
                result["identity"] = json!({"siteName":site["siteName"],"seoDescription":site["seoDescription"],"tagline":site["tagline"]});
            }
            result
        }
    }
}
