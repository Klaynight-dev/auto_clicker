<!-- Page Préférences. -->
<script module lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { S, chooseBg, removeBg } from './state.svelte';
  import { bgUrl } from './bg';
  import { BG_MAX } from './settings';
  import { tr } from './i18n.svelte';

  const sys = $state({
    autostart: false, // la source de vérité est le système, pas le fichier de préférences
    store: { dir: '', def: '' }, // où sont rangés profils, macros et préférences (fichier JSON)
    storeErr: '',
    bgErr: '',
  });
  // Lus au lancement de l'appli, pas à l'ouverture de la page.
  export function loadSystem() {
    invoke<boolean>('autostart_get').then((v) => (sys.autostart = v)).catch(() => {});
    invoke<[string | null, string, string]>('load_store').then(([, dir, def]) => (sys.store = { dir, def })).catch(() => {});
  }
  function setBg(v: string) {
    sys.bgErr = '';
    S.wall = v === 'wall';
    S.bgOn = v === 'image';
  }
  const setAutostart = (v: boolean) => { sys.autostart = v; invoke('autostart_set', { on: v }).catch(() => (sys.autostart = !v)); };
  async function pickBg() {
    sys.bgErr = '';
    try { const name = await invoke<string | null>('pick_image'); if (name) chooseBg(name); }
    catch (e) { sys.bgErr = tr(e === 'too_big' ? 'Image trop lourde (3 Mo max).' : 'Image illisible (PNG, JPEG, GIF ou WebP).'); }
  }
  const INTERVALS = [[10, '10 s'], [60, '1 min'], [300, '5 min'], [1800, '30 min']] as const;
  async function moveStore(dir: string | null) {
    sys.storeErr = '';
    try { sys.store.dir = await invoke<string>('set_store_dir', { dir }); } catch (e) { sys.storeErr = String(e); }
  }
  const chooseStore = async () => { const d = await invoke<string | null>('pick_dir'); if (d) moveStore(d); };
</script>

<script lang="ts">
  import { SlidingTabs } from '@kotbo/ui';
  import Icon from './Icon.svelte';
  import PrefToggle from './PrefToggle.svelte';
  import { versions } from './changelog';
  import { L } from './i18n.svelte';
  import { LANGS, NAMES } from './locales';

  const { onback, onnews }: { onback: () => void; onnews: (list: typeof versions) => void } = $props();
  const bgMode = $derived(S.wall ? 'wall' : S.bgOn ? 'image' : 'none');
</script>

    <div class="phead"><button class="pillbtn" onclick={() => onback()}>{tr('← Retour')}</button><h2>{tr('Préférences')}</h2></div>
<PrefToggle icon="ext" name={tr('Zone de notification')} hint={tr("Fermer la fenêtre la garde en arrière-plan, avec une icône près de l'horloge. Désactivé : fermer quitte l'application.")} checked={S.tray} onToggle={(v) => (S.tray = v)} label={tr("Garder l'application dans la zone de notification")} />
<PrefToggle icon="cross" name={tr('Arrêt d’urgence')} hint={tr('Pousser la souris dans un coin de l’écran arrête le clic ou la macro.')} checked={S.cfg.emergencyStop} onToggle={(v) => (S.cfg.emergencyStop = v)} label={tr('Arrêt d’urgence par les coins de l’écran')} />
<PrefToggle icon="clock" name={tr('Lancer au démarrage')} hint={tr("Ouvre l'application, réduite dans la barre des tâches, à l'ouverture de session Windows.")} checked={sys.autostart} onToggle={setAutostart} label={tr("Lancer l'application au démarrage de Windows")} />
<div class="prow">
  <div class="name ic"><Icon name="pen" size={16} />{tr('Thème')}</div>
  <SlidingTabs label={tr("Thème d'affichage")} stretch value={S.theme} onchange={(v) => (S.theme = v)}
    options={[{ value: 'auto', label: tr('Auto') }, { value: 'light', label: tr('Clair') }, { value: 'dark', label: tr('Sombre') }]} />
</div>
<div class="prow bgrow">
  <div>
    <div class="name ic"><Icon name="ext" size={16} />{tr('Arrière-plan')}</div>
    <div class="hint">{tr(bgMode === 'wall' ? 'Le fond d’écran de Windows apparaît derrière l’interface.' : 'Une image derrière l’interface (3 Mo max).')}</div>
    {#if sys.bgErr}<div class="err">{sys.bgErr}</div>{/if}
  </div>
  <SlidingTabs label={tr('Arrière-plan')} stretch value={bgMode} onchange={setBg}
    options={[{ value: 'none', label: tr('Aucun') }, { value: 'image', label: tr('Image') }, { value: 'wall', label: tr('Fond d’écran') }]} />
  {#if bgMode === 'image'}
    <div class="bggrid">
      {#each S.bgHistory as name, i (name)}
        <div class="bgitem">
          <button type="button" class="bgpick" aria-pressed={S.bg === name} aria-label={tr('Image {0}', i + 1)} onclick={() => (S.bg = name)}>
            <!-- shortcut: miniatures = images entières (20 × 3 Mo max) ; les réduire si la page devient lente -->
            {#await bgUrl(name) then url}<img src={url} alt="" loading="lazy" />{/await}
          </button>
          <button type="button" class="bgdel" aria-label={tr('Retirer l’image {0}', i + 1)} onclick={() => removeBg(name)}>×</button>
        </div>
      {/each}
      <button type="button" class="bgadd" onclick={pickBg} title={tr('{0} images gardées au plus : la plus ancienne sort.', BG_MAX)}>{tr('Choisir…')}</button>
    </div>
  {/if}
</div>
{#if bgMode === 'image' && S.bgHistory.length > 1}
  <PrefToggle name={tr('Diaporama')} hint={tr('Les images de l’historique défilent tant que la fenêtre est visible.')} checked={S.slide} onToggle={(v) => (S.slide = v)} label={tr('Diaporama')} />
  {#if S.slide}
    <div class="prow">
      <div class="name">{tr('Changer toutes les')}</div>
      <SlidingTabs label={tr('Changer toutes les')} stretch value={String(S.slideSec)} onchange={(v) => (S.slideSec = +v)}
        options={INTERVALS.map(([s, label]) => ({ value: String(s), label }))} />
    </div>
  {/if}
{/if}
{#if S.wall || (S.bgOn && S.bg)}
  <div class="prow">
    <div class="name">{tr('Assombrissement')}</div>
    <input class="bgrange" type="range" min="0" max="90" aria-label={tr('Assombrissement')} bind:value={S.bgDim} ondblclick={() => (S.bgDim = 55)} title={tr('Double-clic : valeur par défaut')} />
    <b class="tnum">{S.bgDim} %</b>
  </div>
{/if}
<div class="prow">
  <div class="name ic"><Icon name="code" size={16} />{tr('Langue')}</div>
  <!-- Une liste plutôt que des pastilles : six choix ne tiennent pas côte à côte. -->
  <select class="ainp" aria-label={tr("Langue de l'interface")} bind:value={L.pref}>
    <option value="auto">{tr('Auto')}</option>
    {#each LANGS as l (l)}<option value={l} lang={l}>{NAMES[l]}</option>{/each}
  </select>
</div>
<div class="prow">
  <div><div class="name ic"><Icon name="check" size={16} />{tr('Nouveautés')}</div></div>
  <button class="pillbtn" onclick={() => onnews(versions.slice(0, 3))}>{tr('Voir')}</button>
</div>
<div class="prow">
  <div><div class="name ic"><Icon name="code" size={16} />{tr('Documentation')}</div></div>
  <button class="pillbtn" onclick={() => invoke('open_docs')}>{tr('Ouvrir')}</button>
</div>
<div class="prow store">
  <div>
    <div class="name ic"><Icon name="grid" size={16} />{tr('Stockage des données')}</div>
    <div class="hint">{tr('Profils, macros et préférences sont enregistrés dans ce dossier.')}</div>
    <code class="path">{sys.store.dir}</code>
    {#if sys.storeErr}<div class="err">{sys.storeErr}</div>{/if}
  </div>
  <div class="sbtns">
    <button class="pillbtn" onclick={chooseStore}>{tr('Changer…')}</button>
    <button class="pillbtn" onclick={() => moveStore(null)} disabled={sys.store.dir === sys.store.def}>{tr('Par défaut')}</button>
  </div>
</div>
