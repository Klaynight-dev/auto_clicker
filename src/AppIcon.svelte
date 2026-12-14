<!-- Icône système d'un programme, raccourci ou fichier ; l'icône générique tant qu'elle charge ou si le chemin n'est pas complet. -->
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import Icon from './Icon.svelte';
  const cache = new Map<string, Promise<string | null>>();
  const { path, size = 18 }: { path: string; size?: number } = $props();
  let src = $state<string | null>(null);
  $effect(() => {
    const p = path.trim().replace(/^"|"$/g, '');
    src = null;
    if (!/[\\/]/.test(p)) return; // un nom seul (« notepad.exe ») ne dit pas où chercher
    if (!cache.has(p)) cache.set(p, invoke<string | null>('app_icon', { path: p }).catch(() => null));
    let live = true;
    cache.get(p)!.then((v) => live && (src = v));
    return () => (live = false);
  });
</script>

{#if src}<img {src} alt="" width={size} height={size} style="flex:none;object-fit:contain" />{:else}<Icon name="grid" {size} />{/if}
