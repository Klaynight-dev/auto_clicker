<!-- Remplace @kotbo/ui/icons/Papicon : inutile d'embarquer tous les jeux d'icônes. Seuls la croix (fenêtres) et le chevron (menus) de Kotbo UI sont gardés. -->
<script lang="ts">
  import Icon from './Icon.svelte';
  const { icon, size = 16 }: { icon?: string; size?: number } = $props();
</script>

{#if icon === 'x'}<Icon name="cross" {size} />{:else if icon === 'chevron-down'}<svg width={size} height={size} viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M2.5 4.5L6 8l3.5-3.5" /></svg>{/if}
