import { error } from '@sveltejs/kit';
export async function load({ params, parent }) {
  const item = (await parent()).galleries?.find((item) => item.slug === params.gallery);
  if (!item) error(404, 'Halaman belum diterbitkan.');
  return { item };
}
