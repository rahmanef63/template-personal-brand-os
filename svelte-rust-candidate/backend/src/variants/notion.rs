use crate::fleet::Tables;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

type Check = Result<(), &'static str>;

fn text<'a>(v: &'a Value, k: &str, n: usize) -> Result<&'a str, &'static str> {
    v[k].as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().count() <= n && !s.contains('\0'))
        .ok_or("Periksa teks dan panjang isian.")
}

fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>, &'static str> {
    v[key].as_array().ok_or("Struktur koleksi tidak valid.")
}

fn index<'a>(values: &'a [Value], key: &str) -> Result<HashMap<&'a str, &'a Value>, &'static str> {
    let mut map = HashMap::new();
    for row in values {
        let id = text(row, key, 250)?;
        if map.insert(id, row).is_some() {
            return Err("ID atau slug ganda.");
        }
    }
    Ok(map)
}

fn check_blocks(blocks: &[Value], depth: usize, ids: &mut HashSet<String>) -> Check {
    if depth > 32 {
        return Err("Blok terlalu dalam.");
    }
    for b in blocks {
        if !ids.insert(text(b, "id", 250)?.to_owned()) {
            return Err("ID blok ganda dalam halaman.");
        }
        if b["type"].as_str().is_none() || b["text"].as_str().is_none() {
            return Err("Blok harus memiliki tipe dan teks.");
        }
        if let Some(children) = b.get("children") {
            check_blocks(
                children.as_array().ok_or("Anak blok tidak valid.")?,
                depth + 1,
                ids,
            )?;
        }
        if let Some(columns) = b.get("columns") {
            for col in columns.as_array().ok_or("Kolom blok tidak valid.")? {
                check_blocks(
                    col.as_array().ok_or("Kolom blok tidak valid.")?,
                    depth + 1,
                    ids,
                )?;
            }
        }
    }
    Ok(())
}

fn parent_tree(entries: &HashMap<&str, &Value>, parent: &str) -> Check {
    let mut done = HashSet::new();
    for start in entries.keys().copied() {
        let mut trail = HashSet::new();
        let mut cur = start;
        while !done.contains(cur) {
            if !trail.insert(cur) {
                return Err("Siklus pada hierarki.");
            }
            let node = entries.get(cur).ok_or("Induk referensi hilang.")?;
            match node.get(parent) {
                None | Some(Value::Null) => break,
                Some(v) => cur = v.as_str().ok_or("Induk referensi tidak valid.")?,
            }
        }
        done.extend(trail);
    }
    Ok(())
}

// A page ID shared by multiple blobs is ambiguous for a page comment. Keep
// those legacy blobs readable unless a thread actually needs that reference.
type PageAnchors = HashMap<String, Option<HashSet<String>>>;

fn check_page(id: &str, page: &Value, anchors: &mut PageAnchors) -> Check {
    let mut blocks = HashSet::new();
    check_blocks(array(page, "blocks")?, 0, &mut blocks)?;
    anchors
        .entry(id.to_owned())
        .and_modify(|entry| *entry = None)
        .or_insert(Some(blocks));
    Ok(())
}

fn check_workspace(docs: &[Value], databases: &[Value], anchors: &mut PageAnchors) -> Check {
    let pages = index(docs, "id")?;
    let dbs = index(databases, "id")?;
    parent_tree(&pages, "parentId")?;
    for p in docs {
        if !p["title"].is_string() {
            return Err("Judul halaman tidak valid.");
        }
        check_page(text(p, "id", 250)?, p, anchors)?;
        if let Some(db) = p.get("rowOfDatabaseId") {
            // Legacy pages can omit rowProps. A supplied value must be a map.
            if p.get("rowProps").is_some_and(|props| !props.is_object()) {
                return Err("Properti baris tidak valid.");
            }
            let database = db
                .as_str()
                .and_then(|id| dbs.get(id))
                .ok_or("Koleksi baris hilang.")?;
            if !array(database, "rowIds")?.contains(&p["id"]) {
                return Err("Baris tidak terdaftar di koleksi.");
            }
        }
    }
    for db in databases {
        let mut links = HashSet::new();
        for id in array(db, "rowIds")? {
            let id = id.as_str().ok_or("ID baris tidak valid.")?;
            if !links.insert(id)
                || pages
                    .get(id)
                    .is_none_or(|p| p["rowOfDatabaseId"] != db["id"])
            {
                return Err("Referensi baris tidak cocok.");
            }
        }
        index(array(db, "properties")?, "id")?;
        let views = index(array(db, "views")?, "id")?;
        if !db["activeViewId"]
            .as_str()
            .is_some_and(|id| views.contains_key(id))
        {
            return Err("Tampilan aktif tidak ditemukan.");
        }
    }
    Ok(())
}

pub fn validate(t: &Tables) -> Check {
    let docs = t.get("notion_docs").map(Vec::as_slice).unwrap_or_default();
    index(docs, "slug")?;
    let mut anchors = PageAnchors::new();
    for doc in docs {
        let data = &doc["data"];
        match doc["kind"].as_str() {
            Some("workspace") => {
                check_workspace(
                    array(data, "docs")?,
                    array(data, "databases")?,
                    &mut anchors,
                )?;
                if let Some(workspaces) = data.get("workspaces") {
                    let list = index(
                        workspaces.as_array().ok_or("Daftar ruang tidak valid.")?,
                        "id",
                    )?;
                    if !data["activeWorkspaceId"]
                        .as_str()
                        .is_some_and(|id| list.contains_key(id))
                    {
                        return Err("Ruang aktif tidak ditemukan.");
                    }
                }
            }
            Some("page") => check_page(text(doc, "slug", 250)?, data, &mut anchors)?,
            Some("database") => check_workspace(
                array(data, "rows")?,
                std::slice::from_ref(&data["db"]),
                &mut anchors,
            )?,
            _ => return Err("Jenis dokumen tidak dikenal."),
        }
    }
    // Convex exports include _id, but snapshots may also carry detached root
    // comments without it. Only a reply requires a resolvable parent ID.
    let mut comments = HashMap::new();
    let threads = t
        .get("comment_threads")
        .map(Vec::as_slice)
        .unwrap_or_default();
    for c in threads {
        // A v1 restore replaces notion_docs while preserving comment_threads.
        // Validate the merged result, including anchors nested in columns.
        // Other polymorphic target kinds belong to their original consumers.
        if c["targetKind"] == "page" && c["deletedAt"].is_null() {
            let blocks = c["targetId"]
                .as_str()
                .and_then(|id| anchors.get(id))
                .and_then(Option::as_ref)
                .ok_or("Halaman komentar hilang atau tidak unik.")?;
            if c.get("targetSubId")
                .is_some_and(|sub| sub.as_str().is_none_or(|id| !blocks.contains(id)))
            {
                return Err("Blok komentar tidak ditemukan pada halaman.");
            }
        }
        if let Some(id) = c["_id"].as_str()
            && comments.insert(id, c).is_some()
        {
            return Err("ID komentar ganda.");
        }
    }
    parent_tree(&comments, "parentId")?;
    for c in threads {
        if let Some(id) = c["parentId"].as_str() {
            let p = comments.get(id).ok_or("Induk komentar hilang.")?;
            if ["tenantId", "targetKind", "targetId", "targetSubId"]
                .iter()
                .any(|k| p[k] != c[k])
            {
                return Err("Balasan berada pada utas berbeda.");
            }
        }
    }
    Ok(())
}

// The upstream public app is an isolated browser playground. These four
// original route IDs resolve against a synthetic demo catalogue only. No
// owner doc, including any saved under an identical slug, enters this DTO.
pub fn public(_t: &Tables, _now: u64) -> Value {
    json!({"items":[
        {"path":"d/doc-welcome","kind":"page","title":"Buku kerja lapangan","summary":"Kumpulan halaman untuk merencanakan satu edisi buletin lingkungan.","blocks":[{"id":"welcome-1","type":"h2","text":"Tema edisi berikutnya"},{"id":"welcome-2","type":"paragraph","text":"Amati cara orang memakai ruang teduh di sekitar tempat membaca. Simpan satu pertanyaan baru setiap kali selesai berjalan."},{"id":"welcome-3","type":"todo","text":"Pilih satu lokasi untuk edisi percobaan","checked":false}]},
        {"path":"d/doc-getting-started","kind":"page","title":"Panduan pencatatan","summary":"Format singkat untuk mengulang pengamatan tanpa kehilangan konteks.","blocks":[{"id":"start-1","type":"h2","text":"Sebelum berangkat"},{"id":"start-2","type":"paragraph","text":"Tandai titik mulai, waktu, dan cuaca. Beri setiap pengamatan satu blok agar mudah dipindahkan."}]},
        {"path":"d/doc-roadmap-meta","kind":"page","title":"Rencana penerbitan","summary":"Keputusan editorial sebelum edisi dibagikan.","blocks":[{"id":"road-1","type":"paragraph","text":"Tutup edisi setelah dua penelaah membaca transkrip dan keterangan gambar."}]},
        {"path":"db/db-roadmap","kind":"database","title":"Papan edisi","summary":"Daftar pekerjaan sederhana untuk menerbitkan buletin.","rows":[{"id":"task-layout","title":"Susun halaman pembuka","checked":false},{"id":"task-review","title":"Periksa keterangan peta","checked":true}]}
    ],"demo":true})
}

pub fn desk(_t: &Tables) -> Value {
    json!({})
}

fn blank_workspace() -> Value {
    json!({"workspaces":[{"id":"personal","name":"Ruang pribadi"}],"activeWorkspaceId":"personal","pages":[],"landingSections":[],"snippets":[],"docs":[],"databases":[]})
}

fn save_doc(data: &mut Value, d: &Value, now: u64) -> Check {
    let id = text(d, "docId", 160)?;
    let title = text(d, "title", 240)?;
    let parent = match d.get("parentId") {
        None | Some(Value::Null) => None,
        Some(_) => Some(text(d, "parentId", 160)?),
    };
    if let Some(p) = parent
        && !array(data, "docs")?
            .iter()
            .any(|r| r["id"] == p && r["trashed"] != true && r["rowOfDatabaseId"].is_null())
    {
        return Err("Halaman induk tidak ditemukan.");
    }
    let pages = data["docs"]
        .as_array_mut()
        .ok_or("Daftar halaman hilang.")?;
    if let Some(p) = pages.iter_mut().find(|v| v["id"] == id) {
        if p["locked"] == true || p["trashed"] == true || !p["rowOfDatabaseId"].is_null() {
            return Err("Halaman tidak dapat disunting.");
        }
        if p["title"] != title || d.get("parentId").is_some() && p["parentId"] != json!(parent) {
            p["title"] = json!(title);
            if d.get("parentId").is_some() {
                p["parentId"] = json!(parent);
            }
            p["updatedAt"] = json!(now);
        }
    } else {
        pages.push(json!({"id":id,"title":title,"parentId":parent,"icon":"◈","blocks":[],"favorite":false,"trashed":false,"createdAt":now,"updatedAt":now}));
    }
    Ok(())
}

fn save_block(data: &mut Value, d: &Value, now: u64) -> Check {
    let doc = text(d, "docId", 160)?;
    let id = text(d, "blockId", 160)?;
    let p = data["docs"]
        .as_array_mut()
        .and_then(|a| a.iter_mut().find(|p| p["id"] == doc))
        .ok_or("Halaman tidak ditemukan.")?;
    if p["locked"] == true || p["trashed"] == true || !p["rowOfDatabaseId"].is_null() {
        return Err("Halaman tidak dapat disunting.");
    }
    let bs = p["blocks"].as_array_mut().ok_or("Daftar blok hilang.")?;
    let previous = bs.iter().position(|b| b["id"] == id);
    if d["op"] == "move-block" {
        let idx = previous.ok_or("Blok tidak ditemukan.")?;
        let dest = d["position"]
            .as_u64()
            .and_then(|v| usize::try_from(v).ok())
            .filter(|i| *i < bs.len())
            .ok_or("Posisi di luar halaman.")?;
        if idx == dest {
            return Ok(());
        }
        let block = bs.remove(idx);
        bs.insert(dest, block);
    } else {
        let kind = d["kind"]
            .as_str()
            .filter(|s| matches!(*s, "paragraph" | "h2" | "todo"))
            .ok_or("Tipe blok tidak didukung untuk suntingan ini.")?;
        let value = text(d, "text", 12000)?;
        let mut b = previous
            .map(|i| bs[i].clone())
            .unwrap_or_else(|| json!({"id":id}));
        if previous.is_some() && b["type"] != kind {
            return Err("Tipe blok yang sudah ada harus dipertahankan.");
        }
        b["text"] = json!(value);
        b["type"] = json!(kind);
        if kind == "todo" {
            let checked = d["checked"]
                .as_bool()
                .ok_or("Status tugas harus berupa boolean.")?;
            b["checked"] = json!(checked);
        }
        if let Some(i) = previous {
            if bs[i] == b {
                return Ok(());
            }
            bs[i] = b;
        } else {
            bs.push(b);
        }
    }
    p["updatedAt"] = json!(now);
    Ok(())
}

fn save_row(data: &mut Value, d: &Value, now: u64) -> Check {
    let db_id = text(d, "dbId", 160)?;
    let id = text(d, "rowId", 160)?;
    let title = text(d, "title", 240)?;
    let db_index = array(data, "databases")?
        .iter()
        .position(|r| r["id"] == db_id)
        .ok_or("Koleksi tidak ditemukan.")?;
    let db = &data["databases"][db_index];
    if db["locked"] == true {
        return Err("Koleksi terkunci.");
    }
    let props = array(db, "properties")?;
    let prop = if d.get("propertyId").is_some() {
        let key = text(d, "propertyId", 160)?;
        let val = text(d, "value", 160)?;
        let p = props
            .iter()
            .find(|p| p["id"] == key && matches!(p["type"].as_str(), Some("status" | "select")))
            .ok_or("Properti status tidak ditemukan.")?;
        if !array(p, "options")?.iter().any(|opt| opt["id"] == val) {
            return Err("Pilihan status tidak tersedia.");
        }
        Some((key, val))
    } else {
        None
    };
    let title_key = props
        .iter()
        .find(|p| matches!(p["id"].as_str(), Some("name" | "title")) && p["type"] == "text")
        .and_then(|p| p["id"].as_str())
        .map(str::to_owned);
    let i = array(data, "docs")?.iter().position(|p| p["id"] == id);
    let mut row = if let Some(i) = i {
        let row = &data["docs"][i];
        if row["rowOfDatabaseId"] != db_id || row["trashed"] == true {
            return Err("Baris berada di luar koleksi.");
        }
        if row["locked"] == true {
            return Err("Baris terkunci.");
        }
        row.clone()
    } else {
        json!({"id":id,"parentId":null,"title":title,"icon":"·","blocks":[],"favorite":false,"trashed":false,"createdAt":now,"updatedAt":now,"rowOfDatabaseId":db_id,"rowProps":{}})
    };
    row["title"] = json!(title);
    if title_key.is_some() || prop.is_some() {
        if row.get("rowProps").is_none() {
            row["rowProps"] = json!({});
        }
        let values = row["rowProps"]
            .as_object_mut()
            .ok_or("Properti baris tidak valid.")?;
        if let Some(k) = title_key {
            values.insert(k, json!(title));
        }
        if let Some((k, v)) = prop {
            values.insert(k.to_owned(), json!(v));
        }
    }
    if let Some(i) = i {
        if data["docs"][i] == row {
            return Ok(());
        }
        row["updatedAt"] = json!(now);
        data["docs"][i] = row;
    } else {
        data["docs"]
            .as_array_mut()
            .ok_or("Halaman hilang.")?
            .push(row);
        data["databases"][db_index]["rowIds"]
            .as_array_mut()
            .ok_or("Indeks hilang.")?
            .push(json!(id));
    }
    data["databases"][db_index]["updatedAt"] = json!(now);
    Ok(())
}

fn comment(t: &mut Tables, d: &Value, now: u64) -> Check {
    let id = text(d, "id", 160)?;
    // The router checks any requested tenant and binds all archived threads to
    // the local store. Never take identity or target overrides from the client.
    if [
        "tenantId",
        "actorId",
        "targetKind",
        "targetId",
        "targetSubId",
    ]
    .iter()
    .any(|key| d.get(*key).is_some())
    {
        return Err("Identitas dan tujuan komentar tidak dapat diganti.");
    }
    let same_scope = |r: &Value| {
        r["targetKind"] == "page"
            && d.get("docId").is_none_or(|doc| doc == &r["targetId"])
            && (r["tenantId"].is_null()
                || d.get("tenant")
                    .is_none_or(|tenant| tenant == &r["tenantId"]))
            && r["deletedAt"].is_null()
    };
    if d["op"] == "resolve-comment" {
        let resolved = d["resolved"].as_bool().ok_or("Periksa status komentar.")?;
        let row = t
            .get_mut("comment_threads")
            .and_then(|v| v.iter_mut().find(|r| r["_id"] == id && same_scope(r)))
            .ok_or("Komentar tidak ditemukan.")?;
        if row.get("resolvedAt").is_some() == resolved {
            return Ok(());
        }
        if resolved {
            row["resolvedAt"] = json!(now);
        } else {
            row.as_object_mut()
                .ok_or("Komentar tidak valid.")?
                .remove("resolvedAt");
        }
        row["updatedAt"] = json!(now);
        return Ok(());
    }
    let doc = text(d, "docId", 160)?;
    let body = text(d, "body", 4000)?;
    let ws = t
        .get("notion_docs")
        .and_then(|a| {
            a.iter()
                .find(|r| r["slug"] == "workspace" && r["kind"] == "workspace")
        })
        .ok_or("Ruang kerja tidak tersedia.")?;
    if !array(&ws["data"], "docs")?
        .iter()
        .any(|p| p["id"] == doc && p["trashed"] != true)
    {
        return Err("Halaman tidak tersedia.");
    }
    let table = t.entry("comment_threads".to_string()).or_default();
    let mut row = json!({"_id":id,"tenantId":null,"actorId":"local-owner","targetKind":"page","targetId":doc,"body":body,"createdAt":now,"updatedAt":now});
    if d.get("parentId").is_some() {
        let parent = text(d, "parentId", 160)?;
        let p = table
            .iter()
            .find(|r| r["_id"] == parent && same_scope(r))
            .ok_or("Induk balasan tidak tersedia.")?;
        row["parentId"] = json!(parent);
        row["tenantId"] = p["tenantId"].clone();
        if let Some(sub) = p.get("targetSubId") {
            row["targetSubId"] = sub.clone();
        }
    }
    if let Some(existing) = table.iter().find(|c| c["_id"] == id) {
        if [
            "actorId",
            "tenantId",
            "targetId",
            "targetKind",
            "targetSubId",
            "parentId",
            "body",
        ]
        .iter()
        .all(|k| existing[k] == row[k])
        {
            return Ok(());
        }
        return Err("ID komentar telah digunakan.");
    }
    table.push(row);
    Ok(())
}

// Use the existing "trashed" marker. Keep all document data and IDs intact.
// Only leaf pages can move. A parent must be active before a child returns.
fn set_trash(data: &mut Value, d: &Value, trash: bool, now: u64) -> Check {
    let id = text(d, "docId", 160)?;
    let pages = data["docs"]
        .as_array_mut()
        .ok_or("Daftar halaman hilang.")?;
    let i = pages
        .iter()
        .position(|p| p["id"] == id)
        .ok_or("Halaman tidak ditemukan.")?;
    let page = &pages[i];
    if page["locked"] == true || !page["rowOfDatabaseId"].is_null() {
        return Err("Halaman dikunci atau merupakan baris koleksi.");
    }
    if (page["trashed"] == true) == trash {
        return Err("Status halaman sudah berubah.");
    }
    if trash
        && pages
            .iter()
            .any(|child| child["parentId"] == id && child["trashed"] != true)
    {
        return Err("Pindahkan halaman anak terlebih dahulu.");
    }
    if !trash
        && let Some(parent) = page["parentId"].as_str()
        && !pages
            .iter()
            .any(|p| p["id"] == parent && p["trashed"] != true && p["rowOfDatabaseId"].is_null())
    {
        return Err("Pulihkan halaman induk terlebih dahulu.");
    }
    pages[i]["trashed"] = json!(trash);
    pages[i]["updatedAt"] = json!(now);
    Ok(())
}

pub fn change(t: &mut Tables, d: &Value, role: &str, now: u64) -> Check {
    if role != "owner" {
        return Err("Ruang pribadi hanya dapat disunting pemilik.");
    }
    let mut next = t.clone();
    match d["op"].as_str() {
        Some("add-comment" | "resolve-comment") => comment(&mut next, d, now)?,
        Some(
            "save-doc" | "save-block" | "move-block" | "save-row" | "trash-doc" | "restore-doc",
        ) => {
            let a = next.entry("notion_docs".into()).or_default();
            let idx = if let Some(i) = a.iter().position(|r| r["slug"] == "workspace") {
                i
            } else if d["op"] == "save-doc" {
                a.push(json!({"slug":"workspace","kind":"workspace","data":blank_workspace(),"updatedAt":now}));
                a.len() - 1
            } else {
                return Err("Buat halaman pertama sebelum menyunting.");
            };
            let doc = &mut a[idx];
            if doc["kind"] != "workspace" {
                return Err("Slug ruang kerja sudah digunakan.");
            }
            let mut state = doc["data"].clone();
            match d["op"].as_str() {
                Some("save-doc") => save_doc(&mut state, d, now)?,
                Some("save-row") => save_row(&mut state, d, now)?,
                Some("trash-doc") => set_trash(&mut state, d, true, now)?,
                Some("restore-doc") => set_trash(&mut state, d, false, now)?,
                _ => save_block(&mut state, d, now)?,
            }
            if state != doc["data"] {
                doc["data"] = state;
                doc["updatedAt"] = json!(now);
            }
        }
        _ => return Err("Tindakan tidak dikenal."),
    }
    validate(&next)?;
    *t = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seed() -> Tables {
        serde_json::from_str(include_str!("../../../fixtures/variants/notion.json")).unwrap()
    }
    #[test]
    fn private_blobs_and_comments_never_reach_the_demo() {
        let mut t = seed();
        validate(&t).unwrap();
        let demo = public(&t, 0);
        assert_eq!(demo, public(&Tables::new(), 1));
        assert!(desk(&t).as_object().unwrap().is_empty());
        assert_eq!(demo["items"].as_array().unwrap().len(), 4);
        let d =
            json!({"op":"save-doc","docId":"doc-welcome","title":"Secret same-ID owner document"});
        assert!(change(&mut t, &d, "guest", 1).is_err());
        assert!(change(&mut t, &d, "editor", 1).is_err());
        change(&mut t, &d, "owner", 1).unwrap();
        assert_eq!(public(&t, 2), demo);
    }
    #[test]
    fn tree_cycles_and_missing_rows_reject_without_partial_changes() {
        let mut t = seed();
        change(
            &mut t,
            &json!({"op":"save-doc","docId":"child","parentId":"owner-brief","title":"Child"}),
            "owner",
            1,
        )
        .unwrap();
        let prev = t.clone();
        assert!(
            change(
                &mut t,
                &json!({"op":"save-doc","docId":"owner-brief","parentId":"child","title":"Parent"}),
                "owner",
                2
            )
            .is_err()
        );
        assert_eq!(t, prev);
        t.get_mut("notion_docs").unwrap()[0]["data"]["databases"][0]["rowIds"] = json!(["bad"]);
        assert!(validate(&t).is_err());
    }
    #[test]
    fn rows_and_blocks_retry_lock_and_move() {
        let mut t = seed();
        let row = json!({"op":"save-row","dbId":"owner-db","rowId":"r","title":"Check","propertyId":"status","value":"done"});
        change(&mut t, &row, "owner", 1).unwrap();
        let before = t.clone();
        change(&mut t, &row, "owner", 3).unwrap();
        assert_eq!(t, before);
        let mut invalid = row.clone();
        invalid["value"] = json!("missing");
        assert!(change(&mut t, &invalid, "owner", 5).is_err());
        assert_eq!(t, before);
        let block = json!({"op":"save-block","docId":"owner-brief","blockId":"new","kind":"todo","text":"Test","checked":false});
        change(&mut t, &block, "owner", 1).unwrap();
        let mv = json!({"op":"move-block","docId":"owner-brief","blockId":"new","position":0});
        change(&mut t, &mv, "owner", 2).unwrap();
        let stable = t.clone();
        change(&mut t, &mv, "owner", 3).unwrap();
        assert_eq!(t, stable);
        assert_eq!(
            t["notion_docs"][0]["data"]["docs"][0]["blocks"][0]["id"],
            "new"
        );
        t.get_mut("notion_docs").unwrap()[0]["data"]["databases"][0]["locked"] = json!(true);
        assert!(change(&mut t, &row, "owner", 6).is_err());
    }
    #[test]
    fn empty_workspace_and_private_thread_replies() {
        let mut t = Tables::new();
        change(
            &mut t,
            &json!({"op":"save-doc","docId":"p","title":"First"}),
            "owner",
            1,
        )
        .unwrap();
        let note = json!({"op":"add-comment","id":"c","docId":"p","body":"Note"});
        change(&mut t, &note, "owner", 1).unwrap();
        let s = t.clone();
        change(&mut t, &note, "owner", 2).unwrap();
        assert_eq!(t, s);
        change(
            &mut t,
            &json!({"op":"add-comment","id":"r","docId":"p","parentId":"c","body":"Reply"}),
            "owner",
            3,
        )
        .unwrap();
        change(
            &mut t,
            &json!({"op":"resolve-comment","id":"c","resolved":true}),
            "owner",
            4,
        )
        .unwrap();
        assert_eq!(t["comment_threads"][0]["resolvedAt"], 4);
        t.get_mut("comment_threads").unwrap()[1]["targetId"] = json!("elsewhere");
        assert!(validate(&t).is_err());
    }
}
