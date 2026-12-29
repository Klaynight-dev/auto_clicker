<!-- Nouveautés d'une ou plusieurs versions, rangées par nature. Une puce « Titre : texte » affiche le titre en gras. -->
<script lang="ts">
  import Icon from './Icon.svelte';
  import { tr } from './i18n.svelte';
  import type { versions } from './changelog';

  const { list }: { list: typeof versions } = $props();

  const KINDS = [
    { k: 'new', prefix: '', label: 'Nouveau', icon: 'plus' },
    { k: 'better', prefix: 'Amélioration : ', label: 'Amélioré', icon: 'pen' },
    { k: 'fix', prefix: 'Correction : ', label: 'Corrigé', icon: 'check' },
    { k: 'site', prefix: 'Site : ', label: 'Site', icon: 'grid' },
  ] as const;
  const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
  const parse = (item: string) => {
    const kind = KINDS.find((x) => x.prefix && item.startsWith(x.prefix)) ?? KINDS[0];
    const text = item.slice(kind.prefix.length);
    const m = text.match(/^([^:.«]{2,32}) : (.+)$/);
    return { k: kind.k, title: m?.[1], text: cap(m ? m[2] : text) };
  };
  const groups = (items: string[]) => {
    const parsed = items.map(parse);
    return KINDS.map((g) => ({ ...g, items: parsed.filter((x) => x.k === g.k) })).filter((g) => g.items.length);
  };
</script>

{#each list as n (n.v)}
  <section class="news">
    <h3>{tr('Version {0}', n.v)}<small>{n.date}</small></h3>
    {#each groups(n.items) as g (g.k)}
      <h4 class={g.k}><Icon name={g.icon} size={13} />{tr(g.label)}</h4>
      <ul class={g.k}>
        {#each g.items as it}<li>{#if it.title}<b>{it.title}</b>{/if}<span>{it.text}</span></li>{/each}
      </ul>
    {/each}
  </section>
{/each}
