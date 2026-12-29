<!-- Profils : un réglage complet (clic + macros) sauvegardé sous un nom. -->
<script module lang="ts">
  const draft = $state({ name: '' }); // hors du composant : garde la saisie quand la fenêtre est épinglée
</script>

<script lang="ts">
  import { Button } from '@kotbo/ui';
  import { invoke } from '@tauri-apps/api/core';
  import { fly, slide } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import AppList from './AppList.svelte';
  import Icon from './Icon.svelte';
  import { exeOf } from './apps';
  import { importFile, exportFile } from './ImportDialog.svelte';
  import { S, ui, fr, msOf, saveProfile, loadProfile, deleteProfile, type Profile } from './state.svelte';
  import { tr } from './i18n.svelte';

  // Applications d'un profil : la ligne dépliée, la saisie et les programmes ouverts à proposer.
  let editing = $state<string | null>(null);
  let exe = $state('');
  let running = $state<[string, string][]>([]);
  function editApps(name: string) {
    editing = editing === name ? null : name;
    exe = '';
    if (editing) invoke<[string, string][]>('open_programs').then((l) => (running = l), () => {});
  }
  // Un programme n'active qu'un profil : l'ajouter ici le retire des autres.
  function addApp(p: Profile, v: string) {
    let n = exeOf(v.trim().replace(/^"|"$/g, ''));
    if (!n) return;
    if (!n.includes('.')) n += '.exe';
    for (const x of S.profiles) x.apps = (x.apps ?? []).filter((a) => a !== n);
    (p.apps ??= []).push(n);
    exe = '';
  }
  function save() {
    const name = draft.name.trim();
    if (!name) return;
    saveProfile(name);
    draft.name = '';
  }
  const profSub = (p: Profile) => {
    const ms = msOf(p.cfg), r = ms > 0 ? (p.cfg.double ? 2000 : 1000) / ms : 0;
    return `${r >= 1 ? fr(r) + ' ' + tr('clics/s') : ms + ' ms'} · ${p.macros.length} macro${p.macros.length > 1 ? 's' : ''}${p.apps?.length ? ' · ' + p.apps.join(', ') : ''}`;
  };
  const busy = $derived(ui.running || ui.recording);
</script>

<div class="pfwrap">
  <button class="upd" class:avail={!!S.active} aria-expanded={ui.pmenu} title={tr('Profils de réglages')} onclick={() => (ui.pmenu = !ui.pmenu)}>
    {S.active ?? tr('Profils')}
  </button>
  {#if ui.pmenu}
    <div class="pfmenu" transition:fly={{ y: -6, duration: 220, easing: cubicOut }}>
      {#each S.profiles as p (p.name)}
        <div class="pfrow" class:on={S.active === p.name}>
          <span class="pfchk">{#if S.active === p.name}<Icon name="check" size={15} />{/if}</span>
          <button class="pfname" onclick={() => { loadProfile(p); ui.pmenu = false; }} disabled={busy}>
            <span>{p.name}</span><small>{profSub(p)}</small>
          </button>
          <button class="ibtn" aria-label={tr('Applications qui activent {0}', p.name)} title={tr('Activer automatiquement avec une application')} aria-expanded={editing === p.name} onclick={() => editApps(p.name)}><Icon name="grid" size={13} /></button>
          <button class="ibtn" aria-label={tr('Supprimer le profil {0}', p.name)} onclick={() => deleteProfile(p.name)} disabled={busy}><Icon name="cross" size={13} /></button>
        </div>
        {#if editing === p.name}
          <div class="pfapps" transition:slide={{ duration: 200 }}>
            <div class="hint">{tr('Ce profil s’active quand l’une de ces applications passe au premier plan, sauf si des modifications ne sont pas enregistrées.')}</div>
            {#if p.apps?.length}<AppList items={p.apps.map((a) => ({ name: a, path: a }))} onremove={(i) => p.apps!.splice(i, 1)} />{/if}
            <form class="pfadd" onsubmit={(e) => { e.preventDefault(); addApp(p, exe); }}>
              <input list="pfrunning" placeholder={tr('programme.exe')} aria-label={tr('Ajouter une application')} bind:value={exe} />
              <datalist id="pfrunning">{#each running as [name] (name)}<option value={name}></option>{/each}</datalist>
              <Button variant="secondary" size="sm" type="submit" disabled={!exe.trim()}>{tr('Ajouter')}</Button>
            </form>
            {#if ui.fg && !p.apps?.includes(ui.fg)}<button class="ghost" onclick={() => addApp(p, ui.fg!)}>{tr('Ajouter « {0} »', ui.fg)}</button>{/if}
          </div>
        {/if}
      {/each}
      <form class="pfnew" onsubmit={(e) => { e.preventDefault(); save(); }}>
        <input placeholder={tr('Nouveau profil')} aria-label={tr('Nom du profil')} maxlength="30" bind:value={draft.name} />
        <Button variant="secondary" type="submit" disabled={!draft.name.trim()}>{tr('Enregistrer')}</Button>
      </form>
      <div class="io">
        <button class="ghost" onclick={() => { ui.pmenu = false; importFile(); }} disabled={busy}>{tr('Importer…')}</button>
        <button class="ghost" onclick={() => exportFile({ profiles: S.profiles }, 'profils.json')} disabled={!S.profiles.length}>{tr('Exporter les profils…')}</button>
      </div>
    </div>
  {/if}
</div>
