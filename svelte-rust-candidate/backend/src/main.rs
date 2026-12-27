use brand_pilot::{fleet::SCOPES, snapshot::valid_slug};
use std::{env, path::PathBuf, process::ExitCode};

fn fail(msg: &str) -> ExitCode {
    eprintln!("brand-pilot startup error: {msg}");
    ExitCode::from(2)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let port: u16 = match env::var("PILOT_PORT").ok().and_then(|v| v.parse().ok()) {
        Some(p) if p > 0 => p,
        _ => return fail("PILOT_PORT must be a valid TCP port (1..=65535)."),
    };
    let owner = match env::var("PILOT_OWNER") {
        Ok(v) if v.len() >= 32 => v,
        _ => return fail("PILOT_OWNER must be set (>= 32 chars)."),
    };
    let editor = match env::var("PILOT_EDITOR") {
        Ok(v) if v.len() >= 32 => v,
        _ => return fail("PILOT_EDITOR must be set (>= 32 chars)."),
    };
    if owner == editor {
        return fail("PILOT_OWNER and PILOT_EDITOR must be distinct.");
    }
    let tenant = env::var("PILOT_TENANT").unwrap_or_else(|_| "studio".into());
    if tenant.len() > 40 || !valid_slug(&tenant) {
        return fail("PILOT_TENANT must be a valid lowercase slug (<= 40 chars).");
    }
    let state: Option<PathBuf> = env::var_os("PILOT_STATE")
        .filter(|v| !v.is_empty())
        .map(Into::into);
    let template = env::var("PILOT_TEMPLATE")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());

    let app = match template.as_deref() {
        Some(id) => {
            if !SCOPES.contains_key(id) {
                return fail(&format!("Unknown PILOT_TEMPLATE '{id}'."));
            }
            brand_pilot::template_router(id, &tenant, owner, editor, state)
        }
        None => brand_pilot::tenant_router(&tenant, owner, editor, state),
    };

    let server = match tokio::net::TcpListener::bind(("127.0.0.1", port)).await {
        Ok(s) => s,
        Err(e) => return fail(&format!("failed to bind 127.0.0.1:{port}: {e}")),
    };
    if let Err(e) = axum::serve(server, app).await {
        return fail(&format!("server exited with error: {e}"));
    }
    ExitCode::SUCCESS
}
