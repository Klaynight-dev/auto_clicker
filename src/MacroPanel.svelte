<!-- Onglet Macro : liste des macros et éditeur d'actions. -->
<script module lang="ts">
  import type { Act } from './macros';

  // « Lancer une application » : liste des programmes du menu Démarrer. Hors du composant : survit à l'épinglage.
  const picker = $state({
    apps: null as [string, string][] | null,
    for: null as Act | null, // l'action qui attend un choix
    query: '',
  });
</script>

<script lang="ts">
  import { ToggleSwitch } from '@kotbo/ui';
  import { invoke } from '@tauri-apps/api/core';
  import { fly, slide } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import AppIcon from './AppIcon.svelte';
  import EmojiPicker from './EmojiPicker.svelte';
  import Icon from './Icon.svelte';
  import Keycap from './Keycap.svelte';
  import Segmented from './Segmented.svelte';
  import { installedApps } from './apps';
  import { ACTS, BLANK, newMacro } from './macros';
  import { S, ui, cur as current, keyName, startRecording } from './state.svelte';
  import { capture, captureNext } from './pin.svelte';
  import { importFile, exportFile } from './ImportDialog.svelte';
  import { tr } from './i18n.svelte';

  const cur = $derived(current());

  const busy = $derived(ui.running || ui.recording);
  let more = $state(false); // actions plus rares, repliées dans le menu
  let asking = $state(false); // avertissement avant d'enregistrer
  let extra = $state<Act | null>(null); // « attendre une couleur » dont les réglages fins sont ouverts
  $effect(() => { if (!ui.amenu) more = false; });

  // Ajout d'une action. Celles qui visent un point le demandent à l'écran (« timer » : le curseur après 3 s).
  function addAct(t: keyof typeof BLANK | 'timer') {
    ui.amenu = false;
    const steps = cur?.steps;
    if (!steps) return;
    const add = (x: object) => { steps.push({ ...BLANK[t === 'timer' ? 'click' : t], ...x } as Act); };
    if (t === 'wait' || t === 'text' || t === 'key' || t === 'launch') return add({});
    capture(t === 'timer' ? 'timer' : 'click', async ([x, y]) => {
      if (t === 'drag') return captureNext(([x2, y2]) => add({ x, y, x2, y2 }));
      if (t === 'waitcolor') {
        const color = await invoke<string | null>('pixel_color', { x, y });
        if (color) add({ x, y, color }); else ui.notice = tr('Couleur illisible à cet endroit.');
      } else add({ x, y });
    });
  }
  const seconds = (v: string) => Math.max(0, Math.round(Number(v) * 1000) || 0);
  const shownApps = $derived((picker.apps ?? []).filter(([n]) => n.toLowerCase().includes(picker.query.trim().toLowerCase())));
  async function browse(a: Act) {
    const p = await invoke<string | null>('pick_app');
    if (p && a.type === 'launch') a.path = p;
  }
  async function openApps(a: Act) {
    picker.for = a;
    picker.query = '';
    picker.apps ??= await installedApps();
  }
  function chooseApp(path: string) {
    if (picker.for?.type === 'launch') picker.for.path = path;
    picker.for = null;
  }
  function addMacro() {
    const m = newMacro(`Macro ${S.macros.length + 1}`);
    S.macros.push(m);
    S.sel = m.id;
  }
  function removeMacro(id: string) {
    if (S.macros.length < 2) return;
    S.macros = S.macros.filter((m) => m.id !== id);
    if (S.sel === id) S.sel = S.macros[0].id;
  }
</script>

  <section class="mlist card d0" aria-label={tr('Mes macros')}>
    <b class="ic"><Icon name="code" size={16} />{tr('Mes macros')}</b>
    {#each S.macros as m (m.id)}
      <button class="mitem" class:on={m.id === S.sel} onclick={() => (S.sel = m.id)}>
        {#if m.emoji}<i class="memo">{m.emoji}</i>{/if}
        <span><b>{m.name || tr('Sans nom')}</b><small>{tr(m.steps.length > 1 ? '{0} actions' : '{0} action', m.steps.length)}</small></span>
        <kbd>{keyName(m.key)}</kbd>
      </button>
    {/each}
    <div class="grow"></div>
    <button class="dashed" onclick={addMacro} disabled={busy}><Icon name="plus" size={15} />{tr('Nouvelle macro')}</button>
    <div class="io">
      <button class="ghost" onclick={importFile} disabled={busy}>{tr('Importer…')}</button>
      <button class="ghost" onclick={() => cur && exportFile({ macros: [cur] }, (cur.name || 'macro') + '.json')}>{tr('Exporter…')}</button>
    </div>
  </section>

  {#if cur}
  <section class="editor card d1">
    {#if picker.for}
      <div class="appick" transition:fly={{ y: 8, duration: 220, easing: cubicOut }}>
        <div class="ehead">
          <b class="grow">{tr('Choisir une application')}</b>
          <button class="ibtn" aria-label={tr('Fermer')} onclick={() => (picker.for = null)}><Icon name="cross" size={14} /></button>
        </div>
        <input class="ainp srch" placeholder={tr('Rechercher parmi les applications installées')} aria-label={tr('Rechercher')} bind:value={picker.query} />
        <div class="alist">
          {#if !picker.apps}<div class="empty">{tr('Recherche des applications…')}</div>
          {:else}
            {#each shownApps as [name, path] (path)}
              <button onclick={() => chooseApp(path)}><AppIcon path={path} size={18} />{name}</button>
            {:else}<div class="empty">{tr('Aucune application trouvée. Utilise « Parcourir… ».')}</div>{/each}
          {/if}
        </div>
      </div>
    {/if}
    <div class="ehead">
      <EmojiPicker bind:value={cur.emoji} disabled={busy} />
      <input class="mname" aria-label={tr('Nom de la macro')} bind:value={cur.name} maxlength="30" disabled={busy} />
      <span class="klabel">{tr('Touche')}</span>
      <Keycap id={'m:' + cur.id} key={cur.key} />
      <button class="ibtn" aria-label={tr('Supprimer la macro')} title={tr('Supprimer la macro')} onclick={() => removeMacro(cur.id)} disabled={busy || S.macros.length < 2}><Icon name="trash" size={15} /></button>
    </div>
    {#if ui.hkErr}<div class="err">{ui.hkErr}</div>{/if}

    <div class="acts">
      {#each cur.steps as a, i (a)}
        <div class="act" transition:slide={{ duration: 280, easing: cubicOut }}>
          <span class="tag" title={tr(ACTS[a.type].label)}><Icon name={ACTS[a.type].icon} size={15} /></span>
          {#if a.type === 'click' || a.type === 'move' || a.type === 'scroll' || a.type === 'drag' || a.type === 'waitcolor'}
            <span class="lbl">{tr(ACTS[a.type].label)}</span>
            <input class="ainp num xy" type="number" aria-label="X" bind:value={a.x} disabled={busy} />
            <input class="ainp num xy" type="number" aria-label="Y" bind:value={a.y} disabled={busy} />
            {#if a.type === 'drag'}
              <span class="lbl" aria-hidden="true">→</span>
              <input class="ainp num xy" type="number" aria-label={tr('Arrivée X')} bind:value={a.x2} disabled={busy} />
              <input class="ainp num xy" type="number" aria-label={tr('Arrivée Y')} bind:value={a.y2} disabled={busy} />
              <input class="ainp num xy" type="number" min="0" aria-label={tr('Durée (ms)')} bind:value={a.ms} disabled={busy} /><span class="unit">ms</span>
            {:else if a.type === 'scroll'}
              <input class="ainp num xy" type="number" min="-100" max="100" aria-label={tr('Crans (positif : vers le bas)')} title={tr('Crans (positif : vers le bas)')} bind:value={a.dy} disabled={busy} /><span class="unit">{tr('crans ↓')}</span>
              {#if a.dx}<input class="ainp num xy" type="number" min="-100" max="100" aria-label={tr('Crans (positif : vers la droite)')} bind:value={a.dx} disabled={busy} /><span class="unit">{tr('crans →')}</span>{/if}
            {:else if a.type === 'waitcolor'}
              <input class="color" type="color" aria-label={tr('Couleur attendue')} bind:value={a.color} disabled={busy} />
              <button class="pillbtn" aria-expanded={extra === a} onclick={() => (extra = extra === a ? null : a)} disabled={busy}>{tr('Réglages')}</button>
            {/if}
            {#if a.type === 'click' || a.type === 'drag'}
              <select class="ainp" aria-label={tr('Bouton')} bind:value={a.button} disabled={busy}>
                <option value="left">{tr('Gauche')}</option><option value="middle">{tr('Milieu')}</option><option value="right">{tr('Droit')}</option>
              </select>
            {/if}
          {:else if a.type === 'wait'}
            <span class="lbl">{tr('Attendre')}</span>
            <input class="ainp num" type="number" min="1" aria-label={tr('Durée (ms)')} bind:value={a.ms} disabled={busy} /><span class="unit">ms</span>
          {:else if a.type === 'text'}
            <input class="ainp grow" placeholder={tr('Texte à écrire')} aria-label={tr('Texte')} bind:value={a.text} disabled={busy} />
            <span class="chk">{tr('Entrée')}<ToggleSwitch size="sm" checked={a.enter} onToggle={(v) => (a.enter = v)} ariaLabel={tr('Entrée')} disabled={busy} /></span>
          {:else if a.type === 'key'}
            <span class="lbl">{tr('Touche')}</span>
            <Keycap id={'s:' + i} key={a.combo} />
          {:else if a.type === 'launch'}
            <AppIcon path={a.path} />
            <input class="ainp grow" placeholder={tr('Programme, fichier ou lien')} aria-label={tr('Application')} bind:value={a.path} disabled={busy} />
            <button class="pillbtn" onclick={() => openApps(a)} disabled={busy}>{tr('Applications')}</button>
            <button class="pillbtn" onclick={() => browse(a)} disabled={busy}>{tr('Parcourir…')}</button>
          {/if}
          <span class="grow"></span>
          <button class="ibtn dim" aria-label={tr('Supprimer l’action {0}', i + 1)} onclick={() => cur.steps.splice(i, 1)} disabled={busy}><Icon name="cross" size={13} /></button>
          {#if a.type === 'waitcolor' && extra === a}
            <div class="extra">
              <label>{tr('Tolérance')}<input class="ainp num" type="number" min="0" max="255" bind:value={a.tolerance} disabled={busy} /></label>
              <label title={tr('0 : attendre sans limite')}>{tr('Abandonner après')}<input class="ainp num" type="number" min="0" value={a.timeout / 1000} onchange={(e) => (a.timeout = seconds(e.currentTarget.value))} disabled={busy} />s</label>
            </div>
          {/if}
        </div>
      {:else}
        <div class="empty">{tr('Aucune action. Ajoute un clic, du texte, une touche ou une application.')}</div>
      {/each}
    </div>

    <div class="efoot">
      <div class="addwrap">
        <button class="dashed pill" aria-expanded={ui.amenu} onclick={() => { asking = false; ui.amenu = !ui.amenu; }} disabled={busy}><Icon name="plus" size={15} />{tr('Ajouter une action')}</button>
        {#if ui.amenu}
          <div class="amenu" transition:fly={{ y: 6, duration: 220, easing: cubicOut }}>
            <button onclick={() => addAct('click')}><Icon name="pin" size={15} />{tr('Clic sur l’écran')}</button>
            <button onclick={() => addAct('timer')}><Icon name="pin" size={15} />{tr('Point dans 3 s')}</button>
            <button onclick={() => addAct('wait')}><Icon name="clock" size={15} />{tr('Attente')}</button>
            <button onclick={() => addAct('text')}><Icon name="pen" size={15} />{tr('Écrire du texte')}</button>
            <button onclick={() => addAct('key')}><Icon name="code" size={15} />{tr('Touche ou raccourci')}</button>
            <button onclick={() => addAct('launch')}><Icon name="grid" size={15} />{tr('Lancer une application')}</button>
            {#if more}
              <button onclick={() => addAct('scroll')}><Icon name="mouseM" size={15} />{tr('Molette')}</button>
              <button onclick={() => addAct('drag')}><Icon name="tr" size={15} />{tr('Glisser (deux points)')}</button>
              <button onclick={() => addAct('move')}><Icon name="br" size={15} />{tr('Déplacer le curseur')}</button>
              <button onclick={() => addAct('waitcolor')}><Icon name="clock" size={15} />{tr('Attendre une couleur')}</button>
            {:else}
              <!-- stopPropagation : le bouton disparaît, le menu ne doit pas se croire cliqué ailleurs -->
              <button onpointerdown={(e) => e.stopPropagation()} onclick={() => (more = true)}><Icon name="plus" size={15} />{tr('Plus d’actions…')}</button>
            {/if}
          </div>
        {/if}
      </div>
      <div class="addwrap">
        <button class="dashed pill" aria-expanded={asking} onclick={() => { ui.amenu = false; asking = !asking; }} disabled={busy}><i class="recdot"></i>{tr('Enregistrer mes gestes')}</button>
        {#if asking && !busy}
          <div class="amenu ask" transition:fly={{ y: 6, duration: 220, easing: cubicOut }}>
            <p>{tr('Clics, molette et clavier sont ajoutés à cette macro jusqu’à l’arrêt. Tout ce que vous tapez est enregistré, mots de passe compris.')}</p>
            <button class="start" onclick={() => { asking = false; startRecording(); }}><i class="recdot"></i>{tr('Démarrer l’enregistrement')}</button>
            <button onclick={() => (asking = false)}>{tr('Annuler')}</button>
          </div>
        {/if}
      </div>
      <div class="rep">
        <span class="chk" title={tr("Tourne tant que la touche de la macro est maintenue, et s'arrête dès qu'elle est relâchée.")}>{tr('Maintenir pour lancer')}<ToggleSwitch size="sm" checked={!!cur.hold} onToggle={(v) => (cur.hold = v)} ariaLabel={tr('Maintenir pour lancer')} disabled={busy} /></span>
        {#if cur.mode === 'n'}<input class="ainp num" type="number" min="1" aria-label={tr('Nombre de fois')} bind:value={cur.n} disabled={busy} />{/if}
        <Segmented label={tr('Répétition')} value={cur.mode} onchange={(v) => (cur.mode = v)}
          options={[{ value: 'once', label: tr('Une fois') }, { value: 'loop', label: tr('En boucle') }, { value: 'n', label: tr('Nombre de fois') }]} />
      </div>
    </div>
  </section>
  {/if}
