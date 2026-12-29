<!-- Liste de programmes avec leur icône, alignée à gauche : lignes à choisir (onpick) ou à retirer (onremove). -->
<script lang="ts">
  import AppIcon from './AppIcon.svelte';
  import Icon from './Icon.svelte';
  import type { AppRow } from './apps';
  import { tr } from './i18n.svelte';

  const { items, onpick, onremove, disabled = false }: {
    items: AppRow[];
    onpick?: (path: string) => void;
    onremove?: (index: number) => void;
    disabled?: boolean;
  } = $props();
</script>

<div class="applist">
  {#each items as it, i (it.path)}
    {#if it.group && it.group !== items[i - 1]?.group}<div class="agroup">{tr(it.group)}</div>{/if}
    {#if onpick}
      <button class="aitem choose" onclick={() => onpick(it.path)} {disabled}><AppIcon path={it.path} /><span class="name">{it.name}</span></button>
    {:else}
      <div class="aitem">
        <AppIcon path={it.path} /><span class="name">{it.name}</span>
        {#if onremove}<button class="ibtn dim" aria-label={tr('Retirer {0}', it.name)} onclick={() => onremove(i)} {disabled}><Icon name="cross" size={13} /></button>{/if}
      </div>
    {/if}
  {/each}
</div>
