export function load({ url }) {
  return { selectedCategory: url.searchParams.get('kategori') || '' };
}
