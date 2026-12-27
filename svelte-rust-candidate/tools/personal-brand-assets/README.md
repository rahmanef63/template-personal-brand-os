# Personal Brand asset preparation

The portal serves `/personal-brand-assets.html`. The standalone Svelte tool reads selected files in the browser. Its CSP blocks remote connections, scripts without the exact bundled hash and external image sources. It has no storage client, analytics, service worker, sign-in, database access or upload endpoint. The generated file includes the Svelte runtime license.

## Inputs and output

Use only an authorized local copy. The original Personal Brand upload flow resolves each storageId to a URL before saving it. The original v1 export includes the 12 content tables and no storage bytes. Obtain the files and exact URL-to-ID associations separately. A v1 file does not identify its tenant. The tenant is declared by the person preparing it. Review the provenance before use.

1. Choose the target tenant, the v1 content backup or a compatible v2 archive, and up to 32 static PNG, JPEG or WebP files. Keep the originals.
2. Select a previously reviewed source manifest, or enter IDs and assign the exact matching files manually. Do not derive storage IDs from filenames or URL fragments. The tool checks the exact ID, the prefix `storage:` plus that ID, and any additional explicit aliases. It never dereferences an address.
3. Check the previews and unmatched references. The source manifest can be saved for reuse. It contains `storageFormat` equal to `pb-sources-1`, the `tenant` slug, and an `assets` array. Each item contains `storageId`, `file`, `aliases` as an array of exact strings, and `sourceSha256` as lowercase hexadecimal.
4. The private download is a `pb-assets-1` package. It includes the original snapshot, exact aliases, tenant, pinned source commit, source and output hashes, and WebP bytes keyed by SHA-256. The package may include private information. Keep it out of version control. Only import it using a compatible Personal Brand restore tool. Never submit this envelope to the upstream Convex replacement handler.
5. Recheck the package with the destination's owner-only restore preview before replacement. Only a compatible destination can validate its domain schema and enforce authorization. This page never replaces content or grants tenant access.

The image slots include post and portfolio covers, site identity, page gallery images, section images and hero layers. Other blocks, documents and video are left untouched. The tool retains recognized static WebP files within the limits, and converts other supported images to static WebP up to 2048 px on the long edge. Limits are 8 MiB per input, 24 megapixels, 256 KiB per output image, and 1 MiB per package. Retain independent backups. Checksums verify bytes, not ownership.

## Build

Rebuild from the repository root in a separate tool workspace with Bun 1.5.0 and Svelte 5.61.1 already available to the build script. Run `bun tools/personal-brand-assets/build.mjs`. The default destination is public. The generated HTML can be served without a JavaScript build at request time. No changes to the portal runtime or deployment settings are needed.

Reference source [Personal Brand OS](https://github.com/rahmanef63/template-personal-brand-os/tree/ab16bf14c8ccc0171d165cde78d219066f9239c8) includes convex/files.ts, convex/backup.ts, the image fields and the gallery preset list. This tool treats known preset strings as built-in selections. It does not fetch or redistribute the external textures.
