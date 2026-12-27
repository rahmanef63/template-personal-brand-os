import { describe, expect, test } from 'bun:test';
import { gallery, imageSource, presetImage } from '../src/lib/gallery-art.js';
import presets from '../src/lib/gallery-presets.json' with { type: 'json' };

const svg = (value) => {
  const src = imageSource(value);
  expect(src).toStartWith('data:image/svg+xml,');
  return decodeURIComponent(src.slice('data:image/svg+xml,'.length));
};

describe('offline gallery art', () => {
  test('keeps source order and assigns a distinct asset and localized label to each preset', () => {
    expect(gallery.map(({ value }) => value)).toEqual(presets);
    expect(gallery.map(({ type }) => type)).toEqual([
      ...Array(12).fill('color'),
      ...Array(8).fill('gradient'),
      ...Array(8).fill('texture'),
    ]);
    expect(new Set(gallery.map(({ label }) => label)).size).toBe(28);
    expect(new Set(gallery.map(({ src }) => src)).size).toBe(28);
    expect(gallery.at(-1).label).toBe('Tenun linen krem');
    for (const { value, src } of gallery) expect(presetImage(value)).toBe(src);
  });

  test('draws each asset without external subresources', () => {
    for (const { value } of gallery) {
      const xml = svg(value);
      expect(xml).toMatch(/viewBox="0 0 800 600"/);
      expect(xml.replace('http://www.w3.org/2000/svg', '')).not.toMatch(/https?:|\/\/|@import/i);
      expect(xml).not.toMatch(/<script|<foreignObject|\son\w+=/i);
      for (const [, reference] of xml.matchAll(/(?:href="|url\()([^")]+)/g)) {
        expect(reference).toMatch(/^#[a-z]+$/);
      }
    }
  });

  test('uses the source colors and renders the diagonal in user units', () => {
    for (const value of presets.slice(0, 12)) expect(svg(value)).toContain(`fill="${value}"`);
    for (const value of presets.slice(12, 20)) {
      const [first, last] = value.match(/#[a-f0-9]{6}/g);
      const xml = svg(value);
      expect(xml).toContain('x1="50" y1="-50" x2="750" y2="650"');
      expect(xml).toContain(`offset="0" stop-color="${first}"`);
      expect(xml).toContain(`offset="1" stop-color="${last}"`);
    }
    expect(svg('#Ab123c')).toContain('fill="#Ab123c"');
  });

  test('passes managed media paths and fails closed for unknown values', () => {
    const filename = 'a0'.repeat(32) + '.webp';
    const local = '/media/design-lab/' + filename;
    expect(imageSource(local)).toBe(local);
    expect(presetImage(local)).toBe('');
    for (const value of [
      undefined,
      null,
      4,
      {},
      '',
      '/hero.webp',
      '/media/designer/' + filename.toUpperCase(),
      '/media/' + 'd'.repeat(41) + '/' + filename,
      '//media/design-lab/' + filename,
      local + '?version=7',
      local + '\n',
      local + '\r',
      'https://example.invalid/image.webp',
      'https://www.notion.so/images/page-cover/non-preset.png',
      '//example.invalid/image.webp',
      'data:image/svg+xml,<svg/>',
      'javascript:example()',
      '#abc',
      '#adefab\n',
      '#abcdef" onload="x',
      'linear-gradient(135deg,#000000 0%,#ffffff 100%)',
    ]) {
      expect(imageSource(value)).toBe('');
    }
  });
});
