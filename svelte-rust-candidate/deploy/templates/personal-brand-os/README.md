# Personal Brand OS (`personal-brand-os`) — SvelteKit + Bun + Rust Release-Prep Package

- **Source Repo (legacy Next.js + Convex, kept intact):** `https://github.com/rahmanef63/template-personal-brand-os` @ `ab16bf14c8ccc0171d165cde78d219066f9239c8`
- **Branch lokal** `staging`. Push ditahan sampai bukti isolasi preview dan kredensial tersedia.
- **Canonical Starter Lineage:** `rahmanef63/template-svelte-rust-starter` @ `8ca1be2550b7b9fbfb7f972d8bcaa5c8794cd70d`
- **Schema Coverage:** `12` v1 tables + `4` uncovered tables = **`16` total v2 domain tables**
- **System Runtime Dependency:** `libwebp7` (`libwebp.so.7`) required for Rust backend `brand-pilot`
- **Status:** Local / staging-prep ONLY (not deployed, no live Convex/auth/payment active)

## Quick Local Single-Template Run
```bash
# 1. Copy placeholder env and replace PILOT_OWNER / PILOT_EDITOR with distinct 64-hex local tokens
cp deploy/templates/personal-brand-os/.env.example .env.local

# 2. Build Rust + assets + SvelteKit (requires libwebp7 on host or Docker)
bun install --frozen-lockfile
bun run build:all

# 3. Boot single-template isolated service (mounts /v1/personal-brand-os/* only)
set -a && source .env.local && set +a
node scripts/start-container.mjs
```

## Health & Fail-Closed Smoke Verification
- `GET http://127.0.0.1:4091/v1/personal-brand-os/health` → `200 OK` (`service: "personal-brand-os"`, `runtime: "rust"`)
- `GET http://127.0.0.1:4091/v1/personal-brand-os/public` → `200 OK` (zero private fields)
- `GET http://127.0.0.1:4091/v1/personal-brand-os/public` with unknown `Authorization: Bearer ...` → `401 Unauthorized`
- Any other template route `/v1/<other-slug>/health` → `404 Not Found`

## Reversible Legacy Data Migration
See [migration-plan.md](./migration-plan.md) for the exact reversible v1→v2 dry-run, ID reconciliation, replacement, and rollback runbook.
