<script lang="ts">
  import { Modal } from '@kotbo/ui';
  import { getVersion } from '@tauri-apps/api/app';
  import { versions } from './changelog';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount, untrack } from 'svelte';
  import { Tween } from 'svelte/motion';
  import { fly } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import icon from '../app-icon.svg';
  import { bgUrl } from './bg';
  import Bars from './Bars.svelte';
  import Unsaved from './Unsaved.svelte';
  import Wallpaper from './Wallpaper.svelte';
  import ImportDialog from './ImportDialog.svelte';
  import ClickPanel from './ClickPanel.svelte';
  import ClickTester from './ClickTester.svelte';
  import Icon from './Icon.svelte';
  import Keycap from './Keycap.svelte';
  import MacroPanel from './MacroPanel.svelte';
  import Mini from './Mini.svelte';
  import Preferences, { loadSystem } from './Preferences.svelte';
  import Profiles from './Profiles.svelte';
  import { S, ui, load, save, cur as current, fr, keyName, toggle, readout as label, rate as cps, totalMs as total, MOUSE, autoSwitch, stopRecording, onRecording } from './state.svelte';
  import { pin, goPin, endPick } from './pin.svelte';
  import { stats } from './tester.svelte';
  import { tr } from './i18n.svelte';

  const { file = null }: { file?: string | null } = $props();
  // svelte-ignore state_referenced_locally : lu une seule fois, au lancement
  const saved = load(file);
  const cfg = S.cfg;
  const cur = $derived(current());
  let prefs = $state(false);

  const shownBg = $derived(!S.wall && S.bgOn ? S.bg : '');
  $effect(() => {
    const el = document.documentElement;
    el.classList.toggle('hasbg', !!shownBg || S.wall);
    el.style.setProperty('--bg-dim', String(S.bgDim));
  });
  $effect(() => {
    const el = document.documentElement, name = shownBg;
    let stale = false;
    const set = (v: string) => { if (!stale) el.style.setProperty('--bg-img', v); };
    if (!name) set('none');
    // Décodée avant d'être posée : pas d'éclair vide entre deux images du diaporama.
    else bgUrl(name).then(async (url) => { const img = new Image(); img.src = url; await img.decode().catch(() => {}); set(`url("${url}")`); }, () => set('none'));
    return () => (stale = true);
  });
  $effect(() => { invoke('set_tray', { on: S.tray }); });
  // Maintenir la souris : le bouton surveillé est celui que le clic automatique envoie.
  $effect(() => { invoke('set_hold_mouse', { button: S.hold && S.holdBy === 'mouse' ? ['left', 'middle', 'right'].indexOf(cfg.button) : null }).catch(() => {}); });
  // Les classes .light/.dark sont celles que la lib Kotbo UI lit : sans elles, Windows en sombre + thème Clair = fond sombre, cartes claires.
  $effect(() => {
    const el = document.documentElement;
    if (S.theme === 'auto') delete el.dataset.theme; else el.dataset.theme = S.theme;
    const mq = matchMedia('(prefers-color-scheme: dark)');
    // En Auto, .dark suit Windows pour que les règles sombres de la lib (boutons tonal, segmented) s'appliquent aussi.
    const sync = () => {
      const dark = S.theme === 'dark' || (S.theme === 'auto' && mq.matches);
      el.classList.toggle('dark', dark);
      el.classList.toggle('light', !dark);
    };
    sync();
    mq.addEventListener('change', sync);
    return () => mq.removeEventListener('change', sync);
  });

  // Nouveautés : à la première ouverture d'une nouvelle version, on liste ce qui a changé depuis la dernière version vue.
  let news = $state<typeof versions>([]);
  let newsOpen = $state(false);
  // Chaque puce du changelog devient une carte : « Correction : » et « Site : » deviennent une pastille, le reste est une nouveauté.
  const tagOf = (it: string) => {
    const m = it.match(/^(Correction|Site) : (.*)$/);
    return m ? { k: m[1] === 'Site' ? 'site' : 'fix', label: m[1] === 'Site' ? 'Site' : 'Correction', text: m[2] } : { k: 'new', label: 'Nouveau', text: it };
  };
  const showNews = (list: typeof versions) => { news = list; newsOpen = list.length > 0; };
  getVersion().then((cur) => {
    if (cur === S.seen) return;
    const i = versions.findIndex((x: { v: string }) => x.v === S.seen);
    // Une première installation n'a rien « changé » ; un fichier de préférences sans version vient d'une ancienne version.
    if (Object.keys(saved).length) showNews(versions.slice(0, i < 0 ? 1 : Math.min(i, 5)));
    S.seen = cur;
  }).catch(() => {});
  loadSystem();
  $effect(save);

  // « Maintenir pour cliquer » : réglage du clic, et un par macro.
  const idOf = (name: string) => (name === 'clic' ? 'clic' : name.slice(2));
  const holdOf = (id: string) => (id === 'clic' ? S.hold && S.holdBy === 'key' : !!S.macros.find((m) => m.id === id)?.hold);
  const keyList = $derived<[string, string][]>([['clic', S.hk.clic], ...S.macros.filter((m) => m.key).map((m) => ['m:' + m.id, m.key] as [string, string])]);
  $effect(() => {
    // Pendant la capture, plus aucun raccourci global : sinon F1 (déjà liée) est avalée par le système avant d'arriver ici.
    const keys = ui.capturing ? [] : keyList;
    let t: ReturnType<typeof setTimeout>;
    // Au démarrage, la page peut appeler set_hotkeys avant que le Rust n'ait fini son setup (« state not managed ») : on réessaie.
    const send = (left: number) =>
      invoke('set_hotkeys', { keys }).then(() => (ui.hkErr = ''), (e) => {
        if (left && /not managed/.test(String(e))) t = setTimeout(() => send(left - 1), 300);
        else ui.hkErr = String(e);
      });
    send(10);
    return () => clearTimeout(t);
  });
  function onkey(e: KeyboardEvent) {
    // Alt+F4 quitte pour de bon, même si « garder en arrière-plan » est activé (comme Discord) ; le bouton × reste un simple masquage.
    if (!ui.capturing && e.altKey && e.code === 'F4') { invoke('tray_action', { action: 'quit' }); return; }
    if (!ui.capturing) return;
    e.preventDefault();
    if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
    if (e.code !== 'Escape') {
      const combo = [e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift', e.code].filter(Boolean).join('+');
      if (ui.capturing === 'clic') S.hk.clic = combo;
      else if (ui.capturing.startsWith('m:')) { const m = S.macros.find((x) => x.id === ui.capturing!.slice(2)); if (m) m.key = combo; }
      else { const a = cur?.steps[+ui.capturing.slice(2)]; if (a?.type === 'key') a.combo = combo; }
    }
    ui.capturing = null;
  }

  // Pendant la capture, un clic de souris dans la fenêtre devient la touche (action « touche » : tous les boutons ;
  // raccourci global : milieu et latéraux, captés par un hook souris côté Rust). Le clic est avalé pour ne rien déclencher d'autre.
  let swallow = false;
  function onmouse(e: PointerEvent) {
    const step = ui.capturing?.startsWith('s:');
    // Un raccourci global accepte le bouton du milieu et les boutons latéraux (1, 3, 4) ; gauche et droit restent à l'interface.
    if (!ui.capturing || (!step && ![1, 3, 4].includes(e.button))) return;
    e.preventDefault();
    e.stopPropagation();
    if (step) {
      const a = cur?.steps[+ui.capturing.slice(2)];
      if (a?.type === 'key') a.combo = [e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift', 'Mouse' + e.button].filter(Boolean).join('+');
    } else if (ui.capturing === 'clic') S.hk.clic = 'Mouse' + e.button;
    else { const m = S.macros.find((x) => x.id === ui.capturing!.slice(2)); if (m) m.key = 'Mouse' + e.button; }
    ui.capturing = null;
    swallow = true;
    setTimeout(() => (swallow = false), 400);
  }
  const noClick = (e: Event) => { if (swallow || ui.capturing?.startsWith('s:') || (ui.capturing && (e as MouseEvent).button > 0 && (e as MouseEvent).button !== 2)) { e.preventDefault(); e.stopPropagation(); } };


  const win = getCurrentWindow();

  // Diaporama : rien ne change tant que la fenêtre est cachée ; un choix à la main relance l'attente.
  $effect(() => {
    if (!S.slide || !shownBg || S.bgHistory.length < 2) return;
    const t = setInterval(async () => {
      if (document.hidden || !(await win.isVisible())) return;
      S.bg = S.bgHistory[(S.bgHistory.indexOf(S.bg) + 1) % S.bgHistory.length];
    }, S.slideSec * 1000);
    return () => clearInterval(t);
  });

  const totalMs = $derived(total());
  const rate = $derived(cps());
  const rateLabel = $derived(
    totalMs <= 0 ? tr('Intervalle nul : clics en continu')
      : rate >= 1 ? tr('{0} clics/s', fr(rate))
      : tr('1 clic toutes les {0}', readout));
  const st = $derived(stats());

  const TABS = ['clic', 'macro', 'test'];
  function go(t: typeof ui.tab) { ui.tab = t; prefs = false; }
  const target = $derived(ui.tab === 'macro' ? cur?.id : 'clic'); // ce que démarre le gros bouton

  // One button: shows the state of the update and does check → download → install → relaunch.
  type Update = import('@tauri-apps/plugin-updater').Update;
  let upd = $state<'checking' | 'uptodate' | 'available' | 'installing' | 'error'>('checking');
  let found = null as Update | null;
  let progress = $state(0);
  const pShown = new Tween(0, { duration: 260, easing: cubicOut }); // la barre glisse au lieu de sauter
  $effect(() => { pShown.target = progress; });

  async function check() {
    upd = 'checking';
    try {
      // Loaded lazily so the updater never delays the first paint.
      found = await (await import('@tauri-apps/plugin-updater')).check();
      upd = found ? 'available' : 'uptodate';
    } catch {
      upd = 'error';
    }
  }
  async function install() {
    if (!found) return;
    upd = 'installing';
    let total = 0, got = 0;
    try {
      await found.downloadAndInstall((e) => {
        if (e.event === 'Started') total = e.data.contentLength ?? 0;
        if (e.event === 'Progress') progress = total ? Math.round((got += e.data.chunkLength) / total * 100) : 0;
      });
      await (await import('@tauri-apps/plugin-process')).relaunch();
    } catch {
      upd = 'error';
    }
  }
  const updLabel = $derived({
    checking: tr('Vérification…'),
    uptodate: tr('À jour'),
    available: tr('Mettre à jour · v{0}', found?.version ?? ''),
    installing: progress >= 100 ? tr('Redémarrage…') : tr('Installation {0} %', progress),
    error: tr('Réessayer'),
  }[upd]);

  // Profil par application : en attente tant qu'on tourne, enregistre ou capture ; rien n'est retenté après un choix manuel.
  let pending: string | null = null;
  function follow() {
    if (!pending || ui.running || ui.recording || ui.capturing || pin.picking) return;
    const exe = pending;
    pending = null;
    autoSwitch(exe);
  }
  $effect(() => { ui.running; ui.recording; ui.capturing; pin.picking; untrack(follow); });
  const front = (exe: string | null) => { if (!exe) return; ui.fg = pending = exe; follow(); };

  onMount(() => {
    invoke<string | null>('foreground_app').then(front, () => {});
    // La fenêtre est déjà affichée par index.html ; la recherche de mise à jour attend que le premier rendu soit passé.
    const t = setTimeout(check, 1200);
    const subs = [
      listen<boolean>('running', (e) => { ui.running = e.payload; if (!e.payload) { ui.prog = null; ui.countdown = 0; } }),
      listen<number>('countdown', (e) => (ui.countdown = e.payload)),
      listen('emergency_stop', () => (ui.notice = tr('Arrêt d’urgence : la souris a été poussée dans un coin de l’écran.'))),
      listen<number>('color_timeout', (e) => (ui.notice = tr('Arrêté : la couleur attendue à l’action {0} n’est pas apparue à temps.', e.payload + 1))),
      listen<boolean>('recording', (e) => onRecording(e.payload)),
      listen<string>('foreground', (e) => front(e.payload)),
      listen<string>('hotkey', (e) => { const id = idOf(e.payload); if (!ui.capturing && !(holdOf(id) && ui.running)) toggle(id); }),
      listen<string>('hotkey_up', (e) => { const id = idOf(e.payload); if (holdOf(id) && ui.running && (ui.runningMacro ?? 'clic') === id) invoke('stop'); }),
      // Fenêtre au premier plan : un clic dans l'appli elle-même ne lance rien.
      listen<boolean>('mouse_hold', (e) => {
        if ((document.hasFocus() && ui.tab !== 'test') || ui.capturing) return;
        if (e.payload && !ui.running) toggle('clic');
        else if (!e.payload && ui.running && (ui.runningMacro ?? 'clic') === 'clic') invoke('stop');
      }),
      listen<[number, number]>('picked', (e) => endPick(e.payload)),
      listen<[number, number]>('step', (e) => (ui.prog = e.payload)),
    ];
    return () => { clearTimeout(t); subs.forEach((s) => s.then((off) => off())); };
  });
</script>

<svelte:window onkeydown={onkey} onpointerdowncapture={onmouse} onclickcapture={noClick} onauxclickcapture={noClick} oncontextmenucapture={noClick} onpointerdown={(e) => {
  const t = e.target as Element;
  if (ui.menu && !t.closest('.hkwrap')) ui.menu = false;
  if (ui.pmenu && !t.closest('.pfwrap')) ui.pmenu = false;
  if (ui.amenu && !t.closest('.addwrap')) ui.amenu = false;
}} />

{#if S.wall}<Wallpaper />{/if}

{#if pin.pinned}
<Mini />
{:else}
<div class="shell">
  <header class="top" data-tauri-drag-region>
    <img src={icon} alt="" />
    <h1>Auto Clicker</h1>
    <div class="tabs" class:off={prefs} role="tablist" aria-label="Sections" style="--i:{['clic', 'macro', 'test'].indexOf(ui.tab)}">
      <i class="thumb"></i>
      <button role="tab" aria-selected={!prefs && ui.tab === 'clic'} onclick={() => go('clic')}>{tr('Clic')}</button>
      <button role="tab" aria-selected={!prefs && ui.tab === 'macro'} onclick={() => go('macro')}>Macro</button>
      <button role="tab" aria-selected={!prefs && ui.tab === 'test'} onclick={() => go('test')}>{tr('Testeur')}</button>
    </div>
    <div class="grow" data-tauri-drag-region></div>
    <Profiles />
    <button class="upd" aria-pressed={prefs} onclick={() => { ui.pmenu = false; prefs = !prefs; }}>{tr('Préférences')}</button>
    <button class="upd updbtn" class:avail={upd === 'available'} class:err={upd === 'error'} title={upd === 'error' ? tr('Mise à jour indisponible') : undefined} onclick={upd === 'available' ? install : check}
      disabled={upd === 'checking' || upd === 'installing'}>
      {#if upd === 'installing'}<span class="ufill" style="width:{pShown.current}%"></span>{/if}
      {#key upd}
        <span class="ulab" in:fly={{ y: 7, duration: 240, easing: cubicOut }}>
          {#if upd === 'checking'}<i class="spin"></i>
          {:else if upd === 'uptodate'}<Icon name="check" size={12} />
          {:else if upd === 'available'}<svg class="ico dl" width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.5v8M4.5 7.5L8 11l3.5-3.5M3 13.5h10" /></svg>{/if}
          {updLabel}
        </span>
      {/key}
    </button>
    <button class="ibtn pinbtn" class:going={pin.pinning} aria-label={tr('Épingler')} title={tr('Épingler en petit, par-dessus les autres fenêtres')} onclick={goPin}><Icon name="tack" size={16} /></button>
    <div class="win">
      <button aria-label={tr('Réduire')} onclick={() => win.minimize()}>
        <svg viewBox="0 0 12 12"><path d="M2 6h8" /></svg>
      </button>
      <button class="close" aria-label={tr('Fermer')} onclick={async () => { if (ui.recording) await stopRecording(); win.close(); }}>
        <svg viewBox="0 0 12 12"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg>
      </button>
    </div>
  </header>

  {#if prefs}
  <main class="page prefspage" in:fly={{ y: 16, duration: 300, easing: cubicOut }} out:fly={{ y: 10, duration: 200, easing: cubicOut }}>
    <div class="pcol">
      <Preferences onback={() => (prefs = false)} onnews={showNews} />
    </div>
  </main>
  {/if}
  <div class="viewport" inert={prefs}><div class="track" style="--i:{TABS.indexOf(ui.tab)}">
  <main class="page clic" inert={ui.tab !== 'clic'}>
      <ClickPanel />
  </main>
  <main class="page rail" inert={ui.tab !== 'macro'}>
      <MacroPanel />
  </main>
  <main class="page" inert={ui.tab !== 'test'}>
      <ClickTester />
  </main>
  </div></div>

  <Bars />

  <footer class="dock" inert={prefs}>
    <span class="sum tnum">
      {#if ui.tab === 'macro' && cur}{cur.name} · {tr(cur.steps.length > 1 ? '{0} actions' : '{0} action', cur.steps.length)}
      {:else if ui.tab === 'test'}{tr('Cible {0} clics/s · mesuré {1} clics/s', rate ? fr(rate) : '–', st ? fr(st.cps) : '–')}
      {:else}<b>{tr(MOUSE[['left', 'middle', 'right'].indexOf(cfg.button)])}</b> · {rateLabel}<br>{cfg.intervalJitter ? tr('variation ± {0} %', cfg.intervalJitter) : tr('intervalle régulier')} · {cfg.fixed ? `X ${cfg.x} · Y ${cfg.y}` : tr('sous le curseur')}{/if}
    </span>
    <Unsaved />
    <div class="hkwrap">
      <button class="go" class:stop={ui.running} onclick={() => toggle(target)} disabled={ui.recording}>
        {tr(ui.running ? 'Arrêter' : 'Démarrer')} <kbd>{keyName(ui.tab === 'macro' && cur ? cur.key : S.hk.clic)}</kbd>
        {#if ui.tab !== 'macro'}
          <span class="chev" role="button" tabindex="0" aria-label={tr('Touche du clic')} title={ui.menu ? undefined : tr('Changer la touche de démarrage')} aria-expanded={ui.menu}
            onclick={(e) => { e.stopPropagation(); ui.menu = !ui.menu; }} onkeydown={(e) => e.key === 'Enter' && (e.stopPropagation(), (ui.menu = !ui.menu))}>
            <svg viewBox="0 0 12 12"><path d="M2.5 7.5L6 4l3.5 3.5" /></svg>
          </span>
        {/if}
      </button>
      {#if ui.menu && ui.tab !== 'macro'}
        <div class="hkmenu" transition:fly={{ y: 6, duration: 220, easing: cubicOut }}>
          {#if ui.hkErr}<div class="hint">{ui.hkErr}</div>{/if}
          <div class="hkrow"><span>{tr('Touche')}</span><Keycap id="clic" key={S.hk.clic} /></div>
        </div>
      {/if}
    </div>
  </footer>
</div>
{/if}

<ImportDialog />

<Modal bind:open={newsOpen} title={tr("Nouveautés")} size="md">
  {#each news as n (n.v)}
    <section class="news">
      <h3>{tr('Version {0}', n.v)}<small>{n.date}</small></h3>
      <ul>{#each n.items as it}{@const t = tagOf(it)}<li><span class="tag {t.k}">{tr(t.label)}</span><span>{t.text}</span></li>{/each}</ul>
    </section>
  {/each}
</Modal>
