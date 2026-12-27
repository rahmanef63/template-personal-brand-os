// Personal Brand: pages.data.blocks and landingSections.data.layers are
// deliberately different contracts. Never serialize an entire blob to guests.
use crate::{
    ApiError, Archive, field,
    fleet::{Check, Tables},
    forbidden, invalid, media, valid_slug,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashSet},
    sync::LazyLock,
};
static PRESETS: LazyLock<Vec<String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../src/lib/gallery-presets.json")).unwrap()
});
const BAD: &str = "Periksa jenis, posisi, warna dan opasitas lapisan.";
const BAD_GALLERY: &str = "Periksa judul, alamat dan gambar galeri.";
const COLORS: [&str; 9] = [
    "primary",
    "secondary",
    "accent",
    "background",
    "foreground",
    "card",
    "muted",
    "border",
    "destructive",
];
pub fn preset(s: &str) -> bool {
    PRESETS.iter().any(|x| x == s)
}
fn hex(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
}
fn theme(s: &str) -> bool {
    hex(s)
        || s.strip_prefix("var(--")
            .and_then(|v| v.strip_suffix(')'))
            .is_some_and(|v| COLORS.contains(&v))
}
fn items(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |a| a.as_slice())
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn pick(v: &Value, keys: &[&str]) -> Value {
    let mut obj = json!({});
    for &k in keys {
        if let Some(item) = v.get(k) {
            obj[k] = item.clone();
        }
    }
    obj
}
pub fn renderable(s: &str) -> bool {
    s.starts_with("/media/") || s == "/hero.webp" || preset(s)
}
fn valid_page(slug: &str) -> bool {
    slug.len() <= 200
        && slug.split('/').all(valid_slug)
        && !matches!(
            slug.split('/').next().unwrap_or_default(),
            "api"
                | "os"
                | "t"
                | "about"
                | "portfolio"
                | "resources"
                | "blog"
                | "services"
                | "contact"
                | "admin"
                | "dashboard"
                | "setup"
                | "catalog"
                | "brand-kit"
                | "docs"
                | "media"
                | "studios"
                | "auth"
                | "login"
        )
}
fn public_page(row: &Value) -> bool {
    let data = &row["data"];
    data["status"] == "published"
        && data.get("systemPage").is_none_or(|v| v == false)
        && valid_page(text(&row["slug"]))
        && data.get("slug").is_none_or(|v| v == &row["slug"])
        && items(&data["blocks"])
            .iter()
            .any(|b| b["kind"] == "image-gallery")
}
fn gallery_blocks(d: &Value) -> impl Iterator<Item = (usize, &Value)> {
    items(&d["blocks"])
        .iter()
        .enumerate()
        .filter(|(_, b)| b["kind"] == "image-gallery")
}
fn heroes(t: &Tables) -> Vec<&Value> {
    let mut h = t["landingSections"]
        .iter()
        .filter(|s| s["data"]["kind"] == "hero")
        .collect::<Vec<_>>();
    h.sort_by(|a, b| {
        a["data"]["order"]
            .as_f64()
            .unwrap_or_default()
            .total_cmp(&b["data"]["order"].as_f64().unwrap_or_default())
    });
    h
}
// Accept only decorative markup and class selectors in the sandbox. Imported
// unsupported HTML remains in the owner's archive but is never a public layer.
fn decorative(l: &Value) -> bool {
    let mut raw = text(&l["html"]);
    let css = text(&l["css"]);
    if raw.len() > 4096
        || css.len() > 4096
        || raw.trim().is_empty()
        || css.contains(['<', '>', '@', '\\', '/', '"', '\'', '(', ')', '[', ']', '&'])
    {
        return false;
    }
    let mut open = Vec::new();
    while let Some((_, rest)) = raw.split_once('<') {
        let Some((tag, after)) = rest.split_once('>') else {
            return false;
        };
        raw = after;
        if let Some(close) = tag.strip_prefix('/') {
            if open.pop() != Some(close) {
                return false;
            }
        } else {
            let (name, attrs) = tag.split_once(' ').unwrap_or((tag, ""));
            if name == "br" && attrs.is_empty() {
                continue;
            }
            if !matches!(
                name,
                "div" | "span" | "p" | "em" | "i" | "strong" | "b" | "small"
            ) || open.len() >= 12
            {
                return false;
            }
            if !attrs.is_empty()
                && !attrs
                    .strip_prefix("class=\"")
                    .and_then(|v| v.strip_suffix('"'))
                    .is_some_and(|v| {
                        v.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b" -_".contains(&c))
                    })
            {
                return false;
            }
            open.push(name);
        }
    }
    open.is_empty()
}
fn layer_ok(l: &Value) -> bool {
    l["enabled"] == true
        && match text(&l["type"]) {
            "image" => renderable(text(&l["url"])),
            "color" => theme(text(&l["color"])),
            "html" => decorative(l),
            _ => false,
        }
}
fn has_bg(d: &Value) -> bool {
    items(&d["layers"])
        .iter()
        .any(|l| l["placement"] == "background" && layer_ok(l))
}
fn public_hero(d: &Value) -> Value {
    let mut h = pick(d, &["title", "subtitle", "shade", "imageRatio"]);
    let mut visible = Vec::new();
    for l in items(&d["layers"]).iter().filter(|v| layer_ok(v)) {
        let mut copy = pick(l, &["id", "placement", "enabled", "opacity", "type"]);
        let fields: &[&str] = match text(&l["type"]) {
            "image" => &["url"],
            "color" => &["color"],
            _ => &["html", "css"],
        };
        for &k in fields {
            if let Some(v) = l.get(k) {
                copy[k] = v.clone()
            }
        }
        visible.push(copy);
    }
    h["layers"] = json!(visible);
    for k in ["imageUrl", "bgImageUrl"] {
        if (k != "bgImageUrl" || !has_bg(d)) && renderable(text(&d[k])) {
            h[k] = d[k].clone()
        }
    }
    h
}
pub fn project(t: &Tables, out: &mut Value) {
    let mut pages = Vec::new();
    for row in t["pages"].iter().filter(|p| public_page(p)) {
        let d = &row["data"];
        let mut page = pick(d, &["title", "description"]);
        page["slug"] = row["slug"].clone();
        let mut blocks = vec![];
        for b in items(&d["blocks"]) {
            if b["kind"] == "image-gallery" {
                let pics: Vec<_> = items(&b["images"])
                    .iter()
                    .filter(|i| renderable(text(&i["src"])))
                    .map(|i| pick(i, &["alt", "src"]))
                    .collect();
                blocks.push(json!({"kind":"image-gallery","heading":b["heading"],"images":pics}));
            } else if b["kind"] == "text" && b["body"].is_string() {
                blocks.push(json!({"kind":"text","heading":text(&b["heading"]),"body":b["body"]}));
            }
        }
        page["blocks"] = json!(blocks);
        pages.push(page);
    }
    if !pages.is_empty() {
        out["galleries"] = json!(pages)
    }
    let sections = heroes(t);
    // A legacy placeholder with no enabled flag keeps the template default.
    let explicitly_disabled =
        !sections.is_empty() && sections.iter().all(|row| row["data"]["enabled"] == false);
    let h: Vec<_> = sections
        .into_iter()
        .filter(|s| s["data"]["enabled"] == true)
        .map(|s| public_hero(&s["data"]))
        .collect();
    if !h.is_empty() {
        out["heroes"] = json!(h)
    } else if explicitly_disabled {
        out["omitHero"] = json!(true);
    }
}
pub fn desk(a: &Archive, owner: bool) -> Value {
    let mut hero = Vec::new();
    if owner {
        for row in heroes(&a.tables) {
            let mut x = pick(
                &row["data"],
                &[
                    "title",
                    "subtitle",
                    "enabled",
                    "layers",
                    "bgImageUrl",
                    "imageUrl",
                    "imageRatio",
                    "shade",
                ],
            );
            x["sectionId"] = row["sectionId"].clone();
            hero.push(x);
        }
    }
    let mut pages = Vec::new();
    for row in &a.tables["pages"] {
        let d = &row["data"];
        if d["systemPage"] == true
            || d["isLanding"] == true
            || (!owner && d["status"] != "draft")
            || !valid_page(text(&row["slug"]))
            || !d["blocks"].is_array()
        {
            continue;
        }
        let mut p = pick(d, &["title", "description", "status"]);
        p["slug"] = row["slug"].clone();
        p["entryId"] = row["entryId"].clone();
        p["galleries"] = json!(
            gallery_blocks(d)
                .map(|(i, b)| json!({"index":i,"heading":b["heading"],"images":b["images"]}))
                .collect::<Vec<_>>()
        );
        pages.push(p)
    }
    let assets = media::available(a, if owner { "owner" } else { "editor" });
    json!({"heroes":hero,"pages":pages,"assets":assets})
}
fn href<'a>(v: &'a Value, set: &mut BTreeSet<&'a str>) {
    if let Some(path) = v.as_str().filter(|s| s.starts_with("/media/")) {
        set.insert(path);
    }
}
fn section_refs<'a>(d: &'a Value, public: bool, set: &mut BTreeSet<&'a str>) {
    if public && (d["kind"] != "hero" || d["enabled"] != true) {
        return;
    }
    if !public || !has_bg(d) {
        href(&d["bgImageUrl"], set)
    }
    href(&d["imageUrl"], set);
    for l in items(&d["layers"]) {
        if !public || (l["type"] == "image" && layer_ok(l)) {
            href(&l["url"], set)
        }
    }
}
pub fn references<'a>(a: &'a Archive, role: &str, set: &mut BTreeSet<&'a str>) {
    for row in &a.tables["pages"] {
        let d = &row["data"];
        if role == "owner"
            || public_page(row)
            || (role == "editor" && d["status"] == "draft" && d["systemPage"] != true)
        {
            for (_, b) in gallery_blocks(d) {
                for i in items(&b["images"]) {
                    href(&i["src"], set)
                }
            }
        }
        if role == "owner" {
            for s in items(&d["sections"]) {
                section_refs(s, false, set)
            }
        }
    }
    for s in &a.tables["landingSections"] {
        section_refs(&s["data"], role != "owner", set)
    }
}
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 100
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._:-".contains(&c))
}
fn validate_layers(d: &Value) -> Check {
    if d["kind"] != "hero" {
        return Ok(());
    }
    for k in ["title", "subtitle", "imageUrl", "bgImageUrl", "imageRatio"] {
        if d.get(k).is_some_and(|v| !v.is_string()) {
            return Err(BAD);
        }
    }
    for k in ["enabled", "shade"] {
        if d.get(k).is_some_and(|v| !v.is_boolean()) {
            return Err(BAD);
        }
    }
    let Some(raw) = d.get("layers") else {
        return Ok(());
    };
    let layers = raw.as_array().filter(|v| v.len() <= 24).ok_or(BAD)?;
    let mut ids = HashSet::new();
    for l in layers {
        let id = text(&l["id"]);
        if !valid_id(id)
            || !ids.insert(id)
            || !l["enabled"].is_boolean()
            || !matches!(text(&l["placement"]), "background" | "foreground")
            || l.get("opacity")
                .is_some_and(|v| v.as_u64().is_none_or(|n| n > 100))
        {
            return Err(BAD);
        }
        match text(&l["type"]) {
            "color" if theme(text(&l["color"])) => {}
            "image" if l.get("url").is_none_or(Value::is_string) => {}
            "html"
                if ["html", "css"]
                    .iter()
                    .all(|k| l.get(*k).is_none_or(Value::is_string)) => {}
            _ => return Err(BAD),
        }
    }
    Ok(())
}
pub fn check_scope(t: &Tables, tenant: &str) -> Check {
    let scoped = |v: &Value| {
        ["tenant", "tenantId"]
            .iter()
            .all(|k| v.get(*k).is_none_or(|s| s == tenant))
    };
    for row in t["pages"].iter().chain(&t["landingSections"]) {
        let data = &row["data"];
        if !scoped(row)
            || !scoped(data)
            || !items(&data["sections"])
                .iter()
                .chain([data])
                .all(|section| scoped(section) && items(&section["layers"]).iter().all(scoped))
            || !gallery_blocks(data)
                .all(|(_, b)| scoped(b) && items(&b["images"]).iter().all(scoped))
        {
            return Err("Tenant halaman atau lapisan tidak cocok.");
        }
    }
    Ok(())
}
pub fn validate(t: &Tables) -> Check {
    for row in &t["pages"] {
        let d = &row["data"];
        for sec in items(&d["sections"]) {
            validate_layers(sec)?;
        }
        if gallery_blocks(d).next().is_none() {
            continue;
        }
        if d.get("slug").is_some_and(|v| v != &row["slug"])
            || d.get("id").is_some_and(|v| v != &row["entryId"])
            || d.get("status")
                .is_some_and(|v| v != "draft" && v != "published")
            || d.get("systemPage").is_some_and(|v| !v.is_boolean())
            || ["title", "description"]
                .iter()
                .any(|k| d.get(*k).is_some_and(|v| !v.is_string()))
        {
            return Err(BAD_GALLERY);
        }
        for (_, b) in gallery_blocks(d) {
            if b.get("heading").is_some_and(|v| !v.is_string()) {
                return Err(BAD_GALLERY);
            }
            for pic in b["images"]
                .as_array()
                .filter(|a| a.len() <= 64)
                .ok_or(BAD_GALLERY)?
            {
                if !pic["src"].is_string() || !pic["alt"].is_string() {
                    return Err(BAD_GALLERY);
                }
            }
        }
    }
    for row in &t["landingSections"] {
        validate_layers(&row["data"])?
    }
    Ok(())
}
fn replace_gallery(
    a: &mut Archive,
    d: &Value,
    tenant: &str,
    role: &str,
    stamp: u64,
) -> Result<(), ApiError> {
    let slug = field(d, "slug", 200)?;
    let status = field(d, "status", 10)?;
    if !valid_page(slug) || !matches!(status, "draft" | "published") {
        return Err(invalid(BAD_GALLERY));
    }
    let update = d.get("entryId").is_some_and(|v| !v.is_null());
    let key = if update {
        field(d, "entryId", 256)?.to_string()
    } else {
        format!("page-{}-{}", stamp, d["revision"])
    };
    let existing = a.tables["pages"].iter().position(|r| r["entryId"] == key);
    if existing.is_some() != update
        || a.tables["pages"]
            .iter()
            .enumerate()
            .any(|(i, r)| r["slug"] == slug && Some(i) != existing)
    {
        return Err(invalid(
            "Halaman tidak ditemukan atau alamat sudah dipakai.",
        ));
    }
    let mut data = existing
        .map(|i| a.tables["pages"][i]["data"].clone())
        .unwrap_or_else(|| json!({"id":key,"createdAt":stamp,"blocks":[],"status":"draft"}));
    if data["systemPage"] == true
        || data["isLanding"] == true
        || (role != "owner" && (status != "draft" || data["status"] != "draft"))
    {
        return Err(forbidden());
    }
    let blocks = data["blocks"]
        .as_array_mut()
        .ok_or_else(|| invalid(BAD_GALLERY))?;
    let index = if d.get("index").is_some_and(|v| !v.is_null()) {
        let i = d["index"]
            .as_u64()
            .and_then(|k| usize::try_from(k).ok())
            .filter(|&i| i < blocks.len() && blocks[i]["kind"] == "image-gallery")
            .ok_or_else(|| invalid(BAD_GALLERY))?;
        Some(i)
    } else {
        None
    };
    if d["op"] == "remove-gallery" {
        if role != "owner" || d["confirm"] != "REMOVE" {
            return Err(forbidden());
        }
        blocks.remove(index.ok_or_else(|| invalid(BAD_GALLERY))?);
    } else {
        let pics = d["images"]
            .as_array()
            .filter(|p| !p.is_empty() && p.len() <= 64)
            .ok_or_else(|| invalid(BAD_GALLERY))?;
        let mut images = Vec::new();
        for pic in pics {
            // Keep exact legacy pairs (including empty alt and unmapped external
            // URLs) on this block. New references always go through resolve.
            if let Some(prior) = index.and_then(|i| {
                items(&blocks[i]["images"])
                    .iter()
                    .find(|old| old["src"] == pic["src"] && old["alt"] == pic["alt"])
            }) {
                images.push(prior.clone());
                continue;
            }
            let src = media::resolve(a, tenant, role, &pic["src"]).map_err(invalid)?;
            field(pic, "alt", 300)?;
            if text(&pic["alt"]).len() > 300 {
                return Err(invalid(BAD_GALLERY));
            }
            images.push(json!({"src":src,"alt":pic["alt"]}));
        }
        let mut block = index
            .map(|i| blocks[i].clone())
            .unwrap_or_else(|| json!({"kind":"image-gallery"}));
        block["images"] = json!(images);
        block["heading"] = json!(text(&d["heading"]).trim());
        if text(&block["heading"]).len() > 180 {
            return Err(invalid(BAD_GALLERY));
        }
        if let Some(i) = index {
            blocks[i] = block
        } else {
            blocks.push(block)
        }
        data["title"] = json!(field(d, "title", 180)?);
        data["description"] = json!(text(&d["description"]).trim());
        if text(&data["description"]).len() > 500 {
            return Err(invalid(BAD_GALLERY));
        }
        data["slug"] = json!(slug);
        data["status"] = json!(status);
    }
    data["updatedAt"] = json!(stamp);
    let pages = a.tables.get_mut("pages").unwrap();
    if let Some(i) = existing {
        if d["op"] != "remove-gallery" {
            pages[i]["slug"] = json!(slug)
        }
        pages[i]["data"] = data
    } else {
        pages.push(json!({"entryId":key,"slug":slug,"data":data}))
    }
    Ok(())
}
fn replace_hero(a: &mut Archive, d: &Value, tenant: &str) -> Result<(), ApiError> {
    let id = field(d, "sectionId", 100)?;
    if !valid_id(id) || !d["enabled"].is_boolean() || !d["shade"].is_boolean() {
        return Err(invalid(BAD));
    }
    let existing = a.tables["landingSections"]
        .iter()
        .position(|r| r["sectionId"] == id);
    let mut data = existing
        .map(|i| a.tables["landingSections"][i]["data"].clone())
        .unwrap_or_else(|| json!({"kind":"hero","id":id,"order":10}));
    if data["kind"] != "hero" {
        return Err(invalid("Bagian ini bukan hero."));
    }
    let mut layers = vec![];
    for row in d["layers"]
        .as_array()
        .filter(|v| v.len() <= 24)
        .ok_or_else(|| invalid(BAD))?
    {
        let mut l = pick(row, &["id", "type", "placement", "opacity", "enabled"]);
        match text(&l["type"]) {
            "color" => l["color"] = row["color"].clone(),
            "html" => {
                l["html"] = json!(text(&row["html"]));
                l["css"] = json!(text(&row["css"]));
                if l["enabled"] == true && !decorative(&l) {
                    return Err(invalid("HTML atau CSS di luar format dekorasi lokal."));
                }
            }
            "image" => {
                if let Some(old) = items(&data["layers"]).iter().find(|p| {
                    p["id"] == row["id"] && p["type"] == "image" && p["url"] == row["url"]
                }) {
                    if let Some(url) = old.get("url") {
                        l["url"] = url.clone()
                    }
                } else {
                    l["url"] =
                        json!(media::resolve(a, tenant, "owner", &row["url"]).map_err(invalid)?)
                }
            }
            _ => return Err(invalid(BAD)),
        }
        layers.push(l);
    }
    for key in ["bgImageUrl", "imageUrl"] {
        if let Some(v) = d.get(key) {
            if v.is_null() || v == "" {
                data.as_object_mut().unwrap().remove(key);
            } else {
                data[key] = json!(media::resolve(a, tenant, "owner", v).map_err(invalid)?)
            }
        }
    }
    if let Some(ratio) = d.get("imageRatio") {
        if !matches!(
            text(ratio),
            "16:9" | "4:3" | "1:1" | "3:2" | "21:9" | "auto"
        ) {
            return Err(invalid(BAD));
        }
        data["imageRatio"] = ratio.clone()
    }
    data["layers"] = json!(layers);
    data["enabled"] = d["enabled"].clone();
    data["shade"] = d["shade"].clone();
    let rows = a.tables.get_mut("landingSections").unwrap();
    if let Some(i) = existing {
        rows[i]["data"] = data
    } else {
        rows.push(json!({"sectionId":id,"data":data}))
    }
    Ok(())
}
pub fn save(
    a: &mut Archive,
    tenant: &str,
    role: &str,
    d: &Value,
    stamp: u64,
) -> Result<(), ApiError> {
    match text(&d["op"]) {
        "hero" if role == "owner" => replace_hero(a, d, tenant)?,
        "gallery" | "remove-gallery" => replace_gallery(a, d, tenant, role, stamp)?,
        _ => return Err(forbidden()),
    }
    a.composition_tenant = Some(tenant.into());
    media::prune(a);
    Ok(())
}
