import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  root: 'site',
  base: './',
  plugins: [svelte()],
  build: { outDir: '../dist-site', emptyOutDir: true },
});
