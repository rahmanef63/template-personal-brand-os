export function load({ url }) {
  return { topic: (url.searchParams.get('topic') || '').trim().slice(0, 120) };
}
