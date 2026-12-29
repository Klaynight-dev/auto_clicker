<!-- Bouton d'une touche : un clic lance la capture, gérée par App.svelte. -->
<script lang="ts">
  import Icon from './Icon.svelte';
  import { ui, keyName } from './state.svelte';
  import { tr } from './i18n.svelte';
  const { id, key }: { id: string; key: string } = $props();
</script>

<button class="keycap" class:on={ui.capturing === id} onclick={() => (ui.capturing = id)} disabled={ui.running}>
  {ui.capturing === id ? tr(id.startsWith('s:') ? 'Touche ou clic…' : 'Appuyez sur une touche…') : keyName(key)}
  {#if ui.capturing !== id}<Icon name="pen" size={12} />{/if}
</button>
