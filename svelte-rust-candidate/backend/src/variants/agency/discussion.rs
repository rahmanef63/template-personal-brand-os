// Agency uses the source comment_threads table, always scoped to the public
// journal or portfolio slug. The old agencyComments table stays archival.
use super::{ARTICLES, PROJECTS, due, rows, slug, text};
use crate::fleet::{Check, Tables};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

const COMMENTS: &str = "comment_threads";
const MAX_DEPTH: usize = 8;
const REJECT: &str = "Diskusi atau publikasi tidak tersedia.";
type Index<'a> = HashMap<&'a str, usize>;
fn index(rows: &[Value]) -> Index<'_> {
    rows.iter()
        .enumerate()
        .filter_map(|(i, r)| Some((r["_id"].as_str()?, i)))
        .collect()
}
fn local(r: &Value) -> bool {
    r.get("tenantId") == Some(&Value::Null)
        && r.get("targetSubId").is_none()
        && matches!(r["targetKind"].as_str(), Some("journal" | "portfolio"))
}
fn same(r: &Value, kind: &str, key: &str) -> bool {
    local(r) && r["targetKind"] == kind && r["targetId"] == key
}
fn removed(r: &Value) -> bool {
    r.get("deletedAt").is_some()
}
fn resolved(r: &Value) -> bool {
    r.get("resolvedAt").is_some()
}
fn actor(role: &str) -> &'static str {
    if role == "owner" {
        "agency-local-owner"
    } else {
        "agency-local-editor"
    }
}
fn target<'a>(t: &'a Tables, kind: &str, key: &str, now: u64) -> Option<&'a Value> {
    let table = match kind {
        "portfolio" => PROJECTS,
        "journal" => ARTICLES,
        _ => return None,
    };
    rows(t, table).iter().find(|r| {
        r["slug"] == key
            && due(r, now)
            && if table == PROJECTS {
                r["status"] != "archived"
            } else {
                r["status"] != "draft"
            }
    })
}
// Reject foreign tenants before they enter a single-tenant admin archive.
// Legacy anchors remain recoverable but are not article-level discussions.
pub(super) fn validate(t: &Tables) -> Check {
    let rs = rows(t, COMMENTS);
    let ids = index(rs);
    for r in rs {
        if r.get("tenantId") != Some(&Value::Null) {
            return Err("Cadangan diskusi harus berasal dari studio lokal yang sama.");
        }
        if let Some(p) = r["parentId"].as_str() {
            let parent = ids
                .get(p)
                .and_then(|i| rs.get(*i))
                .ok_or("Induk balasan tidak tersedia.")?;
            if r.get("targetSubId") != parent.get("targetSubId") {
                return Err("Jangkar balasan berbeda.");
            }
        }
    }
    Ok(())
}
// Revision-guarded row keys work for old synthetic rows without _id. Neither
// raw database IDs nor actor identities are sent to the public page.
fn ancestry(rs: &[Value], ids: &Index<'_>, i: usize) -> Option<(Vec<usize>, bool)> {
    let r = rs.get(i)?;
    if !local(r) {
        return None;
    }
    let mut path = Vec::new();
    let mut closed = false;
    let mut pos = i;
    loop {
        let v = &rs[pos];
        if path.len() > MAX_DEPTH
            || v["status"] != "approved"
            || removed(v)
            || !local(v)
            || v["targetId"] != r["targetId"]
            || v["targetKind"] != r["targetKind"]
        {
            return None;
        }
        closed |= resolved(v);
        path.push(pos);
        let Some(p) = v["parentId"].as_str() else {
            break;
        };
        pos = *ids.get(p)?;
    }
    path.reverse();
    Some((path, closed))
}

pub(super) fn attach(t: &Tables, items: &mut [Value]) {
    let rs = rows(t, COMMENTS);
    let ids = index(rs);
    let mut grouped: HashMap<(String, String), Vec<_>> = HashMap::new();
    for (i, r) in rs.iter().enumerate() {
        let Some((path, closed)) = ancestry(rs, &ids, i) else {
            continue;
        };
        let row = json!({"key":i,"body":r["body"],"createdAt":r["createdAt"],"resolved":resolved(r),
   "parent":path.iter().rev().nth(1),"depth":path.len()-1,"reply":!closed&&path.len()<=MAX_DEPTH});
        grouped
            .entry((
                r["targetKind"].as_str().unwrap_or("").to_owned(),
                r["targetId"].as_str().unwrap_or("").to_owned(),
            ))
            .or_default()
            .push((path, row));
    }
    for item in items {
        let kind = match item["kind"].as_str() {
            Some("article") => "journal",
            Some("project") => "portfolio",
            _ => continue,
        };
        let mut comments = grouped
            .remove(&(
                kind.to_owned(),
                item["slug"].as_str().unwrap_or("").to_owned(),
            ))
            .unwrap_or_default();
        comments.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        item["comments"] = Value::Array(comments.into_iter().map(|(_, c)| c).collect());
    }
}

pub(super) fn desk(t: &Tables, role: &str, now: u64) -> Value {
    let rs = rows(t, COMMENTS);
    let ids = index(rs);
    let mut queue = Vec::new();
    for (i, c) in rs.iter().enumerate() {
        if removed(c) || !local(c) {
            continue;
        }
        let own = c["actorId"] == actor(role);
        if role != "owner" && !own {
            continue;
        }
        let Some(doc) = target(
            t,
            c["targetKind"].as_str().unwrap_or(""),
            c["targetId"].as_str().unwrap_or(""),
            now,
        ) else {
            continue;
        };
        let visible = ancestry(rs, &ids, i);
        let status = c["status"].as_str().unwrap_or("pending");
        let mut row = json!({"key":i,"kind":c["targetKind"],"slug":c["targetId"],"title":doc["title"],"body":c["body"],
     "author":c["authorName"].as_str().unwrap_or("Anggota"),"status":status,"createdAt":c["createdAt"],"own":own,
     "visible":visible.is_some(),"resolved":resolved(c),
     "canReply":visible.is_some_and(|(p,closed)|!closed&&p.len()<=MAX_DEPTH)});
        if role == "owner" {
            row["flag"] = c["aiFlag"].clone();
        }
        queue.push(row);
    }
    queue.sort_by(|a, b| {
        b["createdAt"]
            .as_f64()
            .partial_cmp(&a["createdAt"].as_f64())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b["key"].as_u64().cmp(&a["key"].as_u64()))
    });
    Value::Array(queue)
}
fn assign_id(rs: &[Value], i: usize, now: u64) -> String {
    let used: HashSet<_> = rs.iter().filter_map(|x| x["_id"].as_str()).collect();
    let mut nonce = 0;
    loop {
        let key = format!("agency-local-{now}-{i}-{nonce}");
        if !used.contains(key.as_str()) {
            return key;
        }
        nonce += 1;
    }
}
pub(super) fn change(t: &mut Tables, data: &Value, role: &str, now: u64) -> Check {
    let op = text(data, "op", 50)?;
    let fields: &[&str] = match op {
        "agency.comment.add" => &["body", "parent"],
        "agency.comment.edit" => &["key", "body"],
        "agency.comment.remove" => &["key", "confirm"],
        "agency.comment.moderate" if role == "owner" => &["key", "status"],
        "agency.comment.resolve" if role == "owner" => &["key", "resolved"],
        _ => return Err("Operasi diskusi tidak diizinkan."),
    };
    if !matches!(role, "editor" | "owner")
        || data.as_object().is_none_or(|o| {
            o.keys().any(|k| {
                !["op", "kind", "slug", "revision", "requestId", "tenant"].contains(&k.as_str())
                    && !fields.contains(&k.as_str())
            })
        })
    {
        return Err("Kolom diskusi tidak diizinkan.");
    }
    let kind = text(data, "kind", 20)?;
    let key = slug(data)?;
    let title = target(t, kind, key, now).ok_or(REJECT)?["title"].clone();
    let rs = t.get_mut(COMMENTS).ok_or(REJECT)?;
    let position = |name: &str| {
        data[name]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or(REJECT)
    };
    let body = || {
        text(data, "body", 8000).and_then(|s| {
            if s.chars().count() <= 2000 {
                Ok(s)
            } else {
                Err("Gunakan maksimal 2.000 karakter.")
            }
        })
    };
    if op == "agency.comment.add" {
        let content = body()?;
        let id = assign_id(rs, rs.len(), now);
        let mut row = json!({"_id":id,"actorId":actor(role),"tenantId":null,"targetKind":kind,"targetId":key,"postTitle":title,
    "body":content,"authorName":if role=="owner"{"Pemilik studio"}else{"Editor studio"},"status":"pending","createdAt":now,"updatedAt":now});
        if data.get("parent").is_some() {
            let i = position("parent")?;
            let r = rs.get(i).filter(|c| same(c, kind, key)).ok_or(REJECT)?;
            let (p, closed) = ancestry(rs, &index(rs), i).ok_or(REJECT)?;
            if closed || p.len() > MAX_DEPTH {
                return Err("Percakapan sudah selesai atau mencapai batas kedalaman.");
            }
            let parent = r["_id"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| assign_id(rs, i, now));
            if r.get("_id").is_none() {
                rs[i]["_id"] = json!(parent)
            }
            row["parentId"] = json!(parent);
        }
        rs.push(row);
        return Ok(());
    }
    let i = position("key")?;
    let r = rs
        .get(i)
        .filter(|x| same(x, kind, key) && !removed(x))
        .ok_or(REJECT)?;
    let own = r["actorId"] == actor(role);
    let mut updated = r.clone();
    match op {
        "agency.comment.edit" if own && r["status"] != "spam" => {
            if resolved(r) {
                return Err("Buka kembali percakapan sebelum menyunting.");
            }
            updated["body"] = json!(body()?);
            updated["status"] = json!("pending");
        }
        "agency.comment.remove" if (own || role == "owner") && data["confirm"] == "REMOVE" => {
            updated["deletedAt"] = json!(now);
        }
        "agency.comment.moderate"
            if matches!(
                data["status"].as_str(),
                Some("pending" | "approved" | "spam")
            ) =>
        {
            if data["status"] == "approved"
                && let Some(parent) = r["parentId"].as_str()
            {
                let ids = index(rs);
                let (p, closed) =
                    ancestry(rs, &ids, *ids.get(parent).ok_or(REJECT)?).ok_or(REJECT)?;
                if closed || p.len() > MAX_DEPTH {
                    return Err("Induk percakapan belum aktif.");
                }
            }
            updated["status"] = data["status"].clone();
        }
        "agency.comment.resolve" if ancestry(rs, &index(rs), i).is_some() => {
            if data["resolved"]
                .as_bool()
                .ok_or("Status penyelesaian tidak valid.")?
            {
                updated["resolvedAt"] = json!(now);
            } else {
                updated.as_object_mut().unwrap().remove("resolvedAt");
            }
        }
        _ => return Err("Tindakan tidak tersedia untuk komentar ini."),
    }
    updated["updatedAt"] = json!(now);
    rs[i] = updated;
    Ok(())
}
