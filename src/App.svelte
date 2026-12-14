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
  import AppFilter from './AppFilter.svelte';
  import Ruler from './Ruler.svelte';
  import Scope from './Scope.svelte';
  import PrefToggle from './PrefToggle.svelte';
  import AppIcon from './AppIcon.svelte';
  import { installedApps } from './apps';
  import { L, tr, isEn } from './i18n.svelte';

  let cfg = $state({
    hours: 0, mins: 0, secs: 0, millis: 133,
    button: 'left', double: false,
    repeat: null as number | null,
    fixed: false, x: 0, y: 0,
    intervalJitter: 20, posJitter: 2, pauses: true,
    appMode: 'off' as 'off' | 'white' | 'black', apps: [] as string[], // clique seulement dans (white) / jamais dans (black) ces programmes
  });
  let running = $state(false);

  // Macros : chacune a sa touche et sa liste d'actions (clic, attente, texte, touche, application).
  type Act =
    | { type: 'click'; x: number; y: number; button: string }
    | { type: 'wait'; ms: number }
    | { type: 'text'; text: string; enter: boolean }
    | { type: 'key'; combo: string }
    | { type: 'launch'; path: string };
  type Macro = { id: string; hold?: boolean; emoji?: string; name: string; key: string; mode: 'once' | 'loop' | 'n'; n: number; steps: Act[] };
  const uid = () => Math.random().toString(36).slice(2, 8);
  // Anciennes étapes {x, y, button, delay} → un clic suivi d'une attente.
  const legacy = (steps: any[] = []): Act[] =>
    steps.flatMap((s) => ('type' in s ? [s] : [{ type: 'click', x: s.x, y: s.y, button: s.button } as Act, { type: 'wait', ms: s.delay } as Act]));
  const newMacro = (name: string, key = '', steps: Act[] = []): Macro => ({ id: uid(), emoji: '', name, key, mode: 'once', n: 5, steps });

  const saved = JSON.parse(localStorage.getItem('ac') ?? '{}');
  const first: Macro[] = saved.macros ?? [newMacro('Macro 1', saved.hk?.macro ?? '', legacy(saved.steps))];
  let macros = $state<Macro[]>(first);
  let sel = $state<string>(saved.sel ?? first[0].id);
  const cur = $derived(macros.find((m) => m.id === sel) ?? macros[0]);
  let hk = $state<{ clic: string }>({ clic: saved.hk?.clic ?? 'F1' });
  let capturing = $state<string | null>(null); // 'clic' | 'm:<id>' (touche d'une macro) | 's:<n>' (action « touche » de la macro courante)
  let hkErr = $state('');
  let arming = $state(0); // secondes restantes avant la capture d'un point
  let picking = $state<'click' | 'timer' | 'screen' | null>(null); // capture d'un point : la fenêtre se réduit comme en mode épinglé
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
  L.pref = saved.lang ?? L.pref;
  let bg = $state<string>(saved.bg ?? ''); // image de fond (data URL)
  let bgDim = $state<number>(saved.bgDim ?? 55); // % d'assombrissement par-dessus
  let bgErr = $state('');
  $effect(() => {
    const el = document.documentElement;
    el.classList.toggle('hasbg', !!bg);
    el.style.setProperty('--bg-img', bg ? `url("${bg}")` : 'none');
    el.style.setProperty('--bg-dim', String(bgDim));
  });
  async function chooseBg() {
    bgErr = '';
    try { const d = await invoke<string | null>('pick_image'); if (d) bg = d; } catch { bgErr = tr('Image trop lourde (3 Mo max).'); }
  }
  let hold = $state<boolean>(saved.hold ?? false); // maintenu = clique, relâché = s'arrête
  let holdBy = $state<'key' | 'mouse'>(saved.holdBy ?? 'key'); // ce qu'on maintient : le raccourci, ou le bouton de la souris choisi
  let prefs = $state(false);
  $effect(() => { invoke('set_tray', { on: tray }); });
  // Maintenir la souris : le bouton surveillé est celui que le clic automatique envoie.
  $effect(() => { invoke('set_hold_mouse', { button: hold && holdBy === 'mouse' ? ['left', 'middle', 'right'].indexOf(cfg.button) : null }).catch(() => {}); });
  // Thème : Auto suit Windows ; Clair/Sombre forcent la palette (data-theme, lu par app.css).
  let theme = $state<'auto' | 'light' | 'dark'>(saved.theme ?? 'auto');
  // Les classes .light/.dark sont celles que la lib Kotbo UI lit : sans elles, Windows en sombre + thème Clair = fond sombre, cartes claires.
  $effect(() => {
    const el = document.documentElement;
    if (theme === 'auto') delete el.dataset.theme; else el.dataset.theme = theme;
    const mq = matchMedia('(prefers-color-scheme: dark)');
    // En Auto, .dark suit Windows pour que les règles sombres de la lib (boutons tonal, segmented) s'appliquent aussi.
    const sync = () => {
      const dark = theme === 'dark' || (theme === 'auto' && mq.matches);
      el.classList.toggle('dark', dark);
      el.classList.toggle('light', !dark);
    };
    sync();
    mq.addEventListener('change', sync);
    return () => mq.removeEventListener('change', sync);
  });
  // Lancement avec Windows : la source de vérité est le système, pas le fichier de préférences.
  // Nouveautés : à la première ouverture d'une nouvelle version, on liste ce qui a changé depuis la dernière version vue.
  let seen = $state<string | undefined>(saved.seen);
  let news = $state<typeof versions>([]);
  let newsOpen = $state(false);
  // Chaque puce du changelog devient une carte : « Correction : » et « Site : » deviennent une pastille, le reste est une nouveauté.
  const tagOf = (it: string) => {
    const m = it.match(/^(Correction|Site) : (.*)$/);
    return m ? { k: m[1] === 'Site' ? 'site' : 'fix', label: m[1] === 'Site' ? 'Site' : 'Correction', text: m[2] } : { k: 'new', label: 'Nouveau', text: it };
  };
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
    const json = JSON.stringify({ macros, sel, hk, corner, profiles, active, tray, hold, holdBy, theme, seen, bg, bgDim, lang: L.pref });
    try { localStorage.setItem('ac', json); } catch { /* image trop grosse pour le localStorage : le fichier de préférences suffit */ } // copie de secours si le fichier est inaccessible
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
    return `${r >= 1 ? fr(r) + ' ' + tr('clics/s') : ms + ' ms'} · ${p.macros.length} macro${p.macros.length > 1 ? 's' : ''}`;
  };
  const ORDER = ['tr', 'br', 'bl', 'tl'];
  const nextCorner = $derived(ORDER[(ORDER.indexOf(corner) + 1) % 4] as 'tr' | 'br' | 'bl' | 'tl');
  // La punaise s'enfonce, puis la fenêtre se réduit : le geste se voit avant le changement.
  let pinning = $state(false);
  const goPin = () => { pinning = true; setTimeout(() => { setPin(true); pinning = false; }, 280); };
  const setPin = (on: boolean, c = corner) => {
    corner = c;
    pinned = on;
    menu = false;
    invoke('pin', { on, corner: c });
  };

  const fr = (n: number) => String(+n.toFixed(1)).replace('.', isEn() ? '.' : ',');
  const repeatOf = (m: Macro) => (m.hold ? null : m.mode === 'once' ? 1 : m.mode === 'loop' ? null : Math.max(1, m.n || 1));
  // Une seule exécution à la fois : « clic » ou l'id d'une macro.
  // « Maintenir pour cliquer » : réglage du clic, et un par macro.
  const idOf = (name: string) => (name === 'clic' ? 'clic' : name.slice(2));
  const holdOf = (id: string) => (id === 'clic' ? hold && holdBy === 'key' : !!macros.find((m) => m.id === id)?.hold);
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
    k ? k.split('+').map((p) => (/^Mouse\d$/.test(p) ? tr(MOUSE[+p[5]]) : p.replace(/Key|Digit/, '').replace(/^(ctrl|alt|shift)$/, (m) => m[0].toUpperCase() + m.slice(1)))).join('+') : '—';
  const keyList = $derived<[string, string][]>([['clic', hk.clic], ...macros.filter((m) => m.key).map((m) => ['m:' + m.id, m.key] as [string, string])]);
  $effect(() => {
    // Pendant la capture, plus aucun raccourci global : sinon F1 (déjà liée) est avalée par le système avant d'arriver ici.
    const keys = capturing ? [] : keyList;
    let t: ReturnType<typeof setTimeout>;
    // Au démarrage, la page peut appeler set_hotkeys avant que le Rust n'ait fini son setup (« state not managed ») : on réessaie.
    const send = (left: number) =>
      invoke('set_hotkeys', { keys }).then(() => (hkErr = ''), (e) => {
        if (left && /not managed/.test(String(e))) t = setTimeout(() => send(left - 1), 300);
        else hkErr = String(e);
      });
    send(10);
    return () => clearTimeout(t);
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

  // Pendant la capture, un clic de souris dans la fenêtre devient la touche (action « touche » : tous les boutons ;
  // raccourci global : milieu et latéraux, captés par un hook souris côté Rust). Le clic est avalé pour ne rien déclencher d'autre.
  let swallow = false;
  function onmouse(e: PointerEvent) {
    const step = capturing?.startsWith('s:');
    // Un raccourci global accepte le bouton du milieu et les boutons latéraux (1, 3, 4) ; gauche et droit restent à l'interface.
    if (!capturing || (!step && ![1, 3, 4].includes(e.button))) return;
    e.preventDefault();
    e.stopPropagation();
    if (step) {
      const a = cur?.steps[+capturing.slice(2)];
      if (a?.type === 'key') a.combo = [e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift', 'Mouse' + e.button].filter(Boolean).join('+');
    } else if (capturing === 'clic') hk.clic = 'Mouse' + e.button;
    else { const m = macros.find((x) => x.id === capturing!.slice(2)); if (m) m.key = 'Mouse' + e.button; }
    capturing = null;
    swallow = true;
    setTimeout(() => (swallow = false), 400);
  }
  const noClick = (e: Event) => { if (swallow || capturing?.startsWith('s:') || (capturing && (e as MouseEvent).button > 0 && (e as MouseEvent).button !== 2)) { e.preventDefault(); e.stopPropagation(); } };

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
    if (p && pickCfg) [cfg.x, cfg.y, cfg.fixed] = [p[0], p[1], true];
    else if (p) cur?.steps.push({ type: 'click', x: p[0], y: p[1], button: 'left' });
    if (pickCfg) corner = keepCorner;
    pickCfg = false;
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
    apps ??= await installedApps();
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
  const presets = $derived(SPEEDS.map(([v, l]) => [tr(l), +v] as const));
  const style = $derived(!editHum && Object.entries(STYLES).find(([, v]) => v[0] === cfg.intervalJitter && v[1] === cfg.posJitter && v[2] === cfg.pauses)?.[0] || 'custom');
  const setMs = (ms: number) => { if (!running) Object.assign(cfg, { hours: 0, mins: 0, secs: 0, millis: ms }); };
  function setStyle(v: string) {
    if (running) return;
    editHum = v === 'custom';
    if (!editHum) [cfg.intervalJitter, cfg.posJitter, cfg.pauses] = STYLES[v as keyof typeof STYLES];
  }
  // Ce que le réglage change concrètement, avec les chiffres de l'intervalle choisi.
  const noteOf = (ij: number, pj: number, pauses: boolean) => {
    const j = ij / 100, ms = (v: number) => `${Math.round(v)} ms`;
    if (!ij && !pj) return tr('Aucune variation : chaque clic tombe pile toutes les {0}.', readout);
    return [
      ij ? tr('Chaque clic arrive après {0} à {1} au lieu de {2} fixes.', ms(totalMs * (1 - j)), ms(totalMs * (1 + j)), readout) : '',
      cfg.fixed && pj ? tr("Le point visé bouge d'environ ± {0} px.", pj) : '',
      pauses && totalMs >= 200 ? tr('De courtes pauses se glissent de temps en temps.') : '',
    ].filter(Boolean).join(' ');
  };
  function closeStyle() {
    const near = Object.entries(STYLES).reduce((a, b) => (Math.abs(b[1][0] - cfg.intervalJitter) < Math.abs(a[1][0] - cfg.intervalJitter) ? b : a));
    setStyle(near[0]);
  }
  // Capture du point fixe du clic : même compte à rebours de 3 s que pour une macro, sinon le curseur serait encore sur le bouton.
  // Capture de l'écran (sans la fenêtre de l'appli) prise au moment du choix : elle sert d'aperçu de l'endroit où ça va cliquer.
  type Shot = { url: string; x: number; y: number; w: number; h: number };
  let shot = $state<Shot | null>(null);
  let pickCfg = false, keepCorner = corner;
  function pick() {
    pickCfg = true; keepCorner = corner; corner = 'br';
    picking = 'screen';
    setPin(true);
    invoke<Shot | null>('pick_screen').then((r) => { if (r) shot = r; }, () => endPick());
  } // fenêtre réduite en bas à droite pendant la capture
  const dot = $derived({
    x: Math.min(100, Math.max(0, ((cfg.x - (shot?.x ?? 0)) / (shot?.w ?? screen.width * devicePixelRatio)) * 100)),
    y: Math.min(100, Math.max(0, ((cfg.y - (shot?.y ?? 0)) / (shot?.h ?? screen.height * devicePixelRatio)) * 100)),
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
    totalMs <= 0 ? tr('Intervalle nul : clics en continu')
      : rate >= 1 ? tr('{0} clics/s', fr(rate))
      : tr('1 clic toutes les {0}', readout));

  // Le chiffre glisse vers sa nouvelle valeur au lieu de sauter.
  const shown = new Tween(0, { duration: 220, easing: cubicOut });
  $effect(() => { shown.target = rate; });
  const heroNum = $derived(totalMs <= 0 ? '∞' : rate >= 1 ? fr(shown.current) : readout);
  const heroUnit = $derived(tr(totalMs <= 0 ? 'clics en continu' : rate >= 1 ? 'clics par seconde' : 'entre deux clics'));

  let tab = $state<'clic' | 'macro' | 'test'>('clic');
  const TABS = ['clic', 'macro', 'test'];
  function go(t: typeof tab) { tab = t; prefs = false; }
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

  onMount(() => {
    // La fenêtre est déjà affichée par index.html ; la recherche de mise à jour attend que le premier rendu soit passé.
    const t = setTimeout(check, 1200);
    const subs = [
      listen<boolean>('running', (e) => { running = e.payload; if (!e.payload) prog = null; }),
      listen<string>('hotkey', (e) => { const id = idOf(e.payload); if (!capturing && !(holdOf(id) && running)) toggle(id); }),
      listen<string>('hotkey_up', (e) => { const id = idOf(e.payload); if (holdOf(id) && running && (runningMacro ?? 'clic') === id) invoke('stop'); }),
      // Fenêtre au premier plan : un clic dans l'appli elle-même ne lance rien.
      listen<boolean>('mouse_hold', (e) => {
        if ((document.hasFocus() && tab !== 'test') || capturing) return;
        if (e.payload && !running) toggle('clic');
        else if (!e.payload && running && (runningMacro ?? 'clic') === 'clic') invoke('stop');
      }),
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
    {capturing === id ? tr(id.startsWith('s:') ? 'Touche ou clic…' : 'Appuyez sur une touche…') : keyName(key)}
    {#if capturing !== id}<Icon name="pen" size={12} />{/if}
  </button>
{/snippet}

{#if pinned}
<div class="mini">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <header data-tauri-drag-region onpointerdown={(e) => (grab = [e.clientX, e.clientY])} onpointermove={dragMove} onpointerup={() => (grab = null)}>
    <span class="tack" aria-hidden="true"><Icon name="tack" size={14} /></span>
    <b>{picking ? tr('Ajouter un point') : tab === 'macro' ? (runName ?? cur?.name) : 'Auto Clicker'}</b>
    {#if !picking}
      <button class="ibtn" aria-label={tr('Déplacer dans le coin suivant')} title={tr('Déplacer dans le coin suivant')} onclick={() => setPin(true, nextCorner)}><Icon name={nextCorner} size={15} /></button>
      <button class="ibtn" aria-label={tr('Agrandir la fenêtre')} title={tr('Agrandir la fenêtre')} onclick={() => setPin(false)}><Icon name="ext" size={15} /></button>
    {/if}
  </header>
  {#if picking}
    <p class="pickmsg">
      {picking === 'screen' ? tr("Cliquez à l'endroit voulu · Échap pour annuler") : picking === 'click' ? tr("Cliquez à l'endroit voulu. Ce clic est bloqué : la fenêtre visée ne le reçoit pas.") : tr('Placez le curseur sur le point… {0}', arming)}
    </p>
    <Button variant="secondary" onclick={() => endPick()}>{tr('Annuler')}</Button>
  {:else}
    {#if tab === 'macro' && cur}
      <div class="mprog">
        {#if running && runningMacro && prog}
          <div><span>{tr('Action {0} sur {1} · {2}', prog[0] + 1, cur.steps.length, tr(ACTS[cur.steps[prog[0]]?.type ?? 'wait'].label))}</span>{#if cur.mode !== 'once'}<span class="tnum">{tr('tour {0}', prog[1])}{cur.mode === 'n' ? '/' + cur.n : ''}</span>{/if}</div>
          <i class="bar"><b style="width:{((prog[0] + 1) / cur.steps.length) * 100}%"></b></i>
        {:else}
          <div><span>{tr(cur.steps.length > 1 ? '{0} actions' : '{0} action', cur.steps.length)}</span><span>{tr('Touche {0}', keyName(cur.key))}</span></div>
        {/if}
      </div>
    {:else}
      <div class="units">
        <FormInput type="number" label={tr('Secondes')} bind:value={cfg.secs} disabled={running} />
        <FormInput type="number" label={tr('Millisecondes')} bind:value={cfg.millis} disabled={running} />
      </div>
    {/if}
    <button class="go" class:stop={running} onclick={() => toggle(target)}>
      {tr(running ? 'Arrêter' : 'Démarrer')} <kbd>{keyName(tab === 'macro' && cur ? cur.key : hk.clic)}</kbd>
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
      <button role="tab" aria-selected={tab === 'clic'} onclick={() => go('clic')}>{tr('Clic')}</button>
      <button role="tab" aria-selected={tab === 'macro'} onclick={() => go('macro')}>Macro</button>
      <button role="tab" aria-selected={tab === 'test'} onclick={() => go('test')}>{tr('Testeur')}</button>
    </div>
    <div class="grow" data-tauri-drag-region></div>
    <div class="pfwrap">
      <button class="upd" class:avail={!!active} aria-expanded={pmenu} title={tr('Profils de réglages')} onclick={() => (pmenu = !pmenu)}>
        {active ?? tr('Profils')}
      </button>
      {#if pmenu}
        <div class="pfmenu" transition:fly={{ y: -6, duration: 220, easing: cubicOut }}>
          {#each profiles as p (p.name)}
            <div class="pfrow" class:on={active === p.name}>
              <span class="pfchk">{#if active === p.name}<Icon name="check" size={15} />{/if}</span>
              <button class="pfname" onclick={() => loadProfile(p)} disabled={running}>
                <span>{p.name}</span><small>{profSub(p)}</small>
              </button>
              {#if active === p.name}
                <button class="ghost" title={tr('Mettre à jour avec les réglages actuels')} onclick={() => saveProfile(p.name)} disabled={running}>{tr('Mettre à jour')}</button>
              {/if}
              <button class="ibtn" aria-label={tr('Supprimer le profil {0}', p.name)} onclick={() => deleteProfile(p.name)}><Icon name="cross" size={13} /></button>
            </div>
          {/each}
          <form class="pfnew" onsubmit={(e) => { e.preventDefault(); saveProfile(); }}>
            <input placeholder={tr('Nouveau profil')} aria-label={tr('Nom du profil')} maxlength="30" bind:value={pname} />
            <Button variant="secondary" type="submit" disabled={!pname.trim()}>{tr('Enregistrer')}</Button>
          </form>
        </div>
      {/if}
    </div>
    <button class="upd" aria-haspopup="dialog" onclick={() => { pmenu = false; prefs = true; }}>{tr('Préférences')}</button>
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
    <button class="ibtn pinbtn" class:going={pinning} aria-label={tr('Épingler')} data-tip={tr('Épingler en petit, par-dessus les autres fenêtres')} onclick={goPin}><Icon name="tack" size={16} /></button>
    <div class="win">
      <button aria-label={tr('Réduire')} onclick={() => win.minimize()}>
        <svg viewBox="0 0 12 12"><path d="M2 6h8" /></svg>
      </button>
      <button class="close" aria-label={tr('Fermer')} onclick={() => win.close()}>
        <svg viewBox="0 0 12 12"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg>
      </button>
    </div>
  </header>

  {#if prefs}
  <main class="page prefspage" in:fly={{ y: 16, duration: 300, easing: cubicOut }} out:fly={{ y: 10, duration: 200, easing: cubicOut }}>
    <div class="pcol">
      <div class="phead"><button class="pillbtn" onclick={() => (prefs = false)}>{tr('← Retour')}</button><h2>{tr('Préférences')}</h2></div>
  <PrefToggle icon="ext" name={tr('Zone de notification')} hint={tr("Fermer la fenêtre la garde en arrière-plan, avec une icône près de l'horloge. Désactivé : fermer quitte l'application.")} checked={tray} onToggle={(v) => (tray = v)} label={tr("Garder l'application dans la zone de notification")} />
  <PrefToggle icon="clock" name={tr('Lancer au démarrage')} hint={tr("Ouvre l'application, réduite dans la barre des tâches, à l'ouverture de session Windows.")} checked={autostart} onToggle={setAutostart} label={tr("Lancer l'application au démarrage de Windows")} />
  <div class="prow">
    <div class="name ic"><Icon name="pen" size={16} />{tr('Thème')}</div>
    <Segmented label={tr("Thème d'affichage")} value={theme} onchange={(v) => (theme = v)}
      options={[{ value: 'auto', label: tr('Auto') }, { value: 'light', label: tr('Clair') }, { value: 'dark', label: tr('Sombre') }]} />
  </div>
  <div class="prow">
    <div>
      <div class="name ic"><Icon name="ext" size={16} />{tr('Arrière-plan')}</div>
      <div class="hint">{tr('Une image derrière l’interface (3 Mo max).')}</div>
      {#if bgErr}<div class="err">{bgErr}</div>{/if}
    </div>
    <div class="sbtns">
      {#if bg}<img class="bgth" src={bg} alt="" />{/if}
      <button class="pillbtn" onclick={chooseBg}>{tr('Choisir…')}</button>
      <button class="pillbtn" onclick={() => (bg = '')} disabled={!bg}>{tr('Retirer')}</button>
    </div>
  </div>
  {#if bg}
    <div class="prow">
      <div class="name">{tr('Assombrissement')}</div>
      <input class="bgrange" type="range" min="0" max="90" aria-label={tr('Assombrissement')} bind:value={bgDim} ondblclick={() => (bgDim = 55)} title={tr('Double-clic : valeur par défaut')} />
      <b class="tnum">{bgDim} %</b>
    </div>
  {/if}
  <div class="prow">
    <div class="name ic"><Icon name="code" size={16} />{tr('Langue')}</div>
    <Segmented label={tr("Langue de l'interface")} value={L.pref} onchange={(v) => (L.pref = v)}
      options={[{ value: 'auto', label: tr('Auto') }, { value: 'fr', label: 'Français' }, { value: 'en', label: 'English' }]} />
  </div>
  <div class="prow">
    <div><div class="name ic"><Icon name="check" size={16} />{tr('Nouveautés')}</div></div>
    <button class="pillbtn" onclick={() => showNews(versions.slice(0, 3))}>{tr('Voir')}</button>
  </div>
  <div class="prow">
    <div><div class="name ic"><Icon name="code" size={16} />{tr('Documentation')}</div></div>
    <button class="pillbtn" onclick={() => invoke('open_docs')}>{tr('Ouvrir')}</button>
  </div>
  <div class="prow store">
    <div>
      <div class="name ic"><Icon name="grid" size={16} />{tr('Stockage des données')}</div>
      <div class="hint">{tr('Profils, macros et préférences sont enregistrés dans ce dossier.')}</div>
      <code class="path">{store.dir}</code>
      {#if storeErr}<div class="err">{storeErr}</div>{/if}
    </div>
    <div class="sbtns">
      <button class="pillbtn" onclick={chooseStore}>{tr('Changer…')}</button>
      <button class="pillbtn" onclick={() => moveStore(null)} disabled={store.dir === store.def}>{tr('Par défaut')}</button>
    </div>
  </div>
    </div>
  </main>
  {/if}
  <div class="viewport" inert={prefs}><div class="track" style="--i:{TABS.indexOf(tab)}">
  <main class="page clic" inert={tab !== 'clic'}>
      <section class="col l">
        <div class="panel card d0 cad">
          <div class="phead">
            <b>{tr('Cadence')}</b>
            <button class="link" onclick={() => (editInt = !editInt)} disabled={running}>
              {tr(editInt ? '‹ Revenir à la règle' : 'Régler l’intervalle précisément ›')}
            </button>
          </div>
          <div class="big">
            <strong class="tnum">{heroNum}</strong>
            <span>{heroUnit}</span>
            {#if totalMs > 0}<em class="tnum">{tr('1 clic / {0}', readout)}</em>{/if}
          </div>
          {#if editInt}
            <div class="units" in:fly={{ y: 6, duration: 180 }}>
              <FormInput type="number" label={tr('Heures')} bind:value={cfg.hours} disabled={running} />
              <FormInput type="number" label={tr('Minutes')} bind:value={cfg.mins} disabled={running} />
              <FormInput type="number" label={tr('Secondes')} bind:value={cfg.secs} disabled={running} />
              <FormInput type="number" label={tr('Millisecondes')} bind:value={cfg.millis} disabled={running} />
            </div>
          {:else}
            <div class="cadbody" in:fly={{ y: 6, duration: 180 }}>
              <Ruler ms={totalMs} {presets} onchange={setMs} disabled={running} label={tr('Cadence en clics par seconde')} />
              <Scope ms={totalMs} jitter={cfg.intervalJitter} {running} />
            </div>
          {/if}
        </div>

        <div class="panel card d1">
          <div class="phead">
            <b>{tr('Rendu humain')}</b>
            <Button variant="secondary" size="sm" onclick={() => (style === 'custom' ? closeStyle() : setStyle('custom'))} disabled={running}>{tr(style === 'custom' ? 'Terminé' : 'Modifier')}</Button>
          </div>
          {#if style === 'custom'}
            <div class="sliders" in:fly={{ y: 6, duration: 180 }}>
              <div class="slider">
                <div class="head"><span class="name">{tr('Intervalle')}</span><b class="tnum">± {cfg.intervalJitter} %</b></div>
                <input type="range" min="0" max="60" aria-label={tr("Variation d'intervalle")} bind:value={cfg.intervalJitter} ondblclick={() => (cfg.intervalJitter = 20)} title={tr('Double-clic : valeur par défaut')} disabled={running} />
              </div>
              <div class="slider">
                <div class="head"><span class="name">{tr('Position')}</span><b class="tnum">± {cfg.posJitter} px</b></div>
                <input type="range" min="0" max="20" aria-label={tr('Variation de position')} bind:value={cfg.posJitter} ondblclick={() => (cfg.posJitter = 2)} title={tr('Double-clic : valeur par défaut')} disabled={running || !cfg.fixed} />
              </div>
              <div class="inline">
                <div><div class="name">{tr('Pauses aléatoires')}</div><div class="hint">{tr('Pauses de 0,3 à 1,5 s, seulement au-dessus de 200 ms')}</div></div>
                <ToggleSwitch checked={cfg.pauses} onToggle={(v) => (cfg.pauses = v)} ariaLabel={tr('Pauses aléatoires')} disabled={running} />
              </div>
            </div>
          {:else}
            <div in:fly={{ y: 6, duration: 180 }}>
              <Segmented label="Style" stretch value={style} onchange={setStyle}
                options={([['none', 'Aucun'], ['light', 'Léger'], ['natural', 'Naturel'], ['strong', 'Lourd']] as const).map(([value, l]) => ({ value, label: tr(l), hint: noteOf(...STYLES[value]) }))} />
            </div>
          {/if}
        </div>
      </section>

      <section class="col">
        <SectionCard flush class="rows card d2">
          <div class="row">
            <div class="name">{tr('Bouton de la souris')}</div>
            <Segmented label={tr('Bouton de la souris')} stretch value={cfg.button} onchange={(v) => (cfg.button = v)}
              options={[{ value: 'left', label: tr('Gauche') }, { value: 'middle', label: tr('Milieu') }, { value: 'right', label: tr('Droit') }]} />
          </div>
          <div class="row inline">
            <div><div class="name">{tr('Double clic')}</div></div>
            <ToggleSwitch checked={cfg.double} onToggle={(v) => (cfg.double = v)} ariaLabel={tr('Double clic')} disabled={running} />
          </div>
          <div class="row">
            <div class="row inline" style="padding:0;border:0">
              <div class="name">{tr('Maintenir pour cliquer')}<span class="info" tabindex="0" role="img" data-tip={tr("Le clic tourne tant que tu maintiens le raccourci ou le bouton de la souris, et s'arrête dès que tu le relâches.")} aria-label={tr("Le clic tourne tant que tu maintiens le raccourci ou le bouton de la souris, et s'arrête dès que tu le relâches.")}>i</span></div>
              <ToggleSwitch checked={hold} onToggle={(v) => (hold = v)} ariaLabel={tr('Cliquer uniquement tant que le raccourci ou le bouton de la souris est maintenu')} />
            </div>
            {#if hold}
              <div transition:slide={{ duration: 280, easing: cubicOut }}>
                <Segmented label={tr('Ce qu’on maintient')} stretch value={holdBy} onchange={(v) => (holdBy = v)}
                  options={[{ value: 'key', label: tr('Le raccourci') }, { value: 'mouse', label: tr('Le bouton de la souris') }]} />
              </div>
            {/if}
          </div>
          <div class="row">
            <AppFilter bind:mode={cfg.appMode} bind:apps={cfg.apps} disabled={running} />
          </div>
          <div class="row">
            <div class="rhead"><div class="name">{tr('Répétition')}</div>
            <Segmented label={tr('Répétition')} stretch value={cfg.repeat === null ? 'inf' : 'n'}
              onchange={(v) => (cfg.repeat = v === 'inf' ? null : 1)}
              options={[{ value: 'inf', label: tr("Jusqu'à l'arrêt") }, { value: 'n', label: tr('Nombre de fois') }]} /></div>
            {#if cfg.repeat !== null}
              <div transition:slide={{ duration: 280, easing: cubicOut }}>
                <FormInput type="number" ariaLabel={tr('Nombre de répétitions')} bind:value={cfg.repeat} disabled={running} />
              </div>
            {/if}
          </div>
          <div class="row">
            <div class="rhead"><div class="name">{tr('Où cliquer')}</div>
            <Segmented label={tr('Position')} stretch value={cfg.fixed ? 'fixed' : 'current'} onchange={(v) => (cfg.fixed = v === 'fixed')}
              options={[{ value: 'current', label: tr('Sous le curseur') }, { value: 'fixed', label: tr('Position fixe') }]} /></div>
            {#if cfg.fixed}
              <div class="where" transition:slide={{ duration: 280, easing: cubicOut }}>
                <div class="screen" style="aspect-ratio:{shot ? shot.w / shot.h : 104 / 64};{shot ? `background-image:url(${shot.url})` : ''}"><i style="left:{dot.x}%;top:{dot.y}%"></i></div>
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
                    <Button variant="secondary" size="sm" onclick={pick} disabled={running}><Icon name="pin" size={14} />{tr('Capturer le point')}</Button>
                    <button class="ghost" onclick={() => (editPos = !editPos)}>{editPos ? 'OK' : tr('Modifier')}</button>
                  </div>
                </div>
              </div>
            {/if}
          </div>
        </SectionCard>
      </section>
  </main>
  <main class="page rail" inert={tab !== 'macro'}>
      <section class="mlist card d0" aria-label={tr('Mes macros')}>
        <b class="ic"><Icon name="code" size={16} />{tr('Mes macros')}</b>
        {#each macros as m (m.id)}
          <button class="mitem" class:on={m.id === sel} onclick={() => (sel = m.id)}>
            {#if m.emoji}<i class="memo">{m.emoji}</i>{/if}
            <span><b>{m.name || tr('Sans nom')}</b><small>{tr(m.steps.length > 1 ? '{0} actions' : '{0} action', m.steps.length)}</small></span>
            <kbd>{keyName(m.key)}</kbd>
          </button>
        {/each}
        <div class="grow"></div>
        <button class="dashed" onclick={addMacro} disabled={running}><Icon name="plus" size={15} />{tr('Nouvelle macro')}</button>
      </section>

      {#if cur}
      <section class="editor card d1">
        {#if appFor}
          <div class="appick" transition:fly={{ y: 8, duration: 220, easing: cubicOut }}>
            <div class="ehead">
              <b class="grow">{tr('Choisir une application')}</b>
              <button class="ibtn" aria-label={tr('Fermer')} onclick={() => (appFor = null)}><Icon name="cross" size={14} /></button>
            </div>
            <input class="ainp srch" placeholder={tr('Rechercher parmi les applications installées')} aria-label={tr('Rechercher')} bind:value={appQuery} />
            <div class="alist">
              {#if !apps}<div class="empty">{tr('Recherche des applications…')}</div>
              {:else}
                {#each shownApps as [name, path] (path)}
                  <button onclick={() => chooseApp(path)}><AppIcon path={path} size={18} />{name}</button>
                {:else}<div class="empty">{tr('Aucune application trouvée. Utilise « Parcourir… ».')}</div>{/each}
              {/if}
            </div>
          </div>
        {/if}
        <div class="ehead">
          <input class="memoin" maxlength="2" placeholder="🙂" aria-label={tr('Emoji de la macro')} title={tr('Emoji de la macro')} bind:value={cur.emoji} disabled={running} />
          <input class="mname" aria-label={tr('Nom de la macro')} bind:value={cur.name} maxlength="30" disabled={running} />
          <span class="klabel">{tr('Touche')}</span>
          {@render keycap('m:' + cur.id, cur.key)}
          <button class="ibtn" aria-label={tr('Supprimer la macro')} title={tr('Supprimer la macro')} onclick={() => removeMacro(cur.id)} disabled={running || macros.length < 2}><Icon name="trash" size={15} /></button>
        </div>
        {#if hkErr}<div class="err">{hkErr}</div>{/if}

        <div class="acts">
          {#each cur.steps as a, i (a)}
            <div class="act" transition:slide={{ duration: 280, easing: cubicOut }}>
              <span class="tag" title={tr(ACTS[a.type].label)}><Icon name={ACTS[a.type].icon} size={15} /></span>
              {#if a.type === 'click'}
                <span class="lbl">{tr('Clic')}</span>
                <input class="ainp num" type="number" aria-label="X" bind:value={a.x} disabled={running} />
                <input class="ainp num" type="number" aria-label="Y" bind:value={a.y} disabled={running} />
                <select class="ainp" aria-label={tr('Bouton')} bind:value={a.button} disabled={running}>
                  <option value="left">{tr('Gauche')}</option><option value="middle">{tr('Milieu')}</option><option value="right">{tr('Droit')}</option>
                </select>
              {:else if a.type === 'wait'}
                <span class="lbl">{tr('Attendre')}</span>
                <input class="ainp num" type="number" min="1" aria-label={tr('Durée (ms)')} bind:value={a.ms} disabled={running} /><span class="unit">ms</span>
              {:else if a.type === 'text'}
                <input class="ainp grow" placeholder={tr('Texte à écrire')} aria-label={tr('Texte')} bind:value={a.text} disabled={running} />
                <span class="chk">{tr('Entrée')}<ToggleSwitch size="sm" checked={a.enter} onToggle={(v) => (a.enter = v)} ariaLabel={tr('Entrée')} disabled={running} /></span>
              {:else if a.type === 'key'}
                <span class="lbl">{tr('Touche')}</span>
                {@render keycap('s:' + i, a.combo)}
              {:else}
                <AppIcon path={a.path} />
                <input class="ainp grow" placeholder={tr('Programme, fichier ou lien')} aria-label={tr('Application')} bind:value={a.path} disabled={running} />
                <button class="pillbtn" onclick={() => openApps(a)} disabled={running}>{tr('Applications')}</button>
                <button class="pillbtn" onclick={() => browse(a)} disabled={running}>{tr('Parcourir…')}</button>
              {/if}
              <span class="grow"></span>
              <button class="ibtn dim" aria-label={tr('Supprimer l’action {0}', i + 1)} onclick={() => cur.steps.splice(i, 1)} disabled={running}><Icon name="cross" size={13} /></button>
            </div>
          {:else}
            <div class="empty">{tr('Aucune action. Ajoute un clic, du texte, une touche ou une application.')}</div>
          {/each}
        </div>

        <div class="efoot">
          <div class="addwrap">
            <button class="dashed pill" aria-expanded={amenu} onclick={() => (amenu = !amenu)} disabled={running}><Icon name="plus" size={15} />{tr('Ajouter une action')}</button>
            {#if amenu}
              <div class="amenu" transition:fly={{ y: 6, duration: 220, easing: cubicOut }}>
                <button onclick={() => addAct('click')}><Icon name="pin" size={15} />{tr('Clic sur l’écran')}</button>
                <button onclick={() => addAct('timer')}><Icon name="pin" size={15} />{tr('Point dans 3 s')}</button>
                <button onclick={() => addAct('wait')}><Icon name="clock" size={15} />{tr('Attente')}</button>
                <button onclick={() => addAct('text')}><Icon name="pen" size={15} />{tr('Écrire du texte')}</button>
                <button onclick={() => addAct('key')}><Icon name="code" size={15} />{tr('Touche ou raccourci')}</button>
                <button onclick={() => addAct('launch')}><Icon name="grid" size={15} />{tr('Lancer une application')}</button>
              </div>
            {/if}
          </div>
          <div class="rep">
            <span class="chk" title={tr("Tourne tant que la touche de la macro est maintenue, et s'arrête dès qu'elle est relâchée.")}>{tr('Maintenir pour lancer')}<ToggleSwitch size="sm" checked={!!cur.hold} onToggle={(v) => (cur.hold = v)} ariaLabel={tr('Maintenir pour lancer')} disabled={running} /></span>
            {#if cur.mode === 'n'}<input class="ainp num" type="number" min="1" aria-label={tr('Nombre de fois')} bind:value={cur.n} disabled={running} />{/if}
            <Segmented label={tr('Répétition')} value={cur.mode} onchange={(v) => (cur.mode = v)}
              options={[{ value: 'once', label: tr('Une fois') }, { value: 'loop', label: tr('En boucle') }, { value: 'n', label: tr('Nombre de fois') }]} />
          </div>
        </div>
      </section>
      {/if}
  </main>
  <main class="page" inert={tab !== 'test'}>
      <section class="col">
        <div class="pad card d0" role="button" tabindex="-1" aria-label={tr('Zone de test des clics')}
          onpointerdown={hit} oncontextmenu={(e) => e.preventDefault()} class:live={running}>
          {#each ripples as r (r.id)}
            <i class="ripple" style="left:{r.x}px;top:{r.y}px" onanimationend={() => (ripples = ripples.filter((x) => x.id !== r.id))}></i>
          {/each}
          <div class="padtxt">
            <strong class="tnum">{clicks}</strong>
            <span>{tr(clicks === 1 ? 'clic reçu' : 'clics reçus')}</span>
          </div>
          <p>{tr('Cliquez ici, ou placez le curseur sur la zone puis appuyez sur {0}.', keyName(hk.clic))}</p>
        </div>
      </section>

      <section class="col">
        <SectionCard class="card chart d1">
          <div class="chead"><span class="name">{tr('Intervalle entre les clics')}</span>
            <button class="ghost" onclick={reset} disabled={!clicks}>{tr('Réinitialiser')}</button></div>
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
              <span class="ymean tnum" style="top:{(curve.mean / H) * 100}%">{tr('moy. {0} ms', Math.round(st?.mean ?? 0))}</span>
            {:else}
              <div class="empty">{tr('Cliquez au moins deux fois pour voir la courbe.')}</div>
            {/if}
          </div>
        </SectionCard>

        <div class="stats card d2">
          <div><span>{tr('Débit réel')}</span><b class="tnum">{st ? fr(st.cps) : '–'}<small> {tr('clics/s')}</small></b></div>
          <div><span>{tr('Régularité (écart-type)')}</span><b class="tnum">{st ? '± ' + Math.round(st.sd) : '–'}<small> ms</small></b></div>
          <div><span>{tr('Plus court')}</span><b class="tnum">{st ? Math.round(st.min) : '–'}<small> ms</small></b></div>
          <div><span>{tr('Plus long')}</span><b class="tnum">{st ? Math.round(st.max) : '–'}<small> ms</small></b></div>
        </div>
      </section>
  </main>
  </div></div>

  <footer class="dock" inert={prefs}>
    <span class="sum tnum">
      {#if tab === 'macro' && cur}{cur.name} · {tr(cur.steps.length > 1 ? '{0} actions' : '{0} action', cur.steps.length)}
      {:else if tab === 'test'}{tr('Cible {0} clics/s · mesuré {1} clics/s', rate ? fr(rate) : '–', st ? fr(st.cps) : '–')}
      {:else}<b>{tr(MOUSE[['left', 'middle', 'right'].indexOf(cfg.button)])}</b> · {rateLabel}<br>{cfg.intervalJitter ? tr('variation ± {0} %', cfg.intervalJitter) : tr('intervalle régulier')} · {cfg.fixed ? `X ${cfg.x} · Y ${cfg.y}` : tr('sous le curseur')}{/if}
    </span>
    <div class="hkwrap">
      <button class="go" class:stop={running} onclick={() => toggle(target)}>
        {tr(running ? 'Arrêter' : 'Démarrer')} <kbd>{keyName(tab === 'macro' && cur ? cur.key : hk.clic)}</kbd>
        {#if tab !== 'macro'}
          <span class="chev" role="button" tabindex="0" aria-label={tr('Touche du clic')} data-tip={tr('Changer la touche de démarrage')} aria-expanded={menu}
            onclick={(e) => { e.stopPropagation(); menu = !menu; }} onkeydown={(e) => e.key === 'Enter' && (e.stopPropagation(), (menu = !menu))}>
            <svg viewBox="0 0 12 12"><path d="M2.5 7.5L6 4l3.5 3.5" /></svg>
          </span>
        {/if}
      </button>
      {#if menu && tab !== 'macro'}
        <div class="hkmenu" transition:fly={{ y: 6, duration: 220, easing: cubicOut }}>
          {#if hkErr}<div class="hint">{hkErr}</div>{/if}
          <div class="hkrow"><span>{tr('Touche')}</span>{@render keycap('clic', hk.clic)}</div>
        </div>
      {/if}
    </div>
  </footer>
</div>
{/if}

<Modal bind:open={newsOpen} title={tr("Nouveautés")} size="md">
  {#each news as n (n.v)}
    <section class="news">
      <h3>{tr('Version {0}', n.v)}<small>{n.date}</small></h3>
      <ul>{#each n.items as it}{@const t = tagOf(it)}<li><span class="tag {t.k}">{tr(t.label)}</span><span>{t.text}</span></li>{/each}</ul>
    </section>
  {/each}
</Modal>
