import { origin } from '../lib/server/api.js';
export function load() {
  return { origin: origin() };
}
