import { defineConfig } from 'vite';
import { resolve } from 'node:path';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  root: 'site',
  base: './',
  plugins: [svelte()],
  build: { outDir: '../dist-site', emptyOutDir: true, rollupOptions: { input: { main: resolve('site/index.html'), docs: resolve('site/docs/index.html') } } },
});
