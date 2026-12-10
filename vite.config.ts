import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// shortcut: toute icône demandée à un composant @kotbo/ui devient invisible, sauf la croix (voir NoIcon.svelte) ; ajouter ici les autres si l'app en utilise.
const noKotboIcons = {
  name: 'no-kotbo-icons',
  enforce: 'pre' as const,
  resolveId(id: string, importer?: string) {
    if (importer?.includes('@kotbo') && id.endsWith('icons/Papicon.svelte')) {
      return fileURLToPath(new URL('./src/NoIcon.svelte', import.meta.url));
    }
  },
};

export default defineConfig({
  plugins: [noKotboIcons, svelte()],
  clearScreen: false,
  build: { target: 'esnext', modulePreload: false, reportCompressedSize: false },
  server: { port: 1420, strictPort: true },
});
