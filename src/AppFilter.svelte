<!-- Filtre d'applications : Toutes / liste blanche / liste noire, une seule recherche sur les applications ouvertes et installées, ajout par fichier ou nom d'exe en secours. -->
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import Segmented from './Segmented.svelte';
  import AppList from './AppList.svelte';
  import Icon from './Icon.svelte';
  import { installedApps, exeOf, pickRows } from './apps';
  import { slide } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import { tr } from './i18n.svelte';

  type Mode = 'off' | 'white' | 'black';
  let { mode = $bindable(), apps = $bindable(), disabled = false }: { mode: Mode; apps: string[]; disabled?: boolean } = $props();

  let query = $state('');
  let installed = $state<[string, string][] | null>(null); // null = en cours de lecture
  let open = $state<[string, string][]>([]); // programmes qui ont une fenêtre ouverte
  const targets = $state<Record<string, string>>({}); // raccourci choisi → exe visé
  let search = $state<HTMLInputElement>();
  let body = $state<HTMLElement>();

  const rows = $derived(pickRows(open, installed ?? [], apps, targets, query));
  const typed = $derived(query.trim().replace(/^"|"$/g, ''));
  const addable = $derived(/\.(exe|lnk)$/i.test(typed)); // nom ou chemin tapé à la main, absent des listes

  const refresh = async () => { open = await invoke<[string, string][]>('open_programs'); };
  $effect(() => {
    if (mode === 'off') return;
    refresh();
    installedApps().then((l) => (installed = l));
  });

  async function add(v: string) {
    let p = v.trim().replace(/^"|"$/g, '');
    if (/\.lnk$/i.test(p)) { // un raccourci → le programme visé
      const target = (await invoke<string | null>('resolve_lnk', { path: p })) ?? '';
      if (target) targets[p] = exeOf(target);
      p = target;
    }
    const n = exeOf(p);
    if (n && !apps.some((a) => exeOf(a) === n)) apps.push(/[\\/]/.test(p) || p.includes('.') ? p : p + '.exe');
    query = '';
  }
  // La ligne choisie disparaît de la liste : le focus revient à la recherche au lieu de se perdre.
  const pick = (p: string) => { search?.focus(); add(p); };
  const browse = async () => { const p = await invoke<string | null>('pick_app'); if (p) add(p); };

  // Entrée ajoute la première ligne ; les flèches passent de la recherche aux lignes.
  function keys(e: KeyboardEvent) {
    const list = [...body!.querySelectorAll<HTMLButtonElement>('.aitem.choose')];
    const i = list.indexOf(e.target as HTMLButtonElement);
    if (i < 0 && e.target !== search) return;
    if (e.key === 'Enter' && e.target === search) { e.preventDefault(); if (typed) list[0]?.click(); }
    else if (e.key === 'ArrowDown') { e.preventDefault(); list[i + 1]?.focus(); }
    else if (e.key === 'ArrowUp' && i >= 0) { e.preventDefault(); (list[i - 1] ?? search)?.focus(); }
  }
</script>

<div class="rhead wide"><div class="name">{tr('Applications')}<span class="info" tabindex="0" role="img" title={tr("Choisis dans quels programmes le clic automatique agit : « Toutes » clique partout, « Liste blanche » seulement dans les programmes de la liste, « Liste noire » jamais dedans.")} aria-label={tr("Choisis dans quels programmes le clic automatique agit : « Toutes » clique partout, « Liste blanche » seulement dans les programmes de la liste, « Liste noire » jamais dedans.")}>i</span></div>
<Segmented label={tr("Filtre d'applications")} stretch value={mode} onchange={(v) => (mode = v)}
  options={[{ value: 'off', label: tr('Toutes') }, { value: 'white', label: tr('Liste blanche') }, { value: 'black', label: tr('Liste noire') }]} /></div>
{#if mode !== 'off'}
<!-- svelte-ignore a11y_no_static_element_interactions : raccourcis clavier délégués aux champs et boutons qu'il contient -->
<div class="afbody" bind:this={body} onkeydown={keys} transition:slide={{ duration: 280, easing: cubicOut }}>
  <div class="hint">{tr(mode === 'white' ? 'Clique seulement quand la fenêtre au premier plan appartient à l’un de ces programmes.' : 'Ne clique jamais quand la fenêtre au premier plan appartient à l’un de ces programmes.')}</div>
  {#if apps.length}<AppList items={apps.map((a) => ({ name: exeOf(a), path: a }))} onremove={(i) => apps.splice(i, 1)} {disabled} />{/if}
  <div class="aadd">
    <input class="ainp asrch" bind:this={search} placeholder={tr('Rechercher ou saisir programme.exe')} aria-label={tr('Rechercher une application')} bind:value={query} onfocus={refresh} {disabled} />
    <button class="pillbtn" onclick={browse} {disabled}>{tr('Parcourir…')}</button>
  </div>
  <div class="apick">
    {#if addable}
      <button class="aitem choose" onclick={() => pick(typed)} {disabled}><Icon name="plus" size={18} /><span class="name">{tr('Ajouter « {0} »', typed)}</span></button>
    {/if}
    <AppList items={rows} onpick={pick} {disabled} />
    {#if installed === null}<div class="hint">{tr('Recherche des applications…')}</div>
    {:else if !rows.length && !addable}<div class="hint">{tr('Aucun résultat')}</div>{/if}
  </div>
</div>
{/if}
