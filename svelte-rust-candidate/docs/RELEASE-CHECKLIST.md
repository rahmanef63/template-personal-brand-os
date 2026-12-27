# Release Readiness Checklist, Official CI Commands & Staging Proposal

- **Scope:** Local / Staging-Prep ONLY (`release-prep/8-cms-20261227`). No production deploy, live DNS, real Convex Cloud, real auth/payment, or public push executed.

## 1. Official CI Exact Commands (`.github/workflows/ci.yml`)

```bash
# System runtime dependency (required on Debian/Ubuntu for backend/src/media.rs libwebp.so.7)
sudo apt-get update && sudo apt-get install -y --no-install-recommends libwebp7

# Rust formatting, lints, and locked tests
cargo fmt --check --manifest-path backend/Cargo.toml
cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path backend/Cargo.toml

# Frozen JS dependencies, Bun contracts, production build, and release-readiness smoke
bun install --frozen-lockfile
bun run test:contracts
bun run build:all
bun test tests/release-readiness.test.js

# Browser / a11y / 320-390-768-1440px / reduced-motion / 90-route / 8-tenant gates
bunx playwright install --with-deps chromium
EVIDENCE=qa-artifacts/tenant node tests/tenant.mjs
EVIDENCE=qa-artifacts/agency node tests/agency-discussion.mjs
EVIDENCE=qa-artifacts/fleet node tests/fleet.mjs
```

## 2. Container Build & Runtime Verification (Staging Proposal)

```bash
# Reproducible multi-stage container (includes libwebp7, non-root USER node, HEALTHCHECK)
docker build -t free-templates-cms:staging-prep .

# Example single-template isolated staging run (synthetic tokens only; never expose PILOT_PORT)
docker run --rm -p 127.0.0.1:3000:3000 \
  -e ORIGIN=http://127.0.0.1:3000 \
  -e PILOT_ALLOW_STAGING_ORIGIN=0 \
  -e PILOT_TEMPLATE=personal-brand-os \
  -e PILOT_TENANT=personal-brand-staging \
  -e PILOT_OWNER="$(openssl rand -hex 32)" \
  -e PILOT_EDITOR="$(openssl rand -hex 32)" \
  free-templates-cms:staging-prep
```

### HTTPS Staging Promotion Rules
- Set `ORIGIN=https://<approved-staging-host>` and `PILOT_ALLOW_STAGING_ORIGIN=1`.
- Session cookie automatically flips to `Secure; HttpOnly; SameSite=Strict`.
- Rust `brand-pilot` remains bound strictly to container-internal `127.0.0.1:$PILOT_PORT`.
- Keep legacy production demos and `free-template.rahmanef.com` completely untouched during staging soak.

## 3. Go / No-Go Release Checklist

| Gate | Status | Notes |
|---|---|---|
| Local Rust Baseline + 8-CMS Hardening (`88` prior + `single_template_startup`) | **PASS** | Local verified; zero regressions |
| Local Bun Contracts (`46/46`, `512` assertions) | **PASS** | Local verified |
| Local Browser Gates (`8/8` tenant, Agency discussion, `90` routes, `64` viewports 320–1440px, reduced-motion, Escape focus return, `0` axe violations) | **PASS** | Local verified |
| Per-Template Deployable Configs, `.env.example`, Docs & Reversible Migration Plans (`8/8`) | **PASS** | Verified by `tests/release-readiness.test.js` |
| Single-Template Runtime Isolation & Fail-Closed Startup Smoke (`8/8` templates) | **PASS** | Verified against live compiled `brand-pilot` + `build/index.js` |
| `Dockerfile` (`libwebp7`, non-root, `HEALTHCHECK`) & `.github/workflows/ci.yml` | **PASS (Static)** | Local `docker build` is `UNTESTED` if daemon unavailable; verified structurally + native runtime |
| Owner Repo-Mapping Decision (`docs/LINEAGE-AND-MAPPING.md`) | **HOLD (Owner Decision)** | Choose single fleet repo vs 8 `feat/svelte-rust-candidate-20261227` branches + Notion target |
| Official GitHub Actions CI Run on Approved Branch | **UNTESTED** | Requires owner approval to push isolated branch |
| Isolated Convex Cloud Staging Migration & Rollback Drill | **UNTESTED** | Requires owner-authorized isolated Convex staging deployment (never production) |
| Live Payment Sandbox (DOKU/Midtrans), Real Auth, Physical Device & Screen-Reader QA | **UNTESTED** | Explicitly out of local scope; required before production cutover |
