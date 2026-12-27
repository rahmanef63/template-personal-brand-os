import { compile } from 'svelte/compiler';
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
const base = dirname(fileURLToPath(import.meta.url));
const dest = resolve(base, '../../', process.argv[2] || 'public');
const output = await Bun.build({
  entrypoints: [join(base, 'main.js')],
  target: 'browser',
  format: 'iife',
  minify: true,
  define: { 'process.env.NODE_ENV': '"production"' },
  plugins: [
    {
      name: 'svelte',
      setup(builder) {
        builder.onLoad({ filter: /\.svelte$/ }, async ({ path }) => {
          const { js, warnings } = compile(await readFile(path, 'utf8'), {
            filename: 'App.svelte',
            generate: 'client',
            dev: false,
          });
          if (warnings.length) throw Error(warnings.map((w) => w.message).join(' '));
          return { contents: js.code, loader: 'js' };
        });
      },
    },
  ],
});
if (!output.success || output.outputs.length !== 1)
  throw new AggregateError(output.logs, 'Bun build failed');
// Escape the whitespace characters in Svelte's generated JS whitespace list
// so Git editors cannot silently trim it and invalidate the script digest.
const js = (await output.outputs[0].text()).replaceAll('\x60 \t\n', '\x60\\x20\\t\\n').replace(/<\/script/gi, '<\\/script');
const hash = createHash('sha256').update(js).digest('base64');
const css = await readFile(join(base, 'style.css'), 'utf8');
const license = await readFile(
  join(dirname(Bun.resolveSync('svelte/package.json', base)), 'LICENSE.md'),
  'utf8',
);
const html = `<!doctype html>
<html lang="id"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; base-uri 'none'; form-action 'none'; connect-src 'none'; style-src 'unsafe-inline'; script-src 'sha256-${hash}'; img-src data: blob:">
<meta name="referrer" content="no-referrer"><title>Pindahkan aset lama · Personal Brand OS</title>
<meta name="description" content="Siapkan gambar untuk pemulihan cadangan Personal Brand di browser.">
<link rel="icon" href="data:,"><style>${css}</style></head><body><div id="tool"></div><noscript>Aktifkan JavaScript untuk menyiapkan gambar secara lokal.</noscript>
<!-- Svelte runtime
${license}
-->
<script>${js}</script></body></html>`;
await mkdir(dest, { recursive: true });
await writeFile(join(dest, 'personal-brand-assets.html'), html);
console.log(
  'Bun',
  Bun.version,
  '·',
  Buffer.byteLength(html),
  'bytes ·',
  createHash('sha256').update(html).digest('hex'),
);
