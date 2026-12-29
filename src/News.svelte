<!-- Nouveautés : les nouveautés titrées (« Titre : texte ») en tuiles, le reste replié. -->
<script lang="ts">
  import { slide } from 'svelte/transition';
  import { prefersReducedMotion } from 'svelte/motion';
  import Icon from './Icon.svelte';
  import { tr, isEn } from './i18n.svelte';
  import type { versions } from './changelog';

  const { list }: { list: typeof versions } = $props();

  const ICONS = { 'Enregistreur': 'mouseL', 'Nouvelles actions': 'plus', 'Minuterie': 'clock', 'Arrêt d’urgence': 'cross', 'Profils par application': 'grid', 'Export et import': 'ext', 'Arrière-plan': 'pen' } as const;
  const KINDS = [['Amélioration : ', 'Améliorations'], ['Correction : ', 'Corrections'], ['Site : ', 'Site']] as const;
  // « 2026-12-29 » → « 29 décembre 2026 » (midi : le fuseau ne change pas le jour).
  const day = (d: string) => new Date(d + 'T12:00').toLocaleDateString(isEn() ? 'en-GB' : 'fr-FR', { day: 'numeric', month: 'long', year: 'numeric' });
  const cap = (s: string) => s[0].toUpperCase() + s.slice(1);

  function split(items: string[]) {
    const tiles: { title: string; text: string }[] = [], news: string[] = [];
    const rest = KINDS.map(([prefix, label]) => ({ label, items: items.filter((i) => i.startsWith(prefix)).map((i) => cap(i.slice(prefix.length))) }));
    for (const item of items.filter((i) => !KINDS.some(([p]) => i.startsWith(p)))) {
      const m = item.match(/^([^:.«]{2,32}) : (.+)$/);
      if (m) tiles.push({ title: m[1], text: cap(m[2]) }); else news.push(item);
    }
    // Sans tuile ni nouveauté à montrer, rien à cacher : la version s'affiche dépliée.
    return { tiles, news, rest: rest.filter((g) => g.items.length) };
  }
  let open = $state<Record<string, boolean>>({});
  const count = (rest: { items: string[] }[]) => rest.reduce((n, g) => n + g.items.length, 0);
</script>

{#each list as n (n.v)}
  {@const s = split(n.items)}
  {@const bare = !s.tiles.length && !s.news.length}
  <section class="news">
    <h3><span>{tr('Version {0}', n.v)}</span><small>{day(n.date)}</small></h3>
    {#if s.tiles.length}
      <div class="tiles">
        {#each s.tiles as t, i}
          <article style="--i:{i}">
            <span class="badge"><Icon name={ICONS[t.title as keyof typeof ICONS] ?? 'check'} size={20} /></span>
            <b>{t.title}</b>
            <p>{t.text}</p>
          </article>
        {/each}
      </div>
    {/if}
    {#if s.news.length}<ul>{#each s.news as it}<li>{it}</li>{/each}</ul>{/if}
    {#if s.rest.length}
      {#if !bare}
        <button class="more" aria-expanded={!!open[n.v]} onclick={() => (open[n.v] = !open[n.v])}>
          {tr(open[n.v] ? 'Masquer les détails' : 'Voir {0} autres changements', count(s.rest))}
        </button>
      {/if}
      {#if bare || open[n.v]}
        <div transition:slide={{ duration: prefersReducedMotion.current ? 0 : 220 }}>
          {#each s.rest as g}
            <h4>{tr(g.label)}</h4>
            <ul>{#each g.items as it}<li>{it}</li>{/each}</ul>
          {/each}
        </div>
      {/if}
    {/if}
  </section>
{/each}
