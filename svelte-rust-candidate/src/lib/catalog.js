import defaults from './portal-baseline.json' with { type: 'json' };
import specs from './scopes.json' with { type: 'json' };

const alias = {
  'personal-brand-os': [
    'Desain',
    'Portofolio, tulisan dan layanan',
    '#ff855d',
    'M53 63l80-46 18 32-80 46z M63 109l106-61 18 32-106 61z M86 153l107-61 18 32-107 61z',
  ],
  'agency-studio-os': [
    'Studio',
    'Proyek, proses kerja dan tim',
    '#cad4ff',
    'M25 32h173v38H25z M65 82h174v38H65z M25 132h173v38H25z',
  ],
  'konsultan-os': [
    'Jasa',
    'Keahlian, studi kasus dan layanan',
    '#bceca9',
    'M30 162V76l64-43v129z M114 162V76l64-43v129z M198 162V76l64-43v129z',
  ],
  'kreator-studio-os': [
    'Konten',
    'Karya, jurnal dan paket kreatif',
    '#ff9ec3',
    'M126 16l27 45 49-16-12 50 45 31-53 5-6 48-45-24-43 24-9-48-50-5 43-31-10-50 48 16z',
  ],
  'riset-kit': [
    'Riset',
    'Publikasi, pustaka dan sitasi',
    '#fbdf7c',
    'M43 36h43v128H43z M100 36h30v128h-30z M144 45l37-10 31 120-37 9z',
  ],
  'saas-marketing-os': [
    'Produk',
    'Fitur, paket harga dan pembaruan',
    '#7ce0db',
    'M24 67h53v97H24z M92 26h53v138H92z M160 97h53v67h-53z',
  ],
  'wirausaha-os': [
    'Toko',
    'Produk, harga dan pesanan',
    '#e5bcff',
    'M53 64h157l-12 100H65z M83 65q46-105 96 0h-19q-28-63-57 0z',
  ],
  'convex-starter': [
    'Dasar',
    'Proyek kosong dengan contoh catatan',
    '#e8e7e0',
    'M29 24h127v124H29z M173 73h56v92h-56z',
  ],
  'notion-page-clone-os': [
    'Dokumen',
    'Blok, basis data dan ruang kerja',
    '#b8d3ef',
    'M44 16h99l44 44v112H44z M66 75v14h98V75z M66 103v14h70v-14z',
  ],
};
const notion = {
  slug: 'notion-page-clone-os',
  title: 'Notion Page Clone OS',
  repo: 'https://github.com/rahmanef63/template-notion-page-clone-os',
  features: ['Blok dokumen', 'Database', 'Workspace'],
};

// Only the packaged public baseline receives an overlay. A successfully read
// admin catalog (including []) is authoritative. A read failure stays visible.
export function catalog(rows = defaults, preview = true) {
  if (!Array.isArray(rows)) throw Error('Katalog belum dapat dibaca.');
  const list = rows === defaults && preview ? [...rows, notion] : rows;
  if (new Set(list.map((r) => r.slug)).size !== list.length) throw Error('Slug ganda.');
  return list.map((item, index) => {
    const [type, summary, color, path] = alias[item.slug] || [
      'Umum',
      item.blurb,
      '#eee',
      alias['convex-starter'][3],
    ];
    const spec = Object.hasOwn(specs, item.slug) ? specs[item.slug] : null;
    const source =
      spec && item.repo === 'https://github.com/rahmanef63/' + spec.repo ? spec.commit : null;
    const pilot = !!(rows === defaults && preview && source);
    return {
      ...item,
      index: index + 1,
      type,
      summary,
      color,
      path,
      source,
      pilot,
      local: pilot ? '/os/' + item.slug : null,
      proposal: item === notion,
    };
  });
}
export function findMatches(items, query) {
  const q = query.trim().toLowerCase();
  return items.filter((item) =>
    [item.title, item.type, item.summary, ...item.features].join(' ').toLowerCase().includes(q),
  );
}
export function detailPaths(rows) {
  return rows.map((row) => '/t/' + encodeURIComponent(row.slug));
}
