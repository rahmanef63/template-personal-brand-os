import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';

export async function capture(page, origin, snapshot, folder, prefix) {
  const firstCover = snapshot.tables.posts.find(
    ({ status, cover }) => status === 'published' && cover,
  );
  assert(firstCover, 'The fixture needs a published post with a cover.');
  const routes = [
    ['home', '/os/personal-brand-os?variant=a'],
    ['koleksi', '/koleksi'],
    ['about', '/about'],
    ['post', '/blog/' + encodeURIComponent(firstCover.slug)],
  ];
  const sizes = [
    { width: 1280, height: 900 },
    { width: 390, height: 844 },
  ];
  const captures = [];
  await mkdir(folder, { recursive: true });
  await page.emulateMedia({ colorScheme: 'light', reducedMotion: 'reduce' });
  for (const [name, route] of routes) {
    for (const { width, height } of sizes) {
      await page.setViewportSize({ width, height });
      const response = await page.goto(new URL(route, origin).href, { waitUntil: 'networkidle' });
      const status = response?.status();
      assert.equal(status, 200, route + ' must be public.');
      const state = await page.evaluate(async () => {
        const elements = Array.from(document.images);
        for (const image of elements) image.loading = 'eager';
        await document.fonts.ready;
        await Promise.allSettled(elements.map((image) => image.decode()));
        window.scrollTo(0, 0);
        await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        const images = elements.filter((element) => {
          return (
            element.naturalWidth > 0 &&
            /^\/media\//.test(new URL(element.currentSrc || element.src, location.href).pathname)
          );
        }).length;
        return { images, width: document.documentElement.scrollWidth, scrollTop: window.scrollY };
      });
      assert.equal(state.scrollTop, 0, route + ' screenshot must start at the top.');
      assert(state.width <= width + 1, `${route} overflows: ${state.width}px at ${width}px.`);
      const key = name + width;
      const file = prefix + '-' + key + '.jpg';
      const bytes = await page.screenshot({
        path: join(folder, file),
        type: 'jpeg',
        quality: 88,
        fullPage: false,
        animations: 'disabled',
      });
      captures.push({
        key,
        width,
        height,
        route,
        status,
        sha256: createHash('sha256').update(bytes).digest('hex'),
        file,
        images: state.images,
      });
    }
  }
  return captures;
}
