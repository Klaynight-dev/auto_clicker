<!-- Filtre d'applications : Toutes / liste blanche / liste noire, avec ajout à la main, par fichier, depuis les applications installées ou ouvertes. -->
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import Segmented from './Segmented.svelte';
  import AppList from './AppList.svelte';
  import { installedApps, exeOf } from './apps';
  import { slide } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import { tr } from './i18n.svelte';

  type Mode = 'off' | 'white' | 'black';
  let { mode = $bindable(), apps = $bindable(), disabled = false }: { mode: Mode; apps: string[]; disabled?: boolean } = $props();

  let name = $state('');
  let installed = $state<[string, string][] | null>(null); // null = panneau fermé
  let detected = $state<[string, string][] | null>(null); // programmes qui ont une fenêtre ouverte ; null = panneau fermé

  async function add(v: string) {
    let p = v.trim().replace(/^"|"$/g, '');
    if (/\.lnk$/i.test(p)) p = (await invoke<string | null>('resolve_lnk', { path: p })) ?? ''; // un raccourci → le programme visé
    const n = exeOf(p);
    if (n && !apps.some((a) => exeOf(a) === n)) apps.push(/[\\/]/.test(p) || p.includes('.') ? p : p + '.exe');
    name = '';
  }
  const browse = async () => { const p = await invoke<string | null>('pick_app'); if (p) add(p); };
  const toggleInstalled = async () => { installed = installed ? null : []; if (installed) installed = await installedApps(); };
  const detect = async () => { detected = detected ? null : await invoke<[string, string][]>('open_programs'); };
</script>

<div class="rhead wide"><div class="name">{tr('Applications')}<span class="info" tabindex="0" role="img" data-tip={tr("Choisis dans quels programmes le clic automatique agit : « Toutes » clique partout, « Liste blanche » seulement dans les programmes de la liste, « Liste noire » jamais dedans.")} aria-label={tr("Choisis dans quels programmes le clic automatique agit : « Toutes » clique partout, « Liste blanche » seulement dans les programmes de la liste, « Liste noire » jamais dedans.")}>i</span></div>
<Segmented label={tr("Filtre d'applications")} stretch value={mode} onchange={(v) => (mode = v)}
  options={[{ value: 'off', label: tr('Toutes') }, { value: 'white', label: tr('Liste blanche') }, { value: 'black', label: tr('Liste noire') }]} /></div>
{#if mode !== 'off'}
<div class="afbody" transition:slide={{ duration: 280, easing: cubicOut }}>
  <div class="hint">{tr(mode === 'white' ? 'Clique seulement quand la fenêtre au premier plan appartient à l’un de ces programmes.' : 'Ne clique jamais quand la fenêtre au premier plan appartient à l’un de ces programmes.')}</div>
  <AppList items={apps.map((a) => ({ name: exeOf(a), path: a }))} onremove={(i) => apps.splice(i, 1)} {disabled} />
  <div class="aadd">
    <input class="ainp" placeholder="programme.exe" aria-label={tr('Nom du programme')} bind:value={name} onkeydown={(e) => e.key === 'Enter' && add(name)} {disabled} />
    <button class="pillbtn" onclick={() => add(name)} disabled={disabled || !name.trim()}>{tr('Ajouter')}</button>
    <button class="pillbtn" onclick={browse} {disabled}>{tr('Parcourir…')}</button>
    <button class="pillbtn" aria-expanded={!!installed} onclick={toggleInstalled} {disabled}>{tr('Applications')}</button>
    <button class="pillbtn" aria-expanded={!!detected} onclick={detect} {disabled}>{tr('Détecter')}</button>
  </div>
  {#if installed}
    <AppList items={installed.map(([n, p]) => ({ name: n, path: p }))} onpick={add} empty={tr('Recherche des applications…')} searchable {disabled} />
  {/if}
  {#if detected}
    <AppList items={detected.map(([n, p]) => ({ name: n, path: p, off: apps.some((x) => exeOf(x) === n) }))} onpick={add}
      empty={tr('Aucun programme avec une fenêtre ouverte.')} searchable {disabled} />
  {/if}
</div>
{/if}
