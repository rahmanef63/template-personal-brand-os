import { createHash } from 'node:crypto';

const catalog = [
  { kind: 'orchard', extension: 'png', mimeType: 'image/png' },
  { kind: 'shore', extension: 'jpeg', mimeType: 'image/jpeg' },
  { kind: 'mountains', extension: 'webp', mimeType: 'image/webp' },
  { kind: 'seal', extension: 'png', mimeType: 'image/png' },
  { kind: 'night', extension: 'webp', mimeType: 'image/webp' },
];

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

export async function makeFixture(page, v1, tenant = 'ambar') {
  const drawings = await page.evaluate((specifications) => {
    return specifications.map(({ kind, mimeType }, index) => {
      const canvas = document.createElement('canvas');
      canvas.width = 560;
      canvas.height = 390;
      const ctx = canvas.getContext('2d');
      const poly = (fill, points) => {
        ctx.fillStyle = fill;
        ctx.beginPath();
        for (const [x, y] of points) ctx.lineTo(x, y);
        ctx.closePath();
        ctx.fill();
      };
      const rect = (fill, x, y, width, height) => {
        ctx.fillStyle = fill;
        ctx.fillRect(x, y, width, height);
      };
      const oval = (fill, x, y, rx, ry = rx, angle = 0) => {
        ctx.fillStyle = fill;
        ctx.beginPath();
        ctx.ellipse(x, y, rx, ry, angle, 0, Math.PI * 2);
        ctx.fill();
      };
      const stroke = (color, width, points) => {
        ctx.strokeStyle = color;
        ctx.lineWidth = width;
        ctx.lineCap = 'round';
        ctx.beginPath();
        for (const [x, y] of points) ctx.lineTo(x, y);
        ctx.stroke();
      };
      const paper = ['#efdbab', '#f5e2b0', '#e8d9b5', '#ead2aa', '#1f2958'][index];
      const ink = '#192d5e';
      const blue = '#3151a0';
      const orange = '#e76a3f';
      const olive = '#6e7847';
      const cream = '#fbe2a6';
      rect(paper, 0, 0, 560, 390);

      if (kind === 'orchard') {
        oval(orange, 405, 135, 78);
        poly('#899452', [
          [0, 291],
          [139, 230],
          [224, 283],
          [348, 229],
          [560, 282],
          [560, 390],
          [0, 390],
        ]);
        poly('#4b613e', [
          [0, 342],
          [120, 301],
          [216, 315],
          [351, 277],
          [560, 323],
          [560, 390],
          [0, 390],
        ]);
        stroke('#263f37', 7, [
          [77, 306],
          [143, 256],
          [200, 199],
          [285, 93],
        ]);
        for (const [x, y, rotation] of [
          [122, 250, -1.8],
          [171, 252, -0.3],
          [170, 204, -1.8],
          [218, 196, -0.3],
          [224, 150, -1.7],
          [261, 142, -0.45],
          [282, 99, -0.91],
        ]) {
          oval('#536840', x, y, 43, 12, rotation);
          oval('#9da169', x + 2, y - 4, 34, 3, rotation);
        }
        for (const [x, y] of [
          [198, 230],
          [234, 187],
          [260, 159],
        ]) {
          oval('#292e39', x, y, 11, 14, 0.25);
        }
        stroke(cream, 2, [
          [17, 354],
          [138, 328],
          [243, 342],
          [374, 302],
          [541, 333],
        ]);
      }

      if (kind === 'shore') {
        oval('#ef8350', 390, 116, 66);
        poly('#80a0c3', [
          [0, 161],
          [129, 146],
          [238, 182],
          [361, 162],
          [560, 145],
          [560, 390],
          [0, 390],
        ]);
        poly(blue, [
          [0, 237],
          [106, 211],
          [173, 214],
          [305, 250],
          [415, 234],
          [560, 159],
          [560, 390],
          [0, 390],
        ]);
        poly(ink, [
          [0, 300],
          [172, 252],
          [262, 272],
          [382, 287],
          [560, 209],
          [560, 390],
          [0, 390],
        ]);
        for (let y = 276; y < 385; y += 22) {
          stroke(cream, 2, [
            [19, y + 26],
            [108, y],
            [175, y - 12],
            [283, y + 12],
            [375, y + 19],
            [530, y - 33],
          ]);
        }
        poly(cream, [
          [310, 148],
          [310, 257],
          [224, 257],
        ]);
        poly('#faad61', [
          [317, 164],
          [378, 251],
          [317, 251],
        ]);
        poly(orange, [
          [216, 266],
          [394, 266],
          [358, 287],
          [246, 283],
        ]);
      }

      if (kind === 'mountains') {
        oval('#f08049', 354, 125, 82);
        poly('#b68b58', [
          [0, 255],
          [96, 191],
          [167, 217],
          [266, 126],
          [379, 243],
          [464, 170],
          [560, 235],
          [560, 390],
          [0, 390],
        ]);
        poly(olive, [
          [0, 289],
          [110, 252],
          [221, 280],
          [351, 232],
          [489, 251],
          [560, 227],
          [560, 390],
          [0, 390],
        ]);
        poly(ink, [
          [0, 342],
          [125, 291],
          [256, 316],
          [363, 282],
          [476, 309],
          [560, 273],
          [560, 390],
          [0, 390],
        ]);
        poly('#d8a45c', [
          [314, 255],
          [359, 249],
          [303, 312],
          [342, 321],
          [290, 390],
          [184, 390],
          [284, 323],
          [263, 305],
        ]);
        for (const [x, y] of [
          [69, 278],
          [104, 266],
          [429, 278],
          [478, 278],
        ]) {
          poly('#485b44', [
            [x, y - 36],
            [x - 14, y],
            [x + 13, y],
          ]);
          stroke('#374736', 3, [
            [x, y - 3],
            [x, y + 8],
          ]);
        }
        stroke(cream, 3, [
          [207, 179],
          [267, 131],
          [300, 163],
          [329, 179],
        ]);
      }

      if (kind === 'seal') {
        for (const x of [80, 480]) {
          for (let y = 65; y < 340; y += 18) oval('#98683d', x, y, 2.1);
        }
        oval(ink, 280, 195, 135);
        oval(orange, 280, 195, 118);
        oval(cream, 280, 195, 103);
        oval(blue, 280, 195, 84);
        oval(orange, 280, 157, 32);
        poly(olive, [
          [199, 210],
          [237, 181],
          [280, 205],
          [322, 184],
          [361, 209],
          [352, 236],
          [337, 258],
          [303, 276],
          [267, 278],
          [229, 264],
          [208, 240],
        ]);
        for (let y = 219; y < 265; y += 15) {
          stroke(cream, 2, [
            [227, y],
            [259, y + 4],
            [289, y - 3],
            [333, y + 1],
          ]);
        }
        for (const [x, y] of [
          [134, 195],
          [426, 195],
          [280, 43],
          [280, 347],
        ])
          oval(orange, x, y, 5);
      }

      if (kind === 'night') {
        oval('#f4b75e', 359, 117, 58);
        oval(paper, 377, 100, 51);
        for (const [x, y] of [
          [61, 87],
          [116, 57],
          [152, 141],
          [249, 70],
          [420, 157],
          [463, 76],
          [513, 129],
        ]) {
          stroke(cream, 2, [
            [x - 4, y],
            [x + 4, y],
          ]);
          stroke(cream, 2, [
            [x, y - 4],
            [x, y + 4],
          ]);
        }
        poly('#574b82', [
          [0, 278],
          [132, 155],
          [253, 263],
          [322, 230],
          [406, 260],
          [489, 170],
          [560, 239],
          [560, 390],
          [0, 390],
        ]);
        poly('#334c91', [
          [0, 335],
          [122, 261],
          [264, 289],
          [357, 234],
          [467, 277],
          [560, 261],
          [560, 390],
          [0, 390],
        ]);
        poly('#25404b', [
          [0, 357],
          [116, 308],
          [219, 328],
          [339, 283],
          [424, 342],
          [560, 303],
          [560, 390],
          [0, 390],
        ]);
        const lights = [
          [365, 313],
          [96, 318],
          [367, 316],
          [163, 325],
          [339, 306],
          [416, 347],
          [418, 350],
        ];
        for (const [x, y] of lights) oval('#f39557', x, y, 2);
      }

      // Fixed-seed paper grain and proof border, drawn without any dependencies.
      let seed = 271 + index * 17;
      const random = () => {
        seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
        return seed / 4294967296;
      };
      for (let dot = 0; dot < 1100; dot++) {
        const x = Math.floor(random() * 560);
        const y = Math.floor(random() * 390);
        rect(dot % 3 ? '#ffe9c141' : '#12203c32', x, y, 1, 1);
      }
      ctx.strokeStyle = kind === 'night' ? '#e0a477' : '#9e744b';
      ctx.lineWidth = 1;
      ctx.strokeRect(12.5, 12.5, 535, 365);

      const uri = canvas.toDataURL(mimeType, 0.82);
      if (!uri.startsWith('data:' + mimeType + ';base64,')) {
        throw new Error('Canvas cannot produce ' + mimeType);
      }
      return uri.split(',')[1];
    });
  }, catalog);

  const files = catalog.map(({ extension, mimeType }, index) => ({
    name: `sample-${index + 1}.${extension}`,
    mimeType,
    buffer: Buffer.from(drawings[index], 'base64'),
  }));
  const manifest = {
    storageFormat: 'pb-sources-1',
    tenant,
    assets: files.map(({ name, buffer }, index) => {
      const storageId = 'sample-' + (index + 1);
      return {
        storageId,
        file: name,
        aliases: ['https://synthetic.convex.cloud/api/storage/' + storageId],
        sourceSha256: sha256(buffer),
      };
    }),
  };

  const asset = (n) => manifest.assets[n - 1];
  const url = (n) => asset(n).aliases[0];
  const raw = (n) => asset(n).storageId;
  const token = (n) => 'storage:' + raw(n);
  const snapshot = structuredClone(v1);
  const { posts, portfolio, siteSettings, landingSections, pages } = snapshot.tables;
  posts.filter((post) => post.status === 'published')[0].cover = url(1);
  posts.filter((post) => post.status === 'published')[1].cover = raw(2);
  posts.find((post) => post.status === 'draft').cover = token(2);
  portfolio[0].cover = token(1);
  Object.assign(siteSettings[0], {
    profileImageUrl: url(2),
    logoUrl: raw(4),
    faviconUrl: token(4),
  });

  const layer = (id, imageUrl, enabled = true, placement = 'background', opacity = 100) => ({
    id,
    url: imageUrl,
    enabled,
    placement,
    opacity,
    type: 'image',
  });
  const landing = landingSections[0];
  Object.assign(landing.data, {
    id: landing.sectionId,
    order: 10,
    kind: 'hero',
    enabled: true,
    title: 'Jejak warna dari kebun ke pesisir',
    subtitle: 'Seri cetak kecil tentang tempat, cahaya, dan keseharian.',
    imageUrl: url(1),
    imageRatio: '4:3',
    bgImageUrl: token(4),
    layers: [layer('pegunungan', url(3)), layer('malam-internal', token(5), false, 'foreground')],
    shade: true,
  });

  const stamp = 1789219200000;
  const manualUrl = 'https://example.invalid/gambar-yang-belum-tersedia.webp';
  const videoUrl = 'https://example.invalid/catatan-cetak.mp4';
  const title = 'Koleksi cetak dari kebun ke pesisir';
  const alt = [
    'Lereng hijau bertingkat di bawah matahari jingga',
    'Perahu layar berwarna krem di atas ombak biru',
    'Ranting zaitun dan matahari jingga di atas kertas krem',
  ];
  pages.push({
    _id: 'fixture-koleksi',
    _creationTime: stamp,
    entryId: 'fixture-koleksi',
    slug: 'koleksi',
    data: {
      id: 'fixture-koleksi',
      title,
      slug: 'koleksi',
      description: 'Tiga karya cetak yang terinspirasi dari lanskap sekitar.',
      status: 'published',
      createdAt: stamp,
      updatedAt: stamp,
      blocks: [
        {
          kind: 'text',
          heading: 'Tentang seri ini',
          body: 'Warna-warna dipilih dari bentuk dan suasana sehari-hari.',
        },
        {
          kind: 'image-gallery',
          heading: 'Tiga lembar dari sebuah perjalanan',
          images: [raw(3), url(2), token(1)].map((src, index) => ({ src, alt: alt[index] })),
        },
        {
          kind: 'video',
          heading: 'Catatan proses cetak',
          src: videoUrl,
          caption: 'Ruang untuk dokumentasi proses cetak.',
        },
      ],
      sections: [
        {
          id: 'bagian-arsip-koleksi',
          order: 10,
          kind: 'hero',
          enabled: true,
          title: 'Sampul seri cetak',
          imageUrl: manualUrl,
          bgImageUrl: url(4),
          layers: [layer('sampul-pegunungan', raw(3))],
        },
      ],
    },
  });

  return {
    snapshot,
    manifest,
    files,
    expected: {
      mapped: 16,
      manualImages: 1,
      privateId: raw(5),
      publicId: raw(3),
      aliasById: Object.fromEntries(manifest.assets.map((a) => [a.storageId, a.aliases[0]])),
      slug: '/koleksi',
      galleryTitle: title,
      galleryAlt: alt,
      manualUrl,
      videoUrl,
    },
  };
}
