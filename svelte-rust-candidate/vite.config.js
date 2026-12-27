import { sveltekit } from '@sveltejs/kit/vite';
import adapter from '@sveltejs/adapter-node';
import { defineConfig } from 'vite';

export default defineConfig({
  cacheDir: './.vite',
  plugins: [sveltekit({ adapter: adapter(), serviceWorker: { register: false } })],
});
