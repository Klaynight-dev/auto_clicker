<!-- Liste de programmes avec leur icône, alignée à gauche : lignes à choisir (onpick) ou à retirer (onremove). -->
<script lang="ts">
  import AppIcon from './AppIcon.svelte';
  import Icon from './Icon.svelte';
  import { slide } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import { tr } from './i18n.svelte';

  type Item = { name: string; path: string; off?: boolean };
  const { items, onpick, onremove, empty, searchable = false, disabled = false }: {
    items: Item[];
    onpick?: (path: string) => void;
    onremove?: (index: number) => void;
    empty?: string;
    searchable?: boolean; // champ de recherche au-dessus de la liste
    disabled?: boolean;
  } = $props();
  let query = $state('');
  const shown = $derived(searchable ? items.filter((i) => i.name.toLowerCase().includes(query.trim().toLowerCase())) : items);
</script>

<div class="apick" transition:slide={{ duration: 280, easing: cubicOut }}>
  {#if searchable}<input class="ainp asrch" placeholder={tr('Rechercher une application')} aria-label={tr('Rechercher')} bind:value={query} />{/if}
  <div class="applist">
  {#each shown as it, i (it.path)}
    {#if onpick}
      <button class="aitem choose" onclick={() => onpick(it.path)} disabled={disabled || it.off}><AppIcon path={it.path} /><span class="name">{it.name}</span></button>
    {:else}
      <div class="aitem">
        <AppIcon path={it.path} /><span class="name">{it.name}</span>
        {#if onremove}<button class="ibtn dim" aria-label={tr('Retirer {0}', it.name)} onclick={() => onremove(i)} {disabled}><Icon name="cross" size={13} /></button>{/if}
      </div>
    {/if}
  {:else}
    {#if empty && !items.length}<div class="hint">{empty}</div>{:else if items.length}<div class="hint">{tr('Aucun résultat')}</div>{/if}
  {/each}
  </div>
</div>
