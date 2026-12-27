use crate::fleet::{Check, Tables};
use serde_json::Value;
mod agency;
mod konsultan;
mod kreator;
mod notion;
mod riset;
mod saas;
mod wirausaha;
pub fn fixture(id: &str) -> &'static str {
    match id {
        "personal-brand-os" => include_str!("../../../fixtures/variants/personal.json"),
        "agency-studio-os" => include_str!("../../../fixtures/variants/agency.json"),
        "riset-kit" => include_str!("../../../fixtures/variants/riset.json"),
        "wirausaha-os" => include_str!("../../../fixtures/variants/wirausaha.json"),
        "konsultan-os" => include_str!("../../../fixtures/variants/konsultan.json"),
        "saas-marketing-os" => include_str!("../../../fixtures/variants/saas.json"),
        "kreator-studio-os" => include_str!("../../../fixtures/variants/kreator.json"),
        "notion-page-clone-os" => include_str!("../../../fixtures/variants/notion.json"),
        _ => unreachable!(),
    }
}
pub fn validate(id: &str, t: &Tables) -> Check {
    match id {
        "agency-studio-os" => agency::validate(t),
        "riset-kit" => riset::validate(t),
        "wirausaha-os" => wirausaha::validate(t),
        "konsultan-os" => konsultan::validate(t),
        "saas-marketing-os" => saas::validate(t),
        "kreator-studio-os" => kreator::validate(t),
        "notion-page-clone-os" => notion::validate(t),
        _ => Ok(()),
    }
}
pub fn public(id: &str, t: &Tables, now: u64) -> Value {
    match id {
        "agency-studio-os" => agency::public(t, now),
        "riset-kit" => riset::public(t, now),
        "wirausaha-os" => wirausaha::public(t, now),
        "konsultan-os" => konsultan::public(t, now),
        "saas-marketing-os" => saas::public(t, now),
        "kreator-studio-os" => kreator::public(t, now),
        "notion-page-clone-os" => notion::public(t, now),
        _ => serde_json::json!({"items":[]}),
    }
}
pub fn change(id: &str, t: &mut Tables, data: &Value, role: &str, now: u64) -> Check {
    match id {
        "agency-studio-os" => agency::change(t, data, role, now),
        "riset-kit" => riset::change(t, data, role, now),
        "wirausaha-os" => wirausaha::change(t, data, role, now),
        "konsultan-os" => konsultan::change(t, data, role, now),
        "saas-marketing-os" => saas::change(t, data, role, now),
        "kreator-studio-os" => kreator::change(t, data, role, now),
        "notion-page-clone-os" => notion::change(t, data, role, now),
        _ => Err("Operasi tidak tersedia."),
    }
}
pub fn desk(id: &str, t: &Tables, role: &str) -> Value {
    match id {
        "agency-studio-os" => agency::desk(t, role),
        "riset-kit" => riset::desk(t),
        "wirausaha-os" => wirausaha::desk(t),
        "konsultan-os" => konsultan::desk(t),
        "saas-marketing-os" => saas::desk(t),
        "kreator-studio-os" => kreator::desk(t),
        "notion-page-clone-os" => notion::desk(t),
        _ => Value::Null,
    }
}
