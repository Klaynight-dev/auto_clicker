<!-- Remplace @kotbo/ui/icons/Papicon : inutile d'embarquer tous les jeux d'icônes. Seule la croix (fermeture des fenêtres Kotbo UI) est gardée. -->
<script lang="ts">
  import Icon from './Icon.svelte';
  const { icon, size = 16 }: { icon?: string; size?: number } = $props();
</script>

{#if icon === 'x'}<Icon name="cross" {size} />{/if}
