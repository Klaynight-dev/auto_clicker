<!-- Nouveautés : « Titre : texte » sur deux colonnes, puis améliorations et corrections en listes simples. -->
<script lang="ts">
  import { tr, isEn } from './i18n.svelte';
  import type { versions } from './changelog';

  const { list }: { list: typeof versions } = $props();

  const KINDS = [['Amélioration : ', 'Améliorations'], ['Correction : ', 'Corrections'], ['Site : ', 'Site']] as const;
  const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
  // « 2026-12-29 » → « 29 décembre 2026 » (midi : le fuseau ne change pas le jour).
  const day = (d: string) => new Date(d + 'T12:00').toLocaleDateString(isEn() ? 'en-GB' : 'fr-FR', { day: 'numeric', month: 'long', year: 'numeric' });

  function split(items: string[]) {
    const fresh = items.filter((i) => !KINDS.some(([p]) => i.startsWith(p))).map((i) => {
      const m = i.match(/^([^:.«]{2,32}) : (.+)$/);
      return { title: m?.[1], text: m ? cap(m[2]) : i };
    });
    const rest = KINDS.map(([prefix, label]) => ({ label, items: items.filter((i) => i.startsWith(prefix)).map((i) => cap(i.slice(prefix.length))) }));
    return { fresh, rest: rest.filter((g) => g.items.length) };
  }
</script>

{#each list as n (n.v)}
  {@const s = split(n.items)}
  <section class="news">
    <h3>{n.v}<small>{day(n.date)}</small></h3>
    {#if s.fresh.length}
      <dl>
        {#each s.fresh as it}
          <div>{#if it.title}<dt>{it.title}</dt>{/if}<dd>{it.text}</dd></div>
        {/each}
      </dl>
    {/if}
    {#each s.rest as g}
      <h4>{tr(g.label)}</h4>
      <ul>{#each g.items as it}<li>{it}</li>{/each}</ul>
    {/each}
  </section>
{/each}
