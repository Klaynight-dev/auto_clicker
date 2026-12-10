<script lang="ts">
  import Segmented from './Segmented.svelte';
  import Icon from './Icon.svelte';
  import { SectionCard, ToggleSwitch, FormInput, Button, Modal } from '@kotbo/ui';
  import { getVersion } from '@tauri-apps/api/app';
  import { versions } from './changelog';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';
  import { Tween } from 'svelte/motion';
  import { fly, slide } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import icon from '../app-icon.svg';

  let cfg = $state({
    hours: 0, mins: 0, secs: 0, millis: 133,
    button: 'left', double: false,
    repeat: null as number | null,
    fixed: false, x: 0, y: 0,
    intervalJitter: 20, posJitter: 2, pauses: true,
  });
  let running = $state(false);

  // Macros : chacune a sa touche et sa liste d'actions (clic, attente, texte, touche, application).
  type Act =
    | { type: 'click'; x: number; y: number; button: string }
    | { type: 'wait'; ms: number }
    | { type: 'text'; text: string; enter: boolean }
    | { type: 'key'; combo: string }
    | { type: 'launch'; path: string };
  type Macro = { id: string; name: string; key: string; mode: 'once' | 'loop' | 'n'; n: number; steps: Act[] };
  const uid = () => Math.random().toString(36).slice(2, 8);
  // Anciennes étapes {x, y, button, delay} → un clic suivi d'une attente.
  const legacy = (steps: any[] = []): Act[] =>
    steps.flatMap((s) => ('type' in s ? [s] : [{ type: 'click', x: s.x, y: s.y, button: s.button } as Act, { type: 'wait', ms: s.delay } as Act]));
  const newMacro = (name: string, key = '', steps: Act[] = []): Macro => ({ id: uid(), name, key, mode: 'once', n: 5, steps });

  const saved = JSON.parse(localStorage.getItem('ac') ?? '{}');
  const first: Macro[] = saved.macros ?? [newMacro('Macro 1', saved.hk?.macro ?? '', legacy(saved.steps))];
  let macros = $state<Macro[]>(first);
  let sel = $state<string>(saved.sel ?? first[0].id);
  const cur = $derived(macros.find((m) => m.id === sel) ?? macros[0]);
  let hk = $state<{ clic: string }>({ clic: saved.hk?.clic ?? 'F1' });
  let capturing = $state<string | null>(null); // 'clic' | 'm:<id>' (touche d'une macro) | 's:<n>' (action « touche » de la macro courante)
  let hkErr = $state('');
  let arming = $state(0); // secondes restantes avant la capture d'un point
  let picking = $state<'click' | 'timer' | null>(null); // capture d'un point : la fenêtre se réduit comme en mode épinglé
  let corner = $state<string>(saved.corner ?? 'br');
  let pinned = $state(false);
  let menu = $state(false); // popover de la touche du clic
  let amenu = $state(false); // menu « Ajouter une action »
  let runningMacro = $state<string | null>(null);
  let prog = $state<[number, number] | null>(null); // [index d'action, tour] de la macro en cours

  // Profils : un réglage complet (clic + macros) sauvegardé sous un nom.
  type Profile = { name: string; cfg: typeof cfg; macros: Macro[] };
  let profiles = $state<Profile[]>(
    (saved.profiles ?? []).map((p: any) => (p.macros ? p : { name: p.name, cfg: p.cfg, macros: [newMacro('Macro 1', '', legacy(p.steps))] })),
  );
  let active = $state<string | null>(saved.active ?? null);
  let pmenu = $state(false);
  let pname = $state('');
  // Préférences : fermer la fenêtre la garde-t-elle dans la zone de notification (icône + menu), ou quitte-t-elle l'appli ?
  let tray = $state<boolean>(saved.tray ?? true);
  let prefs = $state(false);
  $effect(() => { invoke('set_tray', { on: tray }); });
  // Thème : Auto suit Windows ; Clair/Sombre forcent la palette (data-theme, lu par app.css).
  let theme = $state<'auto' | 'light' | 'dark'>(saved.theme ?? 'auto');
  $effect(() => { if (theme === 'auto') delete document.documentElement.dataset.theme; else document.documentElement.dataset.theme = theme; });
  // Lancement avec Windows : la source de vérité est le système, pas le fichier de préférences.
  // Nouveautés : à la première ouverture d'une nouvelle version, on liste ce qui a changé depuis la dernière version vue.
  let seen = $state<string | undefined>(saved.seen);
  let news = $state<typeof versions>([]);
  let newsOpen = $state(false);
  const showNews = (list: typeof versions) => { news = list; newsOpen = list.length > 0; };
  getVersion().then((cur) => {
    if (cur === seen) return;
    const i = versions.findIndex((x: { v: string }) => x.v === seen);
    // Une première installation n'a rien « changé » ; un fichier de préférences sans version vient d'une ancienne version.
    if (Object.keys(saved).length) showNews(versions.slice(0, i < 0 ? 1 : Math.min(i, 5)));
    seen = cur;
  }).catch(() => {});
  let autostart = $state(false);
  invoke<boolean>('autostart_get').then((v) => (autostart = v)).catch(() => {});
  const setAutostart = (v: boolean) => { autostart = v; invoke('autostart_set', { on: v }).catch(() => (autostart = !v)); };
  $effect(() => {
    const json = JSON.stringify({ macros, sel, hk, corner, profiles, active, tray, theme, seen });
    localStorage.setItem('ac', json); // copie de secours si le fichier est inaccessible
    invoke('save_store', { data: json }).catch(() => {});
  });
  // Où sont rangés profils, macros et préférences (fichier JSON).
  let store = $state({ dir: '', def: '' });
  let storeErr = $state('');
  invoke<[string | null, string, string]>('load_store').then(([, dir, def]) => (store = { dir, def })).catch(() => {});
  async function moveStore(dir: string | null) {
    storeErr = '';
    try { store.dir = await invoke<string>('set_store_dir', { dir }); } catch (e) { storeErr = String(e); }
  }
  const chooseStore = async () => { const d = await invoke<string | null>('pick_dir'); if (d) moveStore(d); };
  const snap = (name: string): Profile => ({ name, cfg: $state.snapshot(cfg), macros: $state.snapshot(macros) as Macro[] });
  function saveProfile(name = pname.trim()) {
    if (!name) return;
    const i = profiles.findIndex((p) => p.name === name);
    if (i >= 0) profiles[i] = snap(name); else profiles.push(snap(name));
    active = name;
    pname = '';
  }
  function loadProfile(p: Profile) {
    Object.assign(cfg, structuredClone($state.snapshot(p.cfg)));
    macros = structuredClone($state.snapshot(p.macros)) as Macro[];
    sel = macros[0]?.id ?? '';
    active = p.name;
    pmenu = false;
  }
  function deleteProfile(name: string) {
    profiles = profiles.filter((p) => p.name !== name);
    if (active === name) active = null;
  }
  const msOf = (c: typeof cfg) => ((c.hours * 60 + c.mins) * 60 + c.secs) * 1000 + c.millis;
  const profSub = (p: Profile) => {
    const ms = msOf(p.cfg), r = ms > 0 ? (p.cfg.double ? 2000 : 1000) / ms : 0;
    return `${r >= 1 ? fr(r) + ' clics/s' : ms + ' ms'} · ${p.macros.length} macro${p.macros.length > 1 ? 's' : ''}`;
  };
  const ORDER = ['tr', 'br', 'bl', 'tl'];
  const nextCorner = $derived(ORDER[(ORDER.indexOf(corner) + 1) % 4] as 'tr' | 'br' | 'bl' | 'tl');
  const setPin = (on: boolean, c = corner) => {
    corner = c;
    pinned = on;
    menu = false;
    invoke('pin', { on, corner: c });
  };

  const fr = (n: number) => String(+n.toFixed(1)).replace('.', ',');
  const repeatOf = (m: Macro) => (m.mode === 'once' ? 1 : m.mode === 'loop' ? null : Math.max(1, m.n || 1));
  // Une seule exécution à la fois : « clic » ou l'id d'une macro.
  const toggle = (target: string = 'clic') => {
    if (running) return invoke('stop');
    prog = null;
    if (target === 'clic') {
      runningMacro = null;
      return invoke('start', { cfg: { ...$state.snapshot(cfg), steps: [] } });
    }
    const m = macros.find((x) => x.id === target);
    if (!m?.steps.length) return;
    runningMacro = m.id;
    return invoke('start', { cfg: { ...$state.snapshot(cfg), repeat: repeatOf(m), steps: $state.snapshot(m.steps) } });
  };
  const MOUSE = ['Clic gauche', 'Clic milieu', 'Clic droit', 'Souris 4', 'Souris 5']; // numéros de `button` des événements souris
  const keyName = (k: string) =>
    k ? k.split('+').map((t) => (/^Mouse\d$/.test(t) ? MOUSE[+t[5]] : t.replace(/Key|Digit/, '').replace(/^(ctrl|alt|shift)$/, (m) => m[0].toUpperCase() + m.slice(1)))).join('+') : '—';
  const keyList = $derived<[string, string][]>([['clic', hk.clic], ...macros.filter((m) => m.key).map((m) => ['m:' + m.id, m.key] as [string, string])]);
  $effect(() => {
    invoke('set_hotkeys', { keys: keyList }).then(() => (hkErr = ''), (e) => (hkErr = String(e)));
  });
  function onkey(e: KeyboardEvent) {
    // Alt+F4 quitte pour de bon, même si « garder en arrière-plan » est activé (comme Discord) ; le bouton × reste un simple masquage.
    if (!capturing && e.altKey && e.code === 'F4') { invoke('tray_action', { action: 'quit' }); return; }
    if (!capturing) return;
    e.preventDefault();
    if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
    if (e.code !== 'Escape') {
      const combo = [e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift', e.code].filter(Boolean).join('+');
      if (capturing === 'clic') hk.clic = combo;
      else if (capturing.startsWith('m:')) { const m = macros.find((x) => x.id === capturing!.slice(2)); if (m) m.key = combo; }
      else { const a = cur?.steps[+capturing.slice(2)]; if (a?.type === 'key') a.combo = combo; }
    }
    capturing = null;
  }

  // Pendant la capture d'une action « touche », un clic de souris dans la fenêtre devient la touche
  // (les raccourcis globaux, eux, ne gèrent pas la souris). Le clic est avalé pour ne rien déclencher d'autre.
  let swallow = false;
  function onmouse(e: PointerEvent) {
    if (!capturing?.startsWith('s:')) return;
    e.preventDefault();
    e.stopPropagation();
    const a = cur?.steps[+capturing.slice(2)];
    if (a?.type === 'key') a.combo = [e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift', 'Mouse' + e.button].filter(Boolean).join('+');
    capturing = null;
    swallow = true;
    setTimeout(() => (swallow = false), 400);
  }
  const noClick = (e: Event) => { if (swallow || capturing?.startsWith('s:')) { e.preventDefault(); e.stopPropagation(); } };

  // Ajout d'une action. « click » avale le prochain clic (l'appli visée ne le reçoit pas), « timer » lit le curseur après 3 s.
  const ACTS = {
    click: { icon: 'pin', label: 'Clic' },
    wait: { icon: 'clock', label: 'Attente' },
    text: { icon: 'pen', label: 'Texte' },
    key: { icon: 'code', label: 'Touche' },
    launch: { icon: 'grid', label: 'Application' },
  } as const;
  const BLANK = {
    wait: { type: 'wait', ms: 250 }, text: { type: 'text', text: '', enter: false },
    key: { type: 'key', combo: '' }, launch: { type: 'launch', path: '' },
  } as const;
  function addAct(t: 'click' | 'timer' | keyof typeof BLANK) {
    amenu = false;
    if (t === 'click' || t === 'timer') return addStep(t);
    cur?.steps.push(structuredClone(BLANK[t]) as Act);
  }
  let timer: ReturnType<typeof setInterval>;
  function addStep(mode: 'click' | 'timer') {
    picking = mode;
    setPin(true);
    if (mode === 'click') return invoke('pick_click');
    arming = 3;
    timer = setInterval(async () => {
      if (--arming > 0) return;
      endPick(await invoke<[number, number] | null>('cursor'));
    }, 1000);
  }
  function endPick(p?: [number, number] | null) {
    clearInterval(timer);
    invoke('cancel_pick');
    if (p) cur?.steps.push({ type: 'click', x: p[0], y: p[1], button: 'left' });
    picking = null;
    setPin(false);
  }
  // « Lancer une application » : fenêtre de fichiers native, ou liste des programmes du menu Démarrer.
  let apps = $state<[string, string][] | null>(null);
  let appFor = $state<Act | null>(null); // l'action qui attend un choix
  let appQuery = $state('');
  const shownApps = $derived((apps ?? []).filter(([n]) => n.toLowerCase().includes(appQuery.trim().toLowerCase())));
  async function browse(a: Act) {
    const p = await invoke<string | null>('pick_app');
    if (p && a.type === 'launch') a.path = p;
  }
  async function openApps(a: Act) {
    appFor = a;
    appQuery = '';
    apps ??= await invoke<[string, string][]>('list_apps');
  }
  function chooseApp(path: string) {
    if (appFor?.type === 'launch') appFor.path = path;
    appFor = null;
  }
  function addMacro() {
    const m = newMacro(`Macro ${macros.length + 1}`);
    macros.push(m);
    sel = m.id;
  }
  function removeMacro(id: string) {
    if (macros.length < 2) return;
    macros = macros.filter((m) => m.id !== id);
    if (sel === id) sel = macros[0].id;
  }
  // Fenêtre réduite : un appui prolongé avec un léger mouvement la déplace, même depuis un bouton.
  let grab: [number, number] | null = null;
  const dragMove = (e: PointerEvent) => {
    if (grab && e.buttons && Math.hypot(e.clientX - grab[0], e.clientY - grab[1]) > 4) { grab = null; win.startDragging(); }
  };

  // Préréglages : un choix rapide ; « Modifier » ouvre les valeurs détaillées.
  const SPEEDS = [['400', 'Lent'], ['133', 'Normal'], ['74', 'Rapide'], ['40', 'Turbo']] as const;
  const STYLES = { none: [0, 0, false], light: [10, 1, true], natural: [20, 2, true], strong: [40, 6, true] } as const;
  let editInt = $state(false), editHum = $state(false), editPos = $state(false);
  const speed = $derived(!editInt && SPEEDS.some(([v]) => +v === totalMs) ? String(totalMs) : 'custom');
  const style = $derived(!editHum && Object.entries(STYLES).find(([, v]) => v[0] === cfg.intervalJitter && v[1] === cfg.posJitter && v[2] === cfg.pauses)?.[0] || 'custom');
  function setSpeed(v: string) {
    if (running) return;
    editInt = v === 'custom';
    if (!editInt) Object.assign(cfg, { hours: 0, mins: 0, secs: 0, millis: +v });
  }
  function setStyle(v: string) {
    if (running) return;
    editHum = v === 'custom';
    if (!editHum) [cfg.intervalJitter, cfg.posJitter, cfg.pauses] = STYLES[v as keyof typeof STYLES];
  }
  // Ce que le réglage change concrètement, avec les chiffres de l'intervalle choisi.
  const humanNote = $derived.by(() => {
    const j = cfg.intervalJitter / 100, ms = (v: number) => `${Math.round(v)} ms`;
    if (!cfg.intervalJitter && !cfg.posJitter) return `Aucune variation : chaque clic tombe pile toutes les ${readout}.`;
    return [
      cfg.intervalJitter ? `Chaque clic arrive après ${ms(totalMs * (1 - j))} à ${ms(totalMs * (1 + j))} au lieu de ${readout} fixes.` : '',
      cfg.fixed && cfg.posJitter ? `Le point visé bouge d'environ ± ${cfg.posJitter} px.` : '',
      cfg.pauses && totalMs >= 200 ? 'De courtes pauses se glissent de temps en temps.' : '',
    ].filter(Boolean).join(' ');
  });
  // Fermer le réglage précis : on retombe sur le préréglage le plus proche des valeurs saisies.
  function closeSpeed() {
    const near = SPEEDS.reduce((a, b) => (Math.abs(+b[0] - totalMs) < Math.abs(+a[0] - totalMs) ? b : a));
    setSpeed(near[0]);
  }
  function closeStyle() {
    const near = Object.entries(STYLES).reduce((a, b) => (Math.abs(b[1][0] - cfg.intervalJitter) < Math.abs(a[1][0] - cfg.intervalJitter) ? b : a));
    setStyle(near[0]);
  }
  async function pick() {
    const p = await invoke<[number, number] | null>('cursor');
    if (p) [cfg.x, cfg.y, cfg.fixed] = [p[0], p[1], true];
  }
  const dot = $derived({
    x: Math.min(100, Math.max(0, (cfg.x / (screen.width * devicePixelRatio)) * 100)),
    y: Math.min(100, Math.max(0, (cfg.y / (screen.height * devicePixelRatio)) * 100)),
  });

  const win = getCurrentWindow();

  // Lecture de l'intervalle total : le chiffre que l'utilisateur veut vraiment voir.
  const totalMs = $derived(((cfg.hours * 60 + cfg.mins) * 60 + cfg.secs) * 1000 + cfg.millis);
  const readout = $derived.by(() => {
    const ms = totalMs;
    if (ms < 1000) return `${ms} ms`;
    const s = ms / 1000;
    if (s < 60) return `${+s.toFixed(2)} s`;
    const [h, m, sec] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60), Math.round(s % 60)];
    return [h && `${h} h`, m && `${m} min`, sec && `${sec} s`].filter(Boolean).join(' ');
  });
  const rate = $derived(totalMs > 0 ? (cfg.double ? 2000 : 1000) / totalMs : 0);
  const rateLabel = $derived(
    totalMs <= 0 ? 'Intervalle nul : clics en continu'
      : rate >= 1 ? `${fr(rate)} clics/s`
      : `1 clic toutes les ${readout}`);

  // Le chiffre glisse vers sa nouvelle valeur au lieu de sauter.
  const shown = new Tween(0, { duration: 220, easing: cubicOut });
  $effect(() => { shown.target = rate; });
  const heroNum = $derived(totalMs <= 0 ? '∞' : rate >= 1 ? fr(shown.current) : readout);
  const heroUnit = $derived(totalMs <= 0 ? 'clics en continu' : rate >= 1 ? 'clics par seconde' : 'entre deux clics');

  let tab = $state<'clic' | 'macro' | 'test'>('clic');
  const target = $derived(tab === 'macro' ? cur?.id : 'clic'); // ce que démarre le gros bouton
  const runName = $derived(macros.find((m) => m.id === runningMacro)?.name);

  // ── Testeur : capte chaque clic reçu (manuel ou automatique) et trace la courbe des intervalles ──
  const MAX = 60, GAP = 5000, W = 300, H = 100;
  let last = 0;
  let intervals = $state<number[]>([]);
  let clicks = $state(0);
  let ripples = $state<{ id: number; x: number; y: number }[]>([]);
  let rid = 0;

  function hit(e: PointerEvent) {
    const now = performance.now();
    if (last) intervals = now - last > GAP ? [] : [...intervals, now - last].slice(-MAX); // pause longue = nouvelle série
    last = now;
    clicks++;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    // Capped: at ~1000 clicks/s unbounded ripples make the webview itself lag and skew the measurement.
    ripples = [...ripples, { id: rid++, x: e.clientX - r.left, y: e.clientY - r.top }].slice(-12);
  }
  const reset = () => { intervals = []; clicks = 0; last = 0; };

  const st = $derived.by(() => {
    const a = intervals;
    if (!a.length) return null;
    const mean = a.reduce((t, v) => t + v, 0) / a.length;
    const sd = Math.sqrt(a.reduce((t, v) => t + (v - mean) ** 2, 0) / a.length);
    return { mean, sd, min: Math.min(...a), max: Math.max(...a), cps: 1000 / mean };
  });
  const curve = $derived.by(() => {
    const a = intervals;
    if (a.length < 2 || !st) return null;
    const top = Math.max(...a) * 1.2;
    const pts = a.map((v, i) => [((MAX - a.length + i) / (MAX - 1)) * W, H - (v / top) * H]);
    let d = `M${pts[0][0]},${pts[0][1]}`;
    for (let i = 1; i < pts.length; i++) {
      const [x0, y0] = pts[i - 1], [x1, y1] = pts[i], mx = (x0 + x1) / 2;
      d += ` C${mx},${y0} ${mx},${y1} ${x1},${y1}`;
    }
    const end = pts[pts.length - 1];
    return { d, area: `${d} L${end[0]},${H} L${pts[0][0]},${H} Z`, mean: H - (st.mean / top) * H, top, end };
  });

  // One button: shows the state of the update and does check → download → install → relaunch.
  type Update = import('@tauri-apps/plugin-updater').Update;
  let upd = $state<'checking' | 'uptodate' | 'available' | 'installing' | 'error'>('checking');
  let found = null as Update | null;
  let progress = $state(0);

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
    checking: 'Vérification…',
    uptodate: 'À jour',
    available: `Mettre à jour · v${found?.version ?? ''}`,
    installing: `Installation ${progress} %`,
    error: 'Mise à jour indisponible · réessayer',
  }[upd]);

  onMount(() => {
    // La fenêtre est déjà affichée par index.html ; la recherche de mise à jour attend que le premier rendu soit passé.
    const t = setTimeout(check, 1200);
    const subs = [
      listen<boolean>('running', (e) => { running = e.payload; if (!e.payload) prog = null; }),
      listen<string>('hotkey', (e) => !capturing && toggle(e.payload === 'clic' ? 'clic' : e.payload.slice(2))),
      listen<[number, number]>('picked', (e) => endPick(e.payload)),
      listen<[number, number]>('step', (e) => (prog = e.payload)),
    ];
    return () => { clearTimeout(t); subs.forEach((s) => s.then((off) => off())); };
  });
</script>

<svelte:window onkeydown={onkey} onpointerdowncapture={onmouse} onclickcapture={noClick} onauxclickcapture={noClick} oncontextmenucapture={noClick} onpointerdown={(e) => {
  const t = e.target as Element;
  if (menu && !t.closest('.hkwrap')) menu = false;
  if (pmenu && !t.closest('.pfwrap')) pmenu = false;
  if (amenu && !t.closest('.addwrap')) amenu = false;
}} />

{#snippet keycap(id: string, key: string)}
  <button class="keycap" class:on={capturing === id} onclick={() => (capturing = id)} disabled={running}>
    {capturing === id ? (id.startsWith('s:') ? 'Touche ou clic…' : 'Appuyez sur une touche…') : keyName(key)}
  </button>
{/snippet}

{#if pinned}
<div class="mini">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <header data-tauri-drag-region onpointerdown={(e) => (grab = [e.clientX, e.clientY])} onpointermove={dragMove} onpointerup={() => (grab = null)}>
    <b>{picking ? 'Ajouter un point' : tab === 'macro' ? (runName ?? cur?.name) : 'Auto Clicker'}</b>
    {#if !picking}
      <button class="ibtn" aria-label="Déplacer dans le coin suivant" title="Déplacer dans le coin suivant" onclick={() => setPin(true, nextCorner)}><Icon name={nextCorner} size={15} /></button>
      <button class="ibtn" aria-label="Agrandir la fenêtre" title="Agrandir la fenêtre" onclick={() => setPin(false)}><Icon name="ext" size={15} /></button>
    {/if}
  </header>
  {#if picking}
    <p class="pickmsg">
      {picking === 'click' ? "Cliquez à l'endroit voulu. Ce clic est bloqué : la fenêtre visée ne le reçoit pas." : `Placez le curseur sur le point… ${arming}`}
    </p>
    <Button variant="secondary" onclick={() => endPick()}>Annuler</Button>
  {:else}
    {#if tab === 'macro' && cur}
      <div class="mprog">
        {#if running && runningMacro && prog}
          <div><span>Action {prog[0] + 1} sur {cur.steps.length} · {ACTS[cur.steps[prog[0]]?.type ?? 'wait'].label}</span>{#if cur.mode !== 'once'}<span class="tnum">tour {prog[1]}{cur.mode === 'n' ? '/' + cur.n : ''}</span>{/if}</div>
          <i class="bar"><b style="width:{((prog[0] + 1) / cur.steps.length) * 100}%"></b></i>
        {:else}
          <div><span>{cur.steps.length} action{cur.steps.length > 1 ? 's' : ''}</span><span>Touche {keyName(cur.key)}</span></div>
        {/if}
      </div>
    {:else}
      <div class="units">
        <FormInput type="number" label="Secondes" bind:value={cfg.secs} disabled={running} />
        <FormInput type="number" label="Millisecondes" bind:value={cfg.millis} disabled={running} />
      </div>
    {/if}
    <button class="go" class:stop={running} onclick={() => toggle(target)}>
      <span class="halo"></span>
      {running ? 'Arrêter' : 'Démarrer'} <kbd>{keyName(tab === 'macro' && cur ? cur.key : hk.clic)}</kbd>
    </button>
  {/if}
</div>
{:else}
<div class="shell">
  <header class="top" data-tauri-drag-region>
    <img src={icon} alt="" />
    <h1>Auto Clicker</h1>
    <div class="tabs" role="tablist" aria-label="Sections" style="--i:{['clic', 'macro', 'test'].indexOf(tab)}">
      <i class="thumb"></i>
      <button role="tab" aria-selected={tab === 'clic'} onclick={() => { tab = 'clic'; prefs = false; }}>Clic</button>
      <button role="tab" aria-selected={tab === 'macro'} onclick={() => { tab = 'macro'; prefs = false; }}>Macro</button>
      <button role="tab" aria-selected={tab === 'test'} onclick={() => { tab = 'test'; prefs = false; }}>Testeur</button>
    </div>
    <div class="grow" data-tauri-drag-region></div>
    <div class="pfwrap">
      <button class="upd" class:avail={!!active} aria-expanded={pmenu} title="Profils de réglages" onclick={() => (pmenu = !pmenu)}>
        {active ?? 'Profils'}
      </button>
      {#if pmenu}
        <div class="pfmenu" transition:fly={{ y: -6, duration: 150, easing: cubicOut }}>
          <div class="hint">Un profil garde tes réglages de clic et tes macros.</div>
          {#each profiles as p (p.name)}
            <div class="pfrow" class:on={active === p.name}>
              <span class="pfchk">{#if active === p.name}<Icon name="check" size={15} />{/if}</span>
              <button class="pfname" onclick={() => loadProfile(p)} disabled={running}>
                <span>{p.name}</span><small>{profSub(p)}</small>
              </button>
              {#if active === p.name}
                <button class="ghost" title="Mettre à jour avec les réglages actuels" onclick={() => saveProfile(p.name)} disabled={running}>Mettre à jour</button>
              {/if}
              <button class="ibtn" aria-label="Supprimer le profil {p.name}" onclick={() => deleteProfile(p.name)}><Icon name="cross" size={13} /></button>
            </div>
          {/each}
          <form class="pfnew" onsubmit={(e) => { e.preventDefault(); saveProfile(); }}>
            <input placeholder="Nouveau profil" aria-label="Nom du profil" maxlength="30" bind:value={pname} />
            <Button variant="secondary" type="submit" disabled={!pname.trim()}>Enregistrer</Button>
          </form>
        </div>
      {/if}
    </div>
    <button class="upd" aria-haspopup="dialog" onclick={() => { pmenu = false; prefs = true; }}>Préférences</button>
    <button class="upd" aria-label="Épingler" title="Épingler en petit, par-dessus les autres fenêtres" onclick={() => setPin(true)}>Épingler</button>
    <button class="upd" class:avail={upd === 'available'} onclick={upd === 'available' ? install : check}
      disabled={upd === 'checking' || upd === 'installing'}>{updLabel}</button>
    <div class="win">
      <button aria-label="Réduire" onclick={() => win.minimize()}>
        <svg viewBox="0 0 12 12"><path d="M2 6h8" /></svg>
      </button>
      <button class="close" aria-label="Fermer" onclick={() => win.close()}>
        <svg viewBox="0 0 12 12"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg>
      </button>
    </div>
  </header>

  {#if prefs}
  <main class="page prefspage" in:fly={{ y: 10, duration: 220, easing: cubicOut }}>
    <div class="pcol">
      <div class="phead"><button class="pillbtn" onclick={() => (prefs = false)}>← Retour</button><h2>Préférences</h2></div>
  <div class="inline prow">
    <div><div class="name">Zone de notification</div><div class="hint">Fermer la fenêtre la garde en arrière-plan, avec une icône près de l'horloge. Désactivé : fermer quitte l'application.</div></div>
    <ToggleSwitch checked={tray} onToggle={(v) => (tray = v)} ariaLabel="Garder l'application dans la zone de notification" />
  </div>
  <div class="inline prow">
    <div><div class="name">Lancer au démarrage</div><div class="hint">Ouvre l'application, réduite dans la barre des tâches, à l'ouverture de session Windows.</div></div>
    <ToggleSwitch checked={autostart} onToggle={setAutostart} ariaLabel="Lancer l'application au démarrage de Windows" />
  </div>
  <div class="prow">
    <div class="name">Thème</div>
    <Segmented label="Thème d'affichage" value={theme} onchange={(v) => (theme = v)}
      options={[{ value: 'auto', label: 'Auto' }, { value: 'light', label: 'Clair' }, { value: 'dark', label: 'Sombre' }]} />
  </div>
  <div class="prow">
    <div><div class="name">Nouveautés</div><div class="hint">Ce qui a changé dans les dernières versions.</div></div>
    <button class="pillbtn" onclick={() => showNews(versions.slice(0, 3))}>Voir</button>
  </div>
  <div class="prow store">
    <div>
      <div class="name">Stockage des données</div>
      <div class="hint">Profils, macros et préférences sont enregistrés dans ce dossier.</div>
      <code class="path">{store.dir}</code>
      {#if storeErr}<div class="err">{storeErr}</div>{/if}
    </div>
    <div class="sbtns">
      <button class="pillbtn" onclick={chooseStore}>Changer…</button>
      <button class="pillbtn" onclick={() => moveStore(null)} disabled={store.dir === store.def}>Par défaut</button>
    </div>
  </div>
    </div>
  </main>
  {:else}
  {#key tab}
  <main class="page" class:rail={tab === 'macro'} in:fly={{ y: 10, duration: 220, easing: cubicOut }}>
    {#if tab === 'clic'}
      <section class="col">
        <div class="panel card d0">
          <div class="big">
            <strong class="tnum">{heroNum}</strong>
            <span>{heroUnit}</span>
            {#if totalMs > 0}<em class="tnum">1 clic / {readout}</em>{/if}
          </div>
          {#if speed === 'custom'}
            <div class="units" in:fly={{ y: 6, duration: 180 }}>
              <FormInput type="number" label="Heures" bind:value={cfg.hours} disabled={running} />
              <FormInput type="number" label="Minutes" bind:value={cfg.mins} disabled={running} />
              <FormInput type="number" label="Secondes" bind:value={cfg.secs} disabled={running} />
              <FormInput type="number" label="Millisecondes" bind:value={cfg.millis} disabled={running} />
            </div>
          {:else}
            <div class="tiles" in:fly={{ y: 6, duration: 180 }}>
              {#each SPEEDS as [v, label]}
                <button class="tile" class:on={speed === v} onclick={() => setSpeed(v)} disabled={running}>
                  <b>{label}</b><span class="tnum">{fr(1000 / +v)}/s</span>
                </button>
              {/each}
            </div>
          {/if}
          <button class="link" onclick={() => (speed === 'custom' ? closeSpeed() : setSpeed('custom'))} disabled={running}>
            {speed === 'custom' ? '‹ Revenir aux préréglages' : 'Régler l’intervalle précisément ›'}
          </button>
        </div>

        <div class="panel card d1">
          <div class="phead">
            <b>Rendu humain</b>
            <Button variant="secondary" size="sm" onclick={() => (style === 'custom' ? closeStyle() : setStyle('custom'))} disabled={running}>{style === 'custom' ? 'Terminé' : 'Modifier'}</Button>
          </div>
          {#if style === 'custom'}
            <div class="sliders" in:fly={{ y: 6, duration: 180 }}>
              <div class="slider">
                <div class="head"><span class="name">Intervalle</span><b class="tnum">± {cfg.intervalJitter} %</b></div>
                <input type="range" min="0" max="60" aria-label="Variation d'intervalle" bind:value={cfg.intervalJitter} disabled={running} />
              </div>
              <div class="slider">
                <div class="head"><span class="name">Position</span><b class="tnum">± {cfg.posJitter} px</b></div>
                <input type="range" min="0" max="20" aria-label="Variation de position" bind:value={cfg.posJitter} disabled={running || !cfg.fixed} />
              </div>
              <div class="inline">
                <div><div class="name">Pauses aléatoires</div><div class="hint">Pauses de 0,3 à 1,5 s, seulement au-dessus de 200 ms</div></div>
                <ToggleSwitch checked={cfg.pauses} onToggle={(v) => (cfg.pauses = v)} ariaLabel="Pauses aléatoires" disabled={running} />
              </div>
            </div>
          {:else}
            <div in:fly={{ y: 6, duration: 180 }}>
              <Segmented label="Style" stretch value={style} onchange={setStyle}
                options={[{ value: 'none', label: 'Aucun' }, { value: 'light', label: 'Léger' }, { value: 'natural', label: 'Naturel' }, { value: 'strong', label: 'Lourd' }]} />
            </div>
          {/if}
          <p class="fnote">{humanNote}</p>
        </div>
      </section>

      <section class="col">
        <SectionCard flush class="rows card d2">
          <div class="row">
            <div class="name">Bouton de la souris</div>
            <div class="tiles three">
              {#each [['left', 'Gauche', 'mouseL'], ['middle', 'Milieu', 'mouseM'], ['right', 'Droit', 'mouseR']] as const as [v, l, ic]}
                <button class="tile" class:on={cfg.button === v} onclick={() => (cfg.button = v)} disabled={running}><Icon name={ic} size={26} /><b>{l}</b></button>
              {/each}
            </div>
          </div>
          <div class="row inline">
            <div><div class="name">Double clic</div><div class="hint">Deux clics à chaque cycle</div></div>
            <ToggleSwitch checked={cfg.double} onToggle={(v) => (cfg.double = v)} ariaLabel="Double clic" disabled={running} />
          </div>
          <div class="row">
            <div class="name">Répétition</div>
            <Segmented label="Répétition" stretch value={cfg.repeat === null ? 'inf' : 'n'}
              onchange={(v) => (cfg.repeat = v === 'inf' ? null : 1)}
              options={[{ value: 'inf', label: "Jusqu'à l'arrêt" }, { value: 'n', label: 'Nombre de fois' }]} />
            {#if cfg.repeat !== null}
              <div transition:slide={{ duration: 200 }}>
                <FormInput type="number" ariaLabel="Nombre de répétitions" bind:value={cfg.repeat} disabled={running} />
              </div>
            {/if}
          </div>
          <div class="row">
            <div class="name">Où cliquer</div>
            <Segmented label="Position" stretch value={cfg.fixed ? 'fixed' : 'current'} onchange={(v) => (cfg.fixed = v === 'fixed')}
              options={[{ value: 'current', label: 'Sous le curseur' }, { value: 'fixed', label: 'Position fixe' }]} />
            {#if cfg.fixed}
              <div class="where" transition:slide={{ duration: 200 }}>
                <div class="screen"><i style="left:{dot.x}%;top:{dot.y}%"></i></div>
                <div class="wcol">
                  {#if editPos}
                    <div class="xy">
                      <FormInput type="number" label="X" bind:value={cfg.x} disabled={running} />
                      <FormInput type="number" label="Y" bind:value={cfg.y} disabled={running} />
                    </div>
                  {:else}
                    <span class="tnum coords">X {cfg.x} · Y {cfg.y}</span>
                  {/if}
                  <div class="wbtns">
                    <Button variant="secondary" size="sm" onclick={pick} disabled={running}><Icon name="pin" size={14} />Capturer le point</Button>
                    <button class="ghost" onclick={() => (editPos = !editPos)}>{editPos ? 'OK' : 'Modifier'}</button>
                  </div>
                </div>
              </div>
            {/if}
          </div>
        </SectionCard>
      </section>
    {:else if tab === 'macro'}
      <section class="mlist card d0" aria-label="Mes macros">
        <b>Mes macros</b>
        {#each macros as m (m.id)}
          <button class="mitem" class:on={m.id === sel} onclick={() => (sel = m.id)}>
            <span><b>{m.name || 'Sans nom'}</b><small>{m.steps.length} action{m.steps.length > 1 ? 's' : ''}</small></span>
            <kbd>{keyName(m.key)}</kbd>
          </button>
        {/each}
        <div class="grow"></div>
        <button class="dashed" onclick={addMacro} disabled={running}><Icon name="plus" size={15} />Nouvelle macro</button>
      </section>

      {#if cur}
      <section class="editor card d1">
        {#if appFor}
          <div class="appick" transition:fly={{ y: 8, duration: 150, easing: cubicOut }}>
            <div class="ehead">
              <b class="grow">Choisir une application</b>
              <button class="ibtn" aria-label="Fermer" onclick={() => (appFor = null)}><Icon name="cross" size={14} /></button>
            </div>
            <input class="ainp srch" placeholder="Rechercher parmi les applications installées" aria-label="Rechercher" bind:value={appQuery} />
            <div class="alist">
              {#if !apps}<div class="empty">Recherche des applications…</div>
              {:else}
                {#each shownApps as [name, path] (path)}
                  <button onclick={() => chooseApp(path)}><Icon name="grid" size={15} />{name}</button>
                {:else}<div class="empty">Aucune application trouvée. Utilise « Parcourir… ».</div>{/each}
              {/if}
            </div>
          </div>
        {/if}
        <div class="ehead">
          <input class="mname" aria-label="Nom de la macro" bind:value={cur.name} maxlength="30" disabled={running} />
          <span class="klabel">Touche</span>
          {@render keycap('m:' + cur.id, cur.key)}
          <button class="ibtn" aria-label="Supprimer la macro" title="Supprimer la macro" onclick={() => removeMacro(cur.id)} disabled={running || macros.length < 2}><Icon name="trash" size={15} /></button>
        </div>
        {#if hkErr}<div class="err">{hkErr}</div>{/if}

        <div class="acts">
          {#each cur.steps as a, i (a)}
            <div class="act" transition:slide={{ duration: 180 }}>
              <span class="tag" title={ACTS[a.type].label}><Icon name={ACTS[a.type].icon} size={15} /></span>
              {#if a.type === 'click'}
                <span class="lbl">Clic</span>
                <input class="ainp num" type="number" aria-label="X" bind:value={a.x} disabled={running} />
                <input class="ainp num" type="number" aria-label="Y" bind:value={a.y} disabled={running} />
                <select class="ainp" aria-label="Bouton" bind:value={a.button} disabled={running}>
                  <option value="left">Gauche</option><option value="middle">Milieu</option><option value="right">Droit</option>
                </select>
              {:else if a.type === 'wait'}
                <span class="lbl">Attendre</span>
                <input class="ainp num" type="number" min="1" aria-label="Durée (ms)" bind:value={a.ms} disabled={running} /><span class="unit">ms</span>
              {:else if a.type === 'text'}
                <input class="ainp grow" placeholder="Texte à écrire" aria-label="Texte" bind:value={a.text} disabled={running} />
                <label class="chk"><input type="checkbox" bind:checked={a.enter} disabled={running} />Entrée</label>
              {:else if a.type === 'key'}
                <span class="lbl">Touche</span>
                {@render keycap('s:' + i, a.combo)}
              {:else}
                <input class="ainp grow" placeholder="Programme, fichier ou lien" aria-label="Application" bind:value={a.path} disabled={running} />
                <button class="pillbtn" onclick={() => openApps(a)} disabled={running}>Applications</button>
                <button class="pillbtn" onclick={() => browse(a)} disabled={running}>Parcourir…</button>
              {/if}
              <span class="grow"></span>
              <button class="ibtn dim" aria-label="Supprimer l’action {i + 1}" onclick={() => cur.steps.splice(i, 1)} disabled={running}><Icon name="cross" size={13} /></button>
            </div>
          {:else}
            <div class="empty">Aucune action. Ajoute un clic, du texte, une touche ou une application.</div>
          {/each}
        </div>

        <div class="efoot">
          <div class="addwrap">
            <button class="dashed pill" aria-expanded={amenu} onclick={() => (amenu = !amenu)} disabled={running}><Icon name="plus" size={15} />Ajouter une action</button>
            {#if amenu}
              <div class="amenu" transition:fly={{ y: 6, duration: 150, easing: cubicOut }}>
                <button onclick={() => addAct('click')}><Icon name="pin" size={15} />Clic sur l’écran</button>
                <button onclick={() => addAct('timer')}><Icon name="pin" size={15} />Point dans 3 s</button>
                <button onclick={() => addAct('wait')}><Icon name="clock" size={15} />Attente</button>
                <button onclick={() => addAct('text')}><Icon name="pen" size={15} />Écrire du texte</button>
                <button onclick={() => addAct('key')}><Icon name="code" size={15} />Touche ou raccourci</button>
                <button onclick={() => addAct('launch')}><Icon name="grid" size={15} />Lancer une application</button>
              </div>
            {/if}
          </div>
          <div class="rep">
            {#if cur.mode === 'n'}<input class="ainp num" type="number" min="1" aria-label="Nombre de fois" bind:value={cur.n} disabled={running} />{/if}
            <Segmented label="Répétition" value={cur.mode} onchange={(v) => (cur.mode = v)}
              options={[{ value: 'once', label: 'Une fois' }, { value: 'loop', label: 'En boucle' }, { value: 'n', label: 'Nombre de fois' }]} />
          </div>
        </div>
      </section>
      {/if}
    {:else}
      <section class="col">
        <div class="pad card d0" role="button" tabindex="-1" aria-label="Zone de test des clics"
          onpointerdown={hit} oncontextmenu={(e) => e.preventDefault()} class:live={running}>
          {#each ripples as r (r.id)}
            <i class="ripple" style="left:{r.x}px;top:{r.y}px" onanimationend={() => (ripples = ripples.filter((x) => x.id !== r.id))}></i>
          {/each}
          <div class="padtxt">
            <strong class="tnum">{clicks}</strong>
            <span>{clicks === 1 ? 'clic reçu' : 'clics reçus'}</span>
          </div>
          <p>Cliquez ici, ou placez le curseur sur la zone puis appuyez sur <kbd>{keyName(hk.clic)}</kbd>.</p>
        </div>
      </section>

      <section class="col">
        <SectionCard class="card chart d1">
          <div class="chead"><span class="name">Intervalle entre les clics</span>
            <button class="ghost" onclick={reset} disabled={!clicks}>Réinitialiser</button></div>
          <div class="plot">
            {#if curve}
              <svg viewBox="0 0 {W} {H}" preserveAspectRatio="none" aria-hidden="true">
                <defs><linearGradient id="fill" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0" stop-color="currentColor" stop-opacity=".28" /><stop offset="1" stop-color="currentColor" stop-opacity="0" />
                </linearGradient></defs>
                {#each [0.25, 0.5, 0.75] as g}<line class="grid" x1="0" x2={W} y1={H * g} y2={H * g} />{/each}
                <path d={curve.area} fill="url(#fill)" />
                <line class="avg" x1="0" x2={W} y1={curve.mean} y2={curve.mean} />
                <path class="line" d={curve.d} />
              </svg>
              <i class="dot" style="left:{(curve.end[0] / W) * 100}%;top:{(curve.end[1] / H) * 100}%"></i>
              <span class="ymax tnum">{Math.round(curve.top)} ms</span>
              <span class="ymean tnum" style="top:{(curve.mean / H) * 100}%">moy. {Math.round(st?.mean ?? 0)} ms</span>
            {:else}
              <div class="empty">Cliquez au moins deux fois pour voir la courbe.</div>
            {/if}
          </div>
        </SectionCard>

        <div class="stats card d2">
          <div><span>Débit réel</span><b class="tnum">{st ? fr(st.cps) : '–'}<small> clics/s</small></b></div>
          <div><span>Régularité (écart-type)</span><b class="tnum">{st ? '± ' + Math.round(st.sd) : '–'}<small> ms</small></b></div>
          <div><span>Plus court</span><b class="tnum">{st ? Math.round(st.min) : '–'}<small> ms</small></b></div>
          <div><span>Plus long</span><b class="tnum">{st ? Math.round(st.max) : '–'}<small> ms</small></b></div>
        </div>
      </section>
    {/if}
  </main>
  {/key}

  <footer class="dock">
    <span class="sum tnum">
      {#if tab === 'macro' && cur}{cur.name} · {cur.steps.length} action{cur.steps.length > 1 ? 's' : ''}
      {:else if tab === 'test'}Cible {rate ? fr(rate) : '–'} clics/s · mesuré {st ? fr(st.cps) : '–'} clics/s
      {:else}{rateLabel}{/if}
    </span>
    <div class="hkwrap">
      <button class="go" class:stop={running} onclick={() => toggle(target)}>
        <span class="halo"></span>
        {running ? 'Arrêter' : 'Démarrer'} <kbd>{keyName(tab === 'macro' && cur ? cur.key : hk.clic)}</kbd>
        {#if tab !== 'macro'}
          <span class="chev" role="button" tabindex="0" aria-label="Touche du clic" aria-expanded={menu}
            onclick={(e) => { e.stopPropagation(); menu = !menu; }} onkeydown={(e) => e.key === 'Enter' && (e.stopPropagation(), (menu = !menu))}>
            <svg viewBox="0 0 12 12"><path d="M2.5 7.5L6 4l3.5 3.5" /></svg>
          </span>
        {/if}
      </button>
      {#if menu && tab !== 'macro'}
        <div class="hkmenu" transition:fly={{ y: 6, duration: 150, easing: cubicOut }}>
          <div class="hint">{hkErr || 'Touche pour démarrer et arrêter, même en arrière-plan. Chaque macro a la sienne.'}</div>
          <div class="hkrow"><span>Clic</span>{@render keycap('clic', hk.clic)}</div>
        </div>
      {/if}
    </div>
  </footer>
  {/if}
</div>
{/if}

<Modal bind:open={newsOpen} title="Nouveautés" size="sm">
  {#each news as n (n.v)}
    <section class="news">
      <h3>Version {n.v}<small>{n.date}</small></h3>
      <ul>{#each n.items as it}<li>{it}</li>{/each}</ul>
    </section>
  {/each}
</Modal>
