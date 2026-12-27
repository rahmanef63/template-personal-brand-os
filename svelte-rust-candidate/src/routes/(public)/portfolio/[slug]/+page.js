import { error } from '@sveltejs/kit';

export async function load({ parent, params }) {
  const { portfolio } = await parent();
  const work = portfolio.find((entry) => entry.slug === params.slug);
  if (!work) error(404, 'Studi kasus tidak ditemukan.');
  return { work };
}
