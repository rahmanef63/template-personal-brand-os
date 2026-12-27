# Agency Studio and Kreator Studio local slices

The shared SvelteKit portal mounts these profiles at `/os/agency-studio-os` and `/os/kreator-studio-os`. Bun runs the build and local preview. The Rust service validates and stores edits. All records used for verification are synthetic.

| Profile | Pinned public commit | Pinned Git tree | Legacy content tables | Expanded domain tables |
| --- | --- | --- | ---: | ---: |
| Agency Studio OS | `6c55123f8bb4cf4f17f8a8c902d8f56221fa1966` | `509810ad3b183a0b01a889bc1d65559b3d9c5376` | 13 | 16 |
| Kreator Studio OS | `3c314e62a5883ef8c17fea033cf2e30b2b487223` | `26d4b4fb954257db775ecd48f447c48dd75caa11` | 19 | 27 |

Both source repositories identify Rahman as the MIT copyright holder. The two local hero images come from the respective pinned `public/hero.webp` files. The implementation used the VEA Code Frontend guidance at `2091193`.

## Agency Studio

- Public routes include `/portfolio`, `/portfolio/[slug]`, `/journal`, `/journal/[slug]`, `/services`, `/process`, `/team`, `/about`, and `/contact`. Both views render the same CMS content. Existing projects in discovery, design, or build can have an intentional publication date. Archived projects and future publications stay out of the public route index. Journal entries from the earlier schema can lack `status` and retain their publication dates.
- Editors and owners can create and edit project or article drafts. Owners can publish or withdraw them and reorder the complete process sequence. Publications retain their dates on retry. Reordering validates a full permutation and preserves each step’s original phase number.
- The local brief form validates the sender, stamps its own status and time, coalesces duplicate submissions, and caps distinct submissions per normalized address during a rolling hour. The public response omits submitted inquiries, client contacts, account and subscriber data, and draft material.

## Kreator Studio

- `/posts` reads issued newsletters. The home feed reads published planner content and items whose approved schedule has arrived. `/journal`, `/journal/[slug]`, `/showcase`, `/pricing`, `/testimonials`, and `/about` read separate source tables. `/checkout` calculates a local IDR estimate from fixed-price packages.
- Editors and owners can create and edit planner and journal drafts. Owners can publish, withdraw, or schedule channel content, and publish or withdraw journal entries. Legacy planner records missing a database ID remain editable. The public projection excludes buyer details, order tokens, payouts, newsletter delivery metrics, and private creative materials.
- The local estimator performs no order or payment submission. The original guest order-status flow, payment-provider integration, newsletter delivery, AI services, and additional administrative screens still need dedicated migration and integration checks. Additional administrative screens remain open. Agency discussions are covered in the follow-up below.

## Verification

Seven Rust unit tests cover publication, dates, roles, missing IDs, duplicate/permutation handling, privacy, retries, and synthetic inquiries. A shared HTTP test covers Agency draft publication, stale revisions, and tenant isolation. Chromium exercised both root views at 320, 390, 768, and 1440 pixels, checked CMS deep links and unavailable drafts, submitted a touch inquiry, injected a failed save and retried, and exercised owner and editor workflows. Axe checked seven guest and owner states against WCAG 2 A/AA and 2.1 A/AA. The checks used loopback network access and local browser emulation.

## Agency discussion follow-up

The portfolio and journal detail pages now read approved rows from `comment_threads`. The host uses the original kind and slug with a null tenant and no block sub-anchor. The historical `agencyComments` table remains in the archive. Owners review the same collection, with status filters, search, in-thread replies, approval, holds, spam, resolution, reopening, and confirmed soft deletion. A new post or edit waits for approval, including owner replies. Descendants of removed, spammed, or held comments are hidden. Newly nested replies stop at eight levels. Rows without a status require review. This deliberately narrows the legacy public read policy. No emails are sent.

The demo has one owner actor and one editor actor, both server-derived. Guest posting is blocked. Authenticated editors see their own queue. Editors cannot moderate or make another actor's changes. The host is single-tenant, so non-null tenant archives are rejected. A different source tenant requires an explicitly reviewed migration. Stored sub-anchors remain private. No live users, billing or provider data are involved.

Run `bun run test:discussion` after building. The three browser contexts exercise a simulated 503 followed by retry, owner moderation, keyboard and touch actions, suppressed descendants, fresh guest reads, 16-table recovery and rollback. The CSS text-size probe uses a root size of 200% at 320 CSS pixels. Physical browser zoom and assistive technology still require manual testing. Seven additional API tests bring the Rust count to 52. The earlier 45-test compiler receipt and the new run are recorded separately in the accompanying verification files.
