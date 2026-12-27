# Reproducible multi-stage build for the Free Templates 8-CMS SvelteKit + Bun + Rust candidate.
# Override base image digests with reviewed production pins before any staging or production release.
ARG RUST_IMAGE=rust:1-slim-bookworm
ARG NODE_IMAGE=node:26-bookworm-slim@sha256:7aca44a7e957ff8170d0ea1fcfdc4c5828cd31927abd829007d4e5b668ad207e

FROM ${RUST_IMAGE} AS rust-build
WORKDIR /app
RUN apt-get update \
    && apt-get install -y --no-install-recommends libwebp7 ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY backend/Cargo.toml backend/Cargo.lock backend/domain.json ./backend/
COPY backend/src ./backend/src
COPY fixtures ./fixtures
COPY src/lib/scopes.json src/lib/gallery-presets.json ./src/lib/
RUN cargo build --release --locked --manifest-path backend/Cargo.toml

FROM ${NODE_IMAGE} AS web-build
WORKDIR /app
COPY package.json bun.lock ./
RUN npm install --global "$(node -p 'require("./package.json").packageManager')"
RUN bun install --frozen-lockfile --ignore-scripts
COPY . .
RUN bun run build:assets && bun run build
RUN rm -rf node_modules && bun install --production --frozen-lockfile --ignore-scripts && mkdir -p node_modules

FROM ${NODE_IMAGE} AS runtime
WORKDIR /app
# libwebp7 provides the Debian/Ubuntu libwebp.so.7 runtime ABI required by backend/src/media.rs.
RUN apt-get update \
    && apt-get install -y --no-install-recommends libwebp7 ca-certificates \
    && rm -rf /var/lib/apt/lists/*
ENV NODE_ENV=production \
    HOST=0.0.0.0 \
    PORT=3000 \
    PILOT_PORT=4091 \
    PILOT_TENANT=studio \
    PILOT_ALLOW_STAGING_ORIGIN=0
COPY --from=rust-build --chown=node:node /app/backend/target/release/brand-pilot ./bin/brand-pilot
COPY --from=web-build --chown=node:node /app/build ./build
COPY --from=web-build --chown=node:node /app/node_modules ./node_modules
COPY --from=web-build --chown=node:node /app/package.json ./package.json
COPY --from=web-build --chown=node:node /app/TEMPLATE.json /app/NOTICE.md ./
COPY --from=web-build --chown=node:node /app/scripts/start-container.mjs /app/scripts/healthcheck.mjs ./scripts/
USER node
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
  CMD node scripts/healthcheck.mjs
CMD ["node", "scripts/start-container.mjs"]
