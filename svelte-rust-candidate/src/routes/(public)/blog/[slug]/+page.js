import { error } from '@sveltejs/kit';

export async function load({ parent, params }) {
  const { posts } = await parent();
  const post = posts.find((entry) => entry.slug === params.slug);
  if (!post) error(404, 'Tulisan tidak ditemukan.');
  return { post };
}
