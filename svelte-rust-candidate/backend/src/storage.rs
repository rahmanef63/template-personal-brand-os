use crate::{
    Archive,
    fleet::{PERSONAL, SCOPES},
    media,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

const FORMAT: &str = "pb-assets-1";
const BAD: &str = "Manifest penyimpanan lokal tidak valid.";

struct Asset {
    digest: String,
    path: String,
    references: usize,
}

fn hex64(v: &Value) -> Option<&str> {
    let s = v.as_str()?;
    (s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    .then_some(s)
}

fn exact_keys(v: &Value, expected: &[&str]) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == expected.len() && expected.iter().all(|k| o.contains_key(*k)))
}

fn storage_id(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}

fn alias_ok(s: &str) -> bool {
    if s.is_empty() || s.len() > 2048 || s.trim() != s || s.bytes().any(|b| b.is_ascii_control()) {
        return false;
    }
    if s.starts_with("/media/") || s == "/hero.webp" || crate::compose::preset(s) {
        return false;
    }
    if let Some((scheme, rest)) = s.split_once("://") {
        if !matches!(scheme, "http" | "https") || rest.is_empty() || rest.contains('@') {
            return false;
        }
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        return !host.is_empty() && !host.starts_with('.') && !host.ends_with('.');
    }
    !s.starts_with("//") && !s.starts_with("data:") && !s.starts_with("javascript:")
}

fn known_storage_ref(s: &str) -> bool {
    if s.get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("storage:"))
    {
        return true;
    }
    let Some((scheme, rest)) = s.split_once("://") else {
        return false;
    };
    if !matches!(scheme, "http" | "https") {
        return false;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host_lower = host.to_ascii_lowercase();
    let convex_host = host_lower.ends_with(".convex.cloud") || host_lower.ends_with(".convex.site");
    convex_host
        && rest[host.len()..]
            .get(..13)
            .is_some_and(|p| p.eq_ignore_ascii_case("/api/storage/"))
}

fn field_ref(
    v: &mut Value,
    aliases: &HashMap<String, usize>,
    assets: &mut [Asset],
    manual: &mut usize,
) -> Result<(), &'static str> {
    let Some(s) = v.as_str().filter(|s| !s.is_empty()) else {
        return Ok(());
    };
    if let Some(&i) = aliases.get(s) {
        v.clone_from(&Value::String(assets[i].path.clone()));
        assets[i].references += 1;
        return Ok(());
    }
    if known_storage_ref(s) {
        return Err("Referensi storage tidak memiliki pemetaan.");
    }
    if !s.starts_with("/media/") && s != "/hero.webp" && !crate::compose::preset(s) {
        *manual += 1;
    }
    Ok(())
}

fn rewrite_row(
    row: &mut Value,
    keys: &[&str],
    aliases: &HashMap<String, usize>,
    assets: &mut [Asset],
    manual: &mut usize,
) -> Result<(), &'static str> {
    for key in keys {
        if let Some(v) = row.get_mut(*key) {
            field_ref(v, aliases, assets, manual)?;
        }
    }
    Ok(())
}

fn rewrite_tables(
    tables: &mut crate::fleet::Tables,
    aliases: &HashMap<String, usize>,
    assets: &mut [Asset],
) -> Result<usize, &'static str> {
    let mut manual = 0;
    for table in ["posts", "portfolio"] {
        for row in tables.get_mut(table).ok_or(BAD)? {
            rewrite_row(row, &["cover"], aliases, assets, &mut manual)?;
        }
    }
    for row in tables.get_mut("siteSettings").ok_or(BAD)? {
        rewrite_row(
            row,
            &["logoUrl", "faviconUrl", "profileImageUrl"],
            aliases,
            assets,
            &mut manual,
        )?;
    }
    for row in tables.get_mut("landingSections").ok_or(BAD)? {
        rewrite_composition_data(&mut row["data"], aliases, assets, &mut manual)?;
    }
    for row in tables.get_mut("pages").ok_or(BAD)? {
        let data = &mut row["data"];
        if let Some(sections) = data.get_mut("sections").and_then(Value::as_array_mut) {
            for section in sections {
                rewrite_composition_data(section, aliases, assets, &mut manual)?;
            }
        }
        if let Some(blocks) = data.get_mut("blocks").and_then(Value::as_array_mut) {
            for block in blocks.iter_mut().filter(|b| b["kind"] == "image-gallery") {
                if let Some(images) = block.get_mut("images").and_then(Value::as_array_mut) {
                    for image in images {
                        if let Some(src) = image.get_mut("src") {
                            field_ref(src, aliases, assets, &mut manual)?;
                        }
                    }
                }
            }
        }
    }
    Ok(manual)
}

fn rewrite_composition_data(
    data: &mut Value,
    aliases: &HashMap<String, usize>,
    assets: &mut [Asset],
    manual: &mut usize,
) -> Result<(), &'static str> {
    rewrite_row(data, &["imageUrl", "bgImageUrl"], aliases, assets, manual)?;
    if let Some(layers) = data.get_mut("layers").and_then(Value::as_array_mut) {
        for layer in layers.iter_mut().filter(|l| l["type"] == "image") {
            if let Some(url) = layer.get_mut("url") {
                field_ref(url, aliases, assets, manual)?;
            }
        }
    }
    Ok(())
}

/// Resolve a local-only storage manifest into Personal Brand's validated archive.
/// The source archive is validated by the normal v1/v2 importer before any bindings
/// are applied. No network or provider lookup occurs here.
pub fn incoming(
    current: &Archive,
    raw: &Value,
    tenant: &str,
) -> Result<(Archive, Value), &'static str> {
    if current.template_id != PERSONAL || tenant.is_empty() {
        return Err("Paket storage hanya tersedia untuk Personal Brand.");
    }
    let scope = SCOPES.get(PERSONAL).ok_or(BAD)?;
    if current.source_commit != scope.commit || media::validate(current, tenant).is_err() {
        return Err("Arsip tujuan atau tenant tidak cocok.");
    }
    if !exact_keys(
        raw,
        &[
            "storageFormat",
            "tenant",
            "sourceCommit",
            "snapshot",
            "assets",
            "files",
        ],
    ) || raw["storageFormat"] != FORMAT
        || raw["tenant"] != tenant
        || raw["sourceCommit"] != scope.commit
    {
        return Err("Format, tenant, atau commit sumber tidak cocok.");
    }

    let (mut archive, mut report) = current.incoming(&raw["snapshot"])?;
    if archive.template_id != PERSONAL || archive.source_commit != scope.commit {
        return Err("Snapshot berasal dari scope atau commit lain.");
    }
    if archive
        .composition_tenant
        .as_deref()
        .is_some_and(|v| v != tenant)
    {
        return Err("Tenant komposisi tidak cocok.");
    }
    media::validate(&archive, tenant)?;

    let file_map = raw["files"]
        .as_object()
        .filter(|m| (1..=32).contains(&m.len()))
        .ok_or(BAD)?;
    let mut files: HashMap<String, Vec<u8>> = HashMap::new();
    for (digest, value) in file_map {
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("Digest WebP tidak valid.");
        }
        let hex = value
            .as_str()
            .filter(|s| {
                !s.is_empty()
                    && s.len() % 2 == 0
                    && s.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            })
            .ok_or(BAD)?;
        let bytes = media::webp(hex)?;
        if bytes.len() > 256 * 1024 || format!("{:x}", Sha256::digest(&bytes)) != *digest {
            return Err("Digest atau ukuran WebP tidak cocok.");
        }
        files.insert(digest.clone(), bytes);
    }

    let entries = raw["assets"]
        .as_array()
        .filter(|a| (1..=32).contains(&a.len()))
        .ok_or(BAD)?;
    let mut seen_ids = HashSet::new();
    let mut aliases = HashMap::new();
    let mut assets = Vec::with_capacity(entries.len());
    let mut used_files = HashSet::new();
    for item in entries {
        if !exact_keys(item, &["storageId", "aliases", "sourceSha256", "sha256"]) {
            return Err(BAD);
        }
        let id = item["storageId"]
            .as_str()
            .filter(|s| storage_id(s))
            .ok_or(BAD)?
            .to_string();
        if !seen_ids.insert(id.clone()) {
            return Err("Storage ID ganda.");
        }
        let _source_digest = hex64(&item["sourceSha256"]).ok_or(BAD)?;
        let digest = hex64(&item["sha256"]).ok_or(BAD)?.to_string();
        let bytes = files
            .get(&digest)
            .ok_or("Berkas WebP untuk asset tidak tersedia.")?;
        used_files.insert(digest.clone());
        let index = assets.len();
        let path = media::url(tenant, bytes);
        for alias in [id.clone(), format!("storage:{id}")] {
            if !alias_ok(&alias) || aliases.insert(alias, index).is_some() {
                return Err("Alias storage ganda atau terlarang.");
            }
        }
        let explicit = item["aliases"]
            .as_array()
            .filter(|a| a.len() <= 32)
            .ok_or(BAD)?;
        for alias in explicit {
            let value = alias
                .as_str()
                .filter(|s| alias_ok(s))
                .ok_or(BAD)?
                .to_string();
            if aliases.insert(value, index).is_some() {
                return Err("Alias storage ganda atau terlarang.");
            }
        }
        assets.push(Asset {
            digest,
            path,
            references: 0,
        });
    }
    if used_files.len() != files.len() {
        return Err("Berkas tanpa asset terdaftar.");
    }

    let manual_images = rewrite_tables(&mut archive.tables, &aliases, &mut assets)?;
    if assets.iter().any(|a| a.references == 0) {
        return Err("Asset tidak direferensikan oleh gambar Personal Brand.");
    }
    for asset in &assets {
        let bytes = files.get(&asset.digest).ok_or(BAD)?;
        let value = file_map
            .get(&asset.digest)
            .and_then(Value::as_str)
            .ok_or(BAD)?;
        if asset.path != media::url(tenant, bytes)
            || format!("{:x}", Sha256::digest(bytes)) != asset.digest
        {
            return Err("Asset WebP tidak cocok dengan tenant atau checksum.");
        }
        archive.media.insert(asset.path.clone(), value.to_owned());
    }
    archive.composition_tenant = Some(tenant.to_owned());
    archive.validate(PERSONAL)?;
    media::validate(&archive, tenant)?;

    report["mapped"] = json!(assets.iter().map(|a| a.references).sum::<usize>());
    report["assets"] = json!(assets.len());
    report["manualImages"] = json!(manual_images);
    report["storageFormat"] = json!(FORMAT);
    Ok((archive, report))
}
