use crate::fleet::Tables;
use crate::snapshot::valid_slug;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn rows<'a>(tables: &'a Tables, name: &str) -> &'a [Value] {
    tables.get(name).map(Vec::as_slice).unwrap_or_default()
}

fn integer(v: &Value) -> Option<u64> {
    let n = v.as_f64()?;
    ((0.0..=9_007_199_254_740_991.0).contains(&n) && n.fract() == 0.0).then_some(n as u64)
}

// The original seed stores p-1…p-4 in the catalog even when products have Convex IDs.
// Match those links only to their original SKU; never infer identity from row order.
fn product_index(t: &Tables, catalog: &Value) -> Option<usize> {
    let reference = catalog["productId"].as_str()?;
    let seed_sku = match reference {
        "p-1" => Some("KSG-01"),
        "p-2" => Some("RBC-02"),
        "p-3" => Some("TT-001"),
        "p-4" => Some("CSI-1"),
        _ => None,
    };
    let mut matches = rows(t, "wirausahaProducts")
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            p["_id"] == reference
                || p["sku"] == reference
                || seed_sku.is_some_and(|sku| p["sku"] == sku)
        });
    let (index, _) = matches.next()?;
    matches.next().is_none().then_some(index)
}

fn active_unit<'a>(t: &'a Tables, product: &Value) -> Option<&'a Value> {
    let reference = product["businessId"].as_str()?;
    let seed_name = match reference {
        "biz-1" => Some("Warung Kopi Senja"),
        "biz-2" => Some("Toko Bahan Sejahtera"),
        "biz-3" => Some("Cuci Bersih Express"),
        _ => None,
    };
    let mut businesses = rows(t, "wirausahaBusinesses")
        .iter()
        .filter(|b| b["_id"] == reference || seed_name.is_some_and(|name| b["name"] == name));
    let business = businesses.next()?;
    (business["status"] == "active" && businesses.next().is_none()).then_some(business)
}

fn unit_price(catalog: &Value) -> Option<u64> {
    const MAX: u64 = 1_000_000_000_000;
    if let Some(value) = catalog.get("price") {
        return integer(value).filter(|price| (1..=MAX).contains(price));
    }
    // Legacy labels include "Rp 22.000", "Rp 7.000 / kg" and "Rp 22k".
    // A range or an ambiguous decimal must never silently turn into a different price.
    let label = catalog["priceLabel"].as_str()?.trim().to_lowercase();
    let amount = label.split('/').next()?.trim();
    let amount = amount
        .strip_prefix("idr")
        .or_else(|| amount.strip_prefix("rp"))
        .unwrap_or(amount)
        .trim();
    let (number, multiplier) = ["juta", "jt", "ribu", "rb", "k"]
        .iter()
        .find_map(|suffix| {
            amount.strip_suffix(suffix).map(|n| {
                (
                    n.trim(),
                    if matches!(*suffix, "juta" | "jt") {
                        1_000_000u64
                    } else {
                        1_000u64
                    },
                )
            })
        })
        .unwrap_or((amount, 1));
    let whole = if number.contains('.') {
        let groups = number.split('.').collect::<Vec<_>>();
        if groups[0].is_empty() || groups[0].len() > 3 || groups[1..].iter().any(|s| s.len() != 3) {
            return None;
        }
        groups.concat()
    } else {
        number.to_owned()
    };
    if whole.is_empty() || !whole.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    whole
        .parse::<u64>()
        .ok()?
        .checked_mul(multiplier)
        .filter(|n| (1..=MAX).contains(n))
}

fn rupiah(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::from("Rp ");
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

pub fn validate(t: &Tables) -> Result<(), &'static str> {
    for table in ["wirausahaCatalog", "wirausahaJournal"] {
        let mut seen = BTreeSet::new();
        for r in rows(t, table) {
            let slug = r["slug"].as_str().ok_or("Slug kosong.")?;
            if !valid_slug(slug) || !seen.insert(slug) {
                return Err("Slug publik tidak valid atau ganda.");
            }
        }
    }
    if rows(t, "wirausahaProducts")
        .iter()
        .any(|p| integer(&p["stock"]).is_none())
    {
        return Err("Stok harus berupa bilangan bulat nonnegatif.");
    }
    if rows(t, "wirausahaOrders").iter().any(|o| {
        o["items"].as_array().is_some_and(|lines| {
            lines
                .iter()
                .any(|line| integer(&line["qty"]).unwrap_or(0) == 0)
        })
    }) {
        return Err("Jumlah produk dalam pesanan tidak valid.");
    }
    Ok(())
}

fn group(items: &mut Vec<Value>, path: &str, title: &str, summary: &str) {
    items.push(json!({"path":path,"title":title,"summary":summary,"kind":"group"}));
}

pub fn public(t: &Tables, now: u64) -> Value {
    let mut items = Vec::new();
    for c in rows(t, "wirausahaCatalog") {
        let Some(slug) = c["slug"].as_str().filter(|s| valid_slug(s)) else {
            continue;
        };
        let product = product_index(t, c).map(|i| &rows(t, "wirausahaProducts")[i]);
        let unit = product.and_then(|p| active_unit(t, p));
        items.push(json!({"kind":"product","path":format!("catalog/{slug}"),"slug":slug,"title":c["name"],
            "summary":c["blurb"],"category":c["category"],"priceLabel":c["priceLabel"],"price":unit_price(c),
            "unit":unit.map(|u|json!({"name":u["name"],"city":u["city"],"type":u["type"]})),
            "available":unit.is_some() && product.is_some_and(|p| integer(&p["stock"]).unwrap_or(0)>0) && unit_price(c).is_some()}));
    }
    if !items.is_empty() {
        group(
            &mut items,
            "catalog",
            "Katalog",
            "Produk dan jasa dari unit usaha kami.",
        );
        group(
            &mut items,
            "checkout",
            "Simulasi pesanan",
            "Coba pesan produk dari stok lokal.",
        );
    }
    if items.iter().any(|p| p["unit"].is_object()) {
        group(
            &mut items,
            "services",
            "Produk & jasa multi-unit",
            "Jelajahi katalog menurut unit usaha.",
        );
    }
    group(
        &mut items,
        "contact",
        "Hubungi pasar",
        "Tanyakan produk, pemasok, atau kerja sama.",
    );
    for j in rows(t, "wirausahaJournal") {
        if let Some(slug) = j["slug"].as_str().filter(|s| valid_slug(s))
            && integer(&j["publishedAt"]).is_some_and(|ts| ts <= now)
        {
            items.push(json!({"path":format!("journal/{slug}"),"kind":"journal","title":j["title"],
                    "summary":j["excerpt"],"body":j["body"],"category":j["category"],"author":j["author"]}));
        }
    }
    if items.iter().any(|i| i["kind"] == "journal") {
        group(
            &mut items,
            "journal",
            "Jurnal",
            "Kabar dan cerita dari produsen.",
        );
    }
    let stores:Vec<_>=rows(t,"wirausahaStores").iter().map(|s|json!({"name":s["name"],"address":s["address"],"city":s["city"],"hours":s["hours"]})).collect();
    if !stores.is_empty() {
        group(&mut items, "stores", "Outlet", "Lokasi dan jam buka toko.");
    }
    let reviews: Vec<_> = rows(t, "wirausahaReviews")
        .iter()
        .filter(|r| integer(&r["publishedAt"]).is_some_and(|v| v <= now))
        .map(|r| {
            json!({
                "author":r["author"],"body":r["body"],"city":r["city"],"rating":r["rating"]
            })
        })
        .collect();
    if !reviews.is_empty() {
        group(&mut items, "testimoni", "Testimoni", "Pengalaman pembeli.");
    }
    let site = rows(t, "siteSettings").first();
    json!({"title":site.map(|s|&s["siteName"]).unwrap_or(&Value::Null),"intro":site.map(|s|&s["tagline"]).unwrap_or(&Value::Null),"items":items,"stores":stores,"reviews":reviews})
}

pub fn desk(t: &Tables) -> Value {
    let inventory = rows(t, "wirausahaCatalog")
        .iter()
        .filter_map(|c| {
            let p = rows(t, "wirausahaProducts").get(product_index(t, c)?)?;
            Some(json!({"slug":c["slug"],"name":c["name"],"stock":p["stock"]}))
        })
        .collect::<Vec<_>>();
    json!({"inventory":inventory})
}

pub fn change(t: &mut Tables, data: &Value, role: &str, now: u64) -> Result<(), &'static str> {
    match data["op"].as_str() {
        Some("set-stock") if matches!(role, "owner" | "editor") => {
            let slug = data["slug"].as_str().ok_or("Pilih produk.")?;
            let catalog = rows(t, "wirausahaCatalog")
                .iter()
                .find(|c| c["slug"] == slug)
                .ok_or("Produk tidak ditemukan.")?;
            let index = product_index(t, catalog).ok_or("Tautan inventori belum terverifikasi.")?;
            let stock = integer(&data["stock"])
                .filter(|n| *n <= 1_000_000)
                .ok_or("Jumlah stok tidak valid.")?;
            t.get_mut("wirausahaProducts").ok_or("Inventori kosong.")?[index]["stock"] =
                json!(stock);
            Ok(())
        }
        Some("add-supplier") if role == "owner" => add_supplier(t, data, now),
        Some("send-market-inquiry") if matches!(role, "guest" | "editor" | "owner") => {
            inquiry(t, data, now)
        }
        Some("reserve-stock") if matches!(role, "guest" | "editor" | "owner") => {
            reserve(t, data, now)
        }
        _ => Err("Aksi atau peran tidak diizinkan."),
    }
}

fn add_supplier(t: &mut Tables, data: &Value, now: u64) -> Result<(), &'static str> {
    let field = |key: &str, limit: usize| {
        data[key]
            .as_str()
            .map(str::trim)
            .filter(|s| s.chars().count() <= limit && !s.chars().any(char::is_control))
            .ok_or("Periksa format dan panjang informasi pemasok.")
    };
    let name = field("name", 160)?;
    if name.is_empty() {
        return Err("Isi nama pemasok.");
    }
    let contact = field("contactPerson", 160)?;
    let city = field("city", 120)?;
    let phone = field("phone", 32)?;
    if !phone.is_empty()
        && (!(7..=15).contains(&phone.bytes().filter(u8::is_ascii_digit).count())
            || !phone
                .strip_prefix('+')
                .unwrap_or(phone)
                .chars()
                .all(|c| c.is_ascii_digit() || "- ().".contains(c)))
    {
        return Err("Nomor telepon pemasok tidak valid.");
    }
    let category = field("category", 24)?;
    if !matches!(
        category,
        "Bahan baku" | "Kemasan" | "Logistik" | "Jasa" | "Lainnya"
    ) {
        return Err("Pilih kategori pemasok.");
    }
    let terms = field("terms", 12)?;
    if !matches!(terms, "COD" | "Cash" | "Net 7" | "Net 14" | "Net 30") {
        return Err("Pilih syarat pembayaran.");
    }
    let lead_days = integer(&data["leadTimeDays"])
        .filter(|days| *days <= 365)
        .ok_or("Waktu tunggu harus 0–365 hari dalam bilangan bulat.")?;
    let linked = data["linkedSkus"]
        .as_array()
        .filter(|list| list.len() <= 32)
        .ok_or("Tautkan maksimal 32 SKU inventori.")?;
    let mut seen = BTreeSet::new();
    let mut skus = Vec::with_capacity(linked.len());
    for value in linked {
        let sku = value
            .as_str()
            .map(str::trim)
            .filter(|sku| !sku.is_empty() && sku.chars().count() <= 128)
            .ok_or("SKU pemasok tidak valid.")?;
        if !seen.insert(sku) {
            return Err("SKU pemasok dicantumkan lebih dari sekali.");
        }
        if rows(t, "wirausahaProducts")
            .iter()
            .filter(|product| product["sku"] == sku)
            .take(2)
            .count()
            != 1
        {
            return Err("SKU pemasok tidak cocok dengan satu produk inventori.");
        }
        skus.push(sku);
    }
    let mut supplier = json!({
        "name":name,"contactPerson":contact,"phone":phone,"city":city,
        "category":category,"terms":terms,"leadTimeDays":lead_days,"linkedSkus":skus
    });
    if let Some(note) = data.get("note") {
        let note = note
            .as_str()
            .map(str::trim)
            .filter(|s| {
                s.chars().count() <= 2000
                    && !s
                        .chars()
                        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
            })
            .ok_or("Catatan pemasok terlalu panjang atau tidak valid.")?;
        if !note.is_empty() {
            supplier["note"] = json!(note);
        }
    }
    let suppliers = t.entry("wirausahaSuppliers".into()).or_default();
    let mut sequence = suppliers.len();
    loop {
        let id = format!("sup-{now}-{sequence}");
        if !suppliers.iter().any(|row| row["_id"] == id) {
            supplier["_id"] = json!(id);
            break;
        }
        sequence += 1;
    }
    suppliers.push(supplier);
    Ok(())
}

fn inquiry(t: &mut Tables, d: &Value, now: u64) -> Result<(), &'static str> {
    let field = |k: &str, n: usize| -> Result<&str, &'static str> {
        let s = match d.get(k) {
            None => "",
            Some(v) => v.as_str().ok_or("Format isian tidak valid.")?.trim(),
        };
        if s.chars().count() > n || s.contains('\0') {
            return Err("Isian terlalu panjang atau tidak valid.");
        }
        Ok(s)
    };
    let name = field("name", 200)?;
    let message = field("message", 5000)?;
    let email = field("email", 320)?.to_lowercase();
    let phone = field("whatsapp", 100)?;
    let topic = field("topic", 500)?;
    if name.is_empty() || message.chars().count() < 4 || (email.is_empty() && phone.is_empty()) {
        return Err("Lengkapi nama, pesan, dan surel atau WhatsApp.");
    }
    if !email.is_empty() {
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
    }
    if !phone.is_empty()
        && (!(7..=15).contains(&phone.bytes().filter(u8::is_ascii_digit).count())
            || !phone
                .chars()
                .all(|c| c.is_ascii_digit() || "+- ()".contains(c)))
    {
        return Err("Nomor WhatsApp tidak valid.");
    }
    let recent = rows(t, "wirausahaLeads").iter().filter(|r| {
        r["ts"]
            .as_u64()
            .is_some_and(|ts| now.saturating_sub(ts) < 60_000)
    });
    if recent.clone().count() >= 24
        || recent
            .filter(|r| {
                (!email.is_empty()
                    && r["email"]
                        .as_str()
                        .is_some_and(|e| e.eq_ignore_ascii_case(&email)))
                    || (!phone.is_empty() && r["whatsapp"] == phone)
            })
            .count()
            >= 3
    {
        return Err("Batas pengiriman menit ini tercapai.");
    }
    let mut lead =
        json!({"name":name,"message":message,"source":"Contact form","ts":now,"status":"new"});
    for (key, value) in [
        ("email", email.as_str()),
        ("whatsapp", phone),
        ("topic", topic),
    ] {
        if !value.is_empty() {
            lead[key] = json!(value);
        }
    }
    t.entry("wirausahaLeads".into()).or_default().push(lead);
    Ok(())
}

fn reserve(t: &mut Tables, data: &Value, now: u64) -> Result<(), &'static str> {
    let requested = data["lines"]
        .as_array()
        .filter(|v| !v.is_empty() && v.len() <= 20)
        .ok_or("Pilih 1–20 produk.")?;
    let mut quantities = BTreeMap::<usize, u64>::new();
    let mut lines = Vec::new();
    let mut business = None;
    let mut total = 0u64;
    for line in requested {
        let slug = line["slug"]
            .as_str()
            .filter(|s| valid_slug(s))
            .ok_or("Slug produk tidak valid.")?;
        let qty = integer(&line["qty"])
            .filter(|n| (1..=99).contains(n))
            .ok_or("Jumlah harus antara 1 dan 99.")?;
        let c = rows(t, "wirausahaCatalog")
            .iter()
            .find(|c| c["slug"] == slug)
            .ok_or("Produk tidak ditemukan.")?;
        let index = product_index(t, c).ok_or("Tautan inventori belum terverifikasi.")?;
        let p = &rows(t, "wirausahaProducts")[index];
        if active_unit(t, p).is_none() {
            return Err("Unit usaha belum tersedia.");
        }
        let seller = p["businessId"]
            .as_str()
            .ok_or("Unit usaha belum tersedia.")?;
        if business.is_some_and(|b| b != seller) {
            return Err("Pilih produk dari satu unit usaha.");
        }
        business = Some(seller);
        let reserved = quantities.entry(index).or_default();
        *reserved += qty;
        if *reserved > 99 || *reserved > integer(&p["stock"]).unwrap_or(0) {
            return Err("Jumlah melebihi stok tersedia.");
        }
        let price = unit_price(c).ok_or("Harga belum dapat diverifikasi.")?;
        total = total
            .checked_add(price.checked_mul(qty).ok_or("Total terlalu besar.")?)
            .ok_or("Total terlalu besar.")?;
        lines.push(json!({"productId":c["productId"],"name":c["name"],"price":price,"priceLabel":rupiah(price),"qty":qty}));
    }
    let orders = rows(t, "wirausahaOrders");
    if orders
        .iter()
        .filter(|o| {
            o["_id"]
                .as_str()
                .is_some_and(|s| s.starts_with("sim-order-"))
                && integer(&o["ts"]).is_some_and(|ts| now.saturating_sub(ts) < 60_000)
        })
        .count()
        >= 24
    {
        return Err("Batas simulasi menit ini tercapai.");
    }
    let seller = business.ok_or("Unit usaha kosong.")?.to_owned();
    let mut sequence = orders.len();
    let (order, customer) = loop {
        let oid = format!("sim-order-{now}-{sequence}");
        let cid = format!("sim-customer-{now}-{sequence}");
        if !orders.iter().any(|r| r["_id"] == oid)
            && !rows(t, "wirausahaCustomers")
                .iter()
                .any(|r| r["_id"] == cid)
        {
            break (oid, cid);
        }
        sequence += 1;
    };
    // Validate every cart line before changing any inventory or buyer/order row.
    let stock = t.get_mut("wirausahaProducts").ok_or("Inventori kosong.")?;
    for (index, qty) in quantities {
        stock[index]["stock"] = json!(integer(&stock[index]["stock"]).unwrap() - qty);
    }
    t.entry("wirausahaCustomers".into()).or_default().push(json!({"_id":customer,"name":"Pembeli simulasi","phone":"—","city":"—","totalSpentLabel":rupiah(total),"orderCount":1}));
    t.entry("wirausahaOrders".into()).or_default().push(json!({"_id":order,"businessId":seller,"customerId":customer,"items":lines,"status":"new","totalLabel":rupiah(total),"ts":now}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Tables {
        serde_json::from_str(include_str!("../../../fixtures/variants/wirausaha.json")).unwrap()
    }
    #[test]
    fn reprices_and_consumes_stock_once_per_line() {
        let mut t = fixture();
        change(&mut t,&json!({"op":"reserve-stock","price":1,"lines":[{"slug":"kopi-lereng","qty":2,"price":1},{"slug":"bakul-bambu","qty":1}]}),"guest",2400).unwrap();
        let order = t["wirausahaOrders"].last().unwrap();
        assert_eq!(order["totalLabel"], "Rp 168.000");
        assert_eq!(order["items"][0]["price"], 48000);
        assert_eq!(t["wirausahaProducts"][0]["stock"], 16);
        assert_eq!(t["wirausahaProducts"][1]["stock"], 3);
        assert!(validate(&t).is_ok());
    }
    #[test]
    fn second_line_failure_and_duplicate_oversell_are_atomic() {
        let mut t = fixture();
        let before = t.clone();
        for lines in [
            json!([{"slug":"kopi-lereng","qty":2},{"slug":"unknown","qty":1}]),
            json!([{"slug":"bakul-bambu","qty":3},{"slug":"bakul-bambu","qty":2}]),
            json!([{"slug":"kopi-lereng","qty":1.5}]),
        ] {
            assert!(
                change(
                    &mut t,
                    &json!({"op":"reserve-stock","lines":lines}),
                    "guest",
                    2000
                )
                .is_err()
            );
            assert_eq!(t, before);
        }
    }
    #[test]
    fn stock_roles_and_projection() {
        let mut t = fixture();
        let edit = json!({"op":"set-stock","slug":"kopi-lereng","stock":0});
        assert!(change(&mut t, &edit, "guest", 2000).is_err());
        change(&mut t, &edit, "editor", 2000).unwrap();
        let public = public(&t, 2000);
        assert_eq!(public["items"][0]["available"], false);
        let encoded = public.to_string();
        for hidden in [
            "pembeli@example.test",
            "prod-kopi",
            "Catatan kas internal",
            "totalSpentLabel",
        ] {
            assert!(!encoded.contains(hidden));
        }
    }
    #[test]
    fn services_group_actual_units_and_private_contact_accepts_either_channel() {
        let mut t = fixture();
        let before = t.clone();
        let mut inquiry =
            json!({"op":"send-market-inquiry","name":"Mitra uji","message":"Pesan contoh."});
        assert!(change(&mut t, &inquiry, "guest", 2300).is_err());
        assert_eq!(t, before);
        inquiry["whatsapp"] = json!("+62 000 000 000");
        change(&mut t, &inquiry, "guest", 2300).unwrap();
        assert!(t["wirausahaLeads"].last().unwrap().get("email").is_none());
        let public = public(&t, 2300);
        let items = public["items"].as_array().unwrap();
        assert!(items.iter().any(|r| r["path"] == "services"));
        assert_eq!(items[0]["unit"]["name"], "Pasar Anyam");
        assert!(!public.to_string().contains("+62 000"));
        assert!(!public.to_string().contains("Pesan contoh."));
    }
    #[test]
    fn legacy_prices_and_links_do_not_guess() {
        assert_eq!(
            unit_price(&json!({"priceLabel":"Rp 7.000 / kg"})),
            Some(7000)
        );
        assert_eq!(unit_price(&json!({"priceLabel":"Rp 22k"})), Some(22000));
        for label in ["Rp 10–20", "Rp 4.50", "Rp 8 + 2", "gratis"] {
            assert_eq!(unit_price(&json!({"priceLabel":label})), None);
        }
        let mut t = fixture();
        t.get_mut("wirausahaCatalog").unwrap()[0]["productId"] = json!("p-1");
        t.get_mut("wirausahaProducts").unwrap()[0]["sku"] = json!("KSG-01");
        assert_eq!(product_index(&t, &t["wirausahaCatalog"][0]), Some(0));
        t.get_mut("wirausahaProducts").unwrap()[1]["sku"] = json!("KSG-01");
        assert_eq!(product_index(&t, &t["wirausahaCatalog"][0]), None);
    }
}
