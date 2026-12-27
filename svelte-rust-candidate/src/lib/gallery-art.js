import presets from './gallery-presets.json' with { type: 'json' };

const canvas = (body) =>
  'data:image/svg+xml,' +
  encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" width="800" height="600" viewBox="0 0 800 600">' +
      body +
      '</svg>',
  );
const backdrop = (fill) => `<path fill="${fill}" d="M0 0h800v600H0z"/>`;
const solid = (value) => canvas(backdrop(value));

const labels = [
  'Batu sabak',
  'Biru terang',
  'Hijau toska',
  'Hijau daun',
  'Kuning kunyit',
  'Jingga mandarin',
  'Merah tomat',
  'Merah muda fuksia',
  'Ungu anggrek',
  'Biru langit',
  'Biru tengah malam',
  'Putih abu',
  'Gradien nila dan ungu',
  'Gradien lila dan koral',
  'Gradien biru dan sian',
  'Gradien hijau dan toska',
  'Gradien mawar dan lemon',
  'Gradien toska dan nila',
  'Gradien mint dan merah muda',
  'Gradien koral dan merah muda',
  'Ukiran daun zaitun',
  'Lereng dan matahari',
  'Gulungan ombak',
  'Pelabuhan jingga',
  'Bunga cap kertas',
  'Arus nila',
  'Bidang geometris',
  'Tenun linen krem',
];

const textures = [
  // An olive branch made from repeated ink cuts on rough cream stock.
  `<defs>
    <pattern id="cut" width="7" height="7" patternUnits="userSpaceOnUse">
      <path d="M0 6l6-6M6 7l1-1" stroke="#283621" stroke-width="1" opacity=".32"/>
    </pattern>
    <path id="leaf" d="M0 0Q-10-32 36-95Q65-36 0 0Z"/>
    <g id="leaves" fill="#6a7339">
      <use href="#leaf" transform="translate(168 417) rotate(-45) scale(1.08)"/>
      <use href="#leaf" transform="translate(221 401) rotate(94) scale(.78)"/>
      <use href="#leaf" transform="translate(273 364) rotate(-55) scale(1.18)"/>
      <use href="#leaf" transform="translate(342 315) rotate(93)"/>
      <use href="#leaf" transform="translate(392 265) rotate(-59) scale(1.05)"/>
      <use href="#leaf" transform="translate(471 207) rotate(95) scale(.82)"/>
      <use href="#leaf" transform="translate(500 181) rotate(-44) scale(.90)"/>
      <use href="#leaf" transform="translate(559 135) rotate(36)"/>
    </g>
  </defs>
  ${backdrop('#ece0b7')}
  <rect x="36" y="38" width="728" height="524" rx="3" fill="none" stroke="#8c8f55" stroke-width="2"/>
  <circle cx="594" cy="335" r="126" fill="#d9984a"/>
  <path d="M108 450C293 420 392 257 588 114" fill="none" stroke="#353f28" stroke-width="9" stroke-linecap="round"/>
  <use href="#leaves"/><use href="#leaves" fill-opacity="0" stroke="#404720" stroke-width="2"/>
  <g fill="#323e2b"><ellipse cx="305" cy="384" rx="14" ry="21" transform="rotate(-40 305 384)"/>
    <ellipse cx="415" cy="297" rx="14" ry="20" transform="rotate(28 415 297)"/>
    <ellipse cx="464" cy="265" rx="13" ry="18" transform="rotate(30 464 265)"/></g>
  ${backdrop('url(#cut)')}`,
  // A risograph landscape built from four ink silhouettes and contour lines.
  `<defs>
    <pattern id="grain" width="9" height="11" patternUnits="userSpaceOnUse">
      <path d="M2 2h1m4 6h1" stroke="#382418" stroke-width="1" opacity=".22"/>
    </pattern>
  </defs>
  ${backdrop('#f2d598')}
  <circle cx="536" cy="219" r="104" fill="#e36a31"/>
  <path d="M0 452 141 261 227 362 335 208 469 380 550 294 800 476V600H0Z" fill="#a68e50"/>
  <path d="M0 439Q90 388 196 415T434 416Q571 381 800 428V600H0Z" fill="#6a713c"/>
  <path d="M0 514Q132 430 269 480T511 478Q621 442 800 521V600H0Z" fill="#3f4b39"/>
  <g fill="none" stroke="#f4ce82" stroke-width="3" opacity=".7">
    <path d="M0 538Q132 458 269 505T511 503Q621 470 800 545"/>
    <path d="M0 568Q132 487 269 534T511 530Q621 501 800 575"/>
    <path d="M151 275l78 108 106-145 113 147m19 18 82-79 199 117"/>
  </g>
  ${backdrop('url(#grain)')}`,
  // A cobalt relief print with foam cuts and a red-orange moon.
  `<defs>
    <pattern id="foam" width="68" height="33" patternUnits="userSpaceOnUse">
      <path d="M-34 23Q0-7 34 23T102 23" fill="none" stroke="#fcdf9e" stroke-width="2" opacity=".42"/>
    </pattern>
  </defs>
  ${backdrop('#f9e8ba')}
  <circle cx="585" cy="187" r="76" fill="#ed692f"/>
  <path d="M0 360Q170 412 265 265Q350 146 466 248Q379 230 355 333Q348 383 429 394Q576 405 648 320Q725 256 800 335V600H0Z" fill="#254a9c"/>
  <path d="M0 443Q173 512 270 321Q321 232 423 248Q351 256 334 344Q326 435 456 455Q591 463 666 379Q729 315 800 371V600H0Z" fill="#192e66"/>
  <path d="M0 510Q124 552 237 489Q312 448 415 495T607 482Q734 393 800 431V600H0Z" fill="#385eb0"/>
  <path d="M0 510Q124 552 237 489Q312 448 415 495T607 482Q734 393 800 431V600H0Z" fill="url(#foam)"/>
  <path d="M30 401Q161 438 263 282M31 414Q137 449 224 371m-81 61c62-26 101-67 124-102m350 61q80-77 147-64"
    fill="none" stroke="#f9e8ba" stroke-width="4" stroke-linecap="round"/>
  <path d="M123 203q19-22 39-1q15-20 37-15m27-27q16-13 28-1q9-13 24-13"
    fill="none" stroke="#192e66" stroke-width="3" stroke-linecap="round"/>`,
  // A contemporary harborside elevation with reflected ink dashes.
  `<defs>
    <pattern id="windows" width="30" height="37" patternUnits="userSpaceOnUse">
      <path d="M7 10h9v16H7z" fill="#ffda79"/>
    </pattern>
    <pattern id="water" width="129" height="27" patternUnits="userSpaceOnUse">
      <path d="M13 9h56m17 12h29" stroke="#f6b06b" stroke-width="3" stroke-linecap="round" opacity=".6"/>
    </pattern>
  </defs>
  ${backdrop('#f3b366')}
  <circle cx="418" cy="222" r="111" fill="#ffdc82"/>
  <path d="M0 378h800v222H0Z" fill="#284685"/>
  <path d="M0 410h800v190H0Z" fill="url(#water)"/>
  <path d="M100 390V261l62-49 64 49v129m19 0V287l50-36 50 36v103m185 0V264h68v126m23 0V221l71-63 72 63v169Z"
    fill="#da6338" stroke="#743f3b" stroke-width="4"/>
  <path d="M100 390V264h126v126m19 0V289h100v101m185 0V264h68v126m23 0V221h143v169Z" fill="url(#windows)"/>
  <path d="M54 390h746m-469 3q72-68 153 0m-121 46h162M449 338h130"
    fill="none" stroke="#242f57" stroke-width="8"/>
  <path d="M385 482h101l-15 14h-70zM432 402v69l-47-8zM437 420v51l38-4z" fill="#ffe1a0"/>`,
  // A repeat of hand-cut petals over an olive block-printed ground.
  `<defs>
    <g id="bloom">
      <path d="M0-38Q32-60 21-16Q59-33 43 0Q60 33 21 16Q32 60 0 38Q-32 60-21 16Q-59 33-43 0Q-60-33-21-16Q-32-60 0-38Z"
        fill="#f4d78b" stroke="#cd944d" stroke-width="3"/>
      <path d="M0-30v16M0 30V14M-33 0h17m49 0H16m-27-19 5 8m17-8-5 8m-17 30 5-8m17 8-5-8"
        stroke="#cc713d" stroke-width="2" stroke-linecap="round"/>
      <circle r="10" fill="#be582f"/>
    </g>
    <pattern id="garden" width="200" height="165" patternUnits="userSpaceOnUse">
      <path d="M-18 68Q20 61 51 30T122 39T191 108Q198 120 219 118M12 167q20-47 80-39t104-60"
        fill="none" stroke="#9aaa58" stroke-width="4"/>
      <path d="M23 104q1-41 35-44-2 33-35 44m59 30q33-33 62-8-39 16-62 8m85-48q-35-9-40-39 32 1 40 39"
        fill="#81984e" stroke="#283d28" stroke-width="2"/>
      <use href="#bloom" transform="translate(76 34) scale(.75)"/>
      <use href="#bloom" transform="translate(153 112) rotate(20) scale(.62)"/>
      <circle cx="21" cy="132" r="3" fill="#d6a658"/><circle cx="180" cy="26" r="5" fill="#d6a658"/>
    </pattern>
  </defs>
  ${backdrop('#435436')}
  ${backdrop('url(#garden)')}
  <rect x="16" y="16" width="768" height="568" fill="none" stroke="#ebcb7f" stroke-width="3" opacity=".65"/>`,
  // Fine lines across broad rollers of overlapping indigo ink.
  `<defs>
    <linearGradient id="ink" x2="1" y2="1">
      <stop stop-color="#182b60"/><stop offset=".6" stop-color="#2f4f9c"/><stop offset="1" stop-color="#8574ac"/>
    </linearGradient>
    <pattern id="stitch" width="13" height="13" patternUnits="userSpaceOnUse">
      <path d="M0 12h13" fill="none" stroke="#e3b5a0" stroke-width="1" opacity=".23"/>
    </pattern>
  </defs>
  ${backdrop('url(#ink)')}
  <circle cx="498" cy="270" r="166" fill="#786491" opacity=".8"/>
  <path d="M0 209Q140 302 273 202T491 187Q639 258 800 155V315Q622 423 489 343T246 375Q108 472 0 380Z" fill="#ea9861"/>
  <path d="M0 263Q154 339 281 270T513 258Q633 327 800 214V310Q603 425 486 352T246 399Q109 485 0 387Z" fill="#d47067"/>
  <path d="M0 426Q150 467 310 367T564 334Q668 371 800 340V600H0Z" fill="#283d85"/>
  ${backdrop('url(#stitch)')}`,
  // Offset geometric blocks in a two-color editorial print.
  `<defs>
    <pattern id="dots" width="11" height="11" patternUnits="userSpaceOnUse">
      <circle cx="3" cy="3" r="1.1" fill="#f4ddb1" opacity=".48"/>
    </pattern>
  </defs>
  ${backdrop('#f4ddb1')}
  <path d="M0 0h800v600H545L255 0H0Z" fill="#da6438"/>
  <path d="M0 600V186l455 414z" fill="#284689"/>
  <path d="M382 0h418L574 392Z" fill="#1f3463"/>
  <circle cx="399" cy="307" r="139" fill="#687348"/>
  <path d="M260 307a139 139 0 0 1 278 0z" fill="#eabc63"/>
  <path d="M0 0h800v600H0z" fill="url(#dots)"/>
  <path d="M106 549h274m-274 13h288m-288 13h302m238-461h72m-80 13h80m-90 13h90"
    fill="none" stroke="#f4ddb1" stroke-width="2" opacity=".75"/>`,
  // Undyed flax with alternating warp and weft and shallow paper folds.
  `<defs>
    <linearGradient id="linen" x2="1" y2="1">
      <stop stop-color="#efe0bf"/><stop offset=".5" stop-color="#ddc7a1"/><stop offset="1" stop-color="#e9d8b7"/>
    </linearGradient>
    <pattern id="weave" width="23" height="19" patternUnits="userSpaceOnUse">
      <path d="M2 0v19m4-19v19m6-19v19m5-19v19m4-19v19" stroke="#a78b63" opacity=".28"/>
      <path d="M0 2h23m-23 5h23m-23 6h23m-23 4h23" stroke="#faf1d8" opacity=".59"/>
      <path d="M2 4v4m4 6v4m6-9v3m5-11v4m4 7v4" stroke="#8c7356" opacity=".27"/>
    </pattern>
  </defs>
  ${backdrop('url(#linen)')}
  <path d="M0 244Q218 224 376 274T800 252v50Q605 330 407 299T0 280Z" fill="#fff4d9" opacity=".18"/>
  <path d="M0 429Q206 393 430 420T800 392v82Q618 500 436 450T0 469Z" fill="#a48461" opacity=".08"/>
  ${backdrop('url(#weave)')}`,
];

const gradientColor = /^linear-gradient\(135deg,(#[0-9a-f]{6}) 0%,(#[0-9a-f]{6}) 100%\)$/;
const gradient = (first, last) =>
  canvas(
    '<defs><linearGradient id="gradient" gradientUnits="userSpaceOnUse" x1="50" y1="-50" x2="750" y2="650">' +
      `<stop offset="0" stop-color="${first}"/><stop offset="1" stop-color="${last}"/>` +
      '</linearGradient></defs>' +
      backdrop('url(#gradient)'),
  );

export const gallery = Object.freeze(
  presets.map((value, index) => {
    const label = labels[index];
    if (index < 12) return Object.freeze({ value, label, type: 'color', src: solid(value) });
    if (index < 20) {
      const [, first, last] = gradientColor.exec(value);
      return Object.freeze({ value, label, type: 'gradient', src: gradient(first, last) });
    }
    return Object.freeze({ value, label, type: 'texture', src: canvas(textures[index - 20]) });
  }),
);
const artwork = new Map(gallery.map(({ value, src }) => [value, src]));
const hex = /^#[0-9a-fA-F]{6}$/;
const media = /^\/media\/[a-z0-9-]{1,40}\/[0-9a-f]{64}\.webp(?![\s\S])/;

export function presetImage(value) {
  if (typeof value !== 'string') return '';
  return artwork.get(value) ?? (value.length === 7 && hex.test(value) ? solid(value) : '');
}

export function imageSource(value) {
  const preset = presetImage(value);
  if (preset) return preset;
  return typeof value === 'string' && media.test(value) ? value : '';
}
