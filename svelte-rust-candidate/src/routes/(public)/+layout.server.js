import { published } from '../../lib/server/api.js';
export async function load({ depends }) {
  depends('pilot:public');
  return published();
}
