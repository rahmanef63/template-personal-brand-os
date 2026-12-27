export function load({ url }) {
  return { variant: url.searchParams.get('variant') === 'b' ? 'b' : 'a' };
}
