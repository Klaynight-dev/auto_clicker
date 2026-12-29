// État partagé entre les composants : réglages enregistrés (S), état passager de l'interface (ui) et ce qui en découle.
import { invoke } from '@tauri-apps/api/core';
import { legacy, newMacro, repeatOf, type Macro } from './macros';
import { L, tr, localeTag } from './i18n.svelte';
import { DEFAULTS, withDefaults, settingsKey, bgState, addBg, type Cfg, type Profile } from './settings';
import { bgForget } from './bg';
export type { Profile };

export const S = $state({ cfg: withDefaults() } as {
  cfg: Cfg;
  macros: Macro[];
  sel: string;
  hk: { clic: string };
  corner: string;
  profiles: Profile[];
  active: string | null;
  tray: boolean;
  hold: boolean; // maintenu = clique, relâché = s'arrête
  holdBy: 'key' | 'mouse'; // ce qu'on maintient : le raccourci, ou le bouton de la souris choisi
  theme: 'auto' | 'light' | 'dark';
  seen: string | undefined;
  bg: string; // image de fond : nom de fichier gardé par Rust (data URL tant qu'une ancienne image n'est pas reprise)
  bgOn: boolean; // « Image » choisie ; « Aucun » garde `bg`
  bgHistory: string[];
  slide: boolean; // diaporama de l'historique
  slideSec: number;
  wall: boolean; // le fond d'écran de Windows, à la place de l'image
  bgDim: number; // % d'assombrissement par-dessus
});

export const ui = $state({
  tab: 'clic' as 'clic' | 'macro' | 'test',
  running: false,
  runningMacro: null as string | null,
  prog: null as [number, number] | null, // [index d'action, tour] de la macro en cours
  capturing: null as string | null, // 'clic' | 'm:<id>' (touche d'une macro) | 's:<n>' (action « touche » de la macro courante)
  hkErr: '',
  menu: false, // popover de la touche du clic
  pmenu: false, // menu des profils
  amenu: false, // menu « Ajouter une action »
  countdown: 0, // secondes avant le départ différé
  recording: false,
  notice: '', // pourquoi ça s'est arrêté, ou ce qui vient de se passer
  fg: null as string | null, // dernier programme au premier plan (hors l'appli)
  base: '', // sans profil actif : l'état de référence pour « modifications non enregistrées »
});

// Lu au montage de l'appli et pas à l'import. `file` : le fichier de données, qui fait foi ; le localStorage est la copie de secours.
export function load(file: string | null = null) {
  const saved = JSON.parse(file || (localStorage.getItem('ac') ?? '{}'));
  const first: Macro[] = saved.macros ?? [newMacro('Macro 1', saved.hk?.macro ?? '', legacy(saved.steps))];
  Object.assign(S, {
    macros: first,
    sel: saved.sel ?? first[0].id,
    hk: { clic: saved.hk?.clic ?? 'F1' },
    corner: saved.corner ?? 'br',
    profiles: (saved.profiles ?? []).map((p: any) => ({ name: p.name, apps: p.apps ?? [], cfg: withDefaults(p.cfg), macros: p.macros ?? [newMacro('Macro 1', '', legacy(p.steps))] })),
    active: saved.active ?? null,
    // Préférences : fermer la fenêtre la garde-t-elle dans la zone de notification (icône + menu), ou quitte-t-elle l'appli ?
    tray: saved.tray ?? true,
    hold: saved.hold ?? false,
    holdBy: saved.holdBy ?? 'key',
    // Thème : Auto suit Windows ; Clair/Sombre forcent la palette (data-theme, lu par app.css).
    theme: saved.theme ?? 'auto',
    seen: saved.seen,
    ...bgState(saved),
    wall: saved.wall ?? false,
    bgDim: saved.bgDim ?? 55,
  });
  L.pref = saved.lang ?? L.pref;
  // Sans réglages enregistrés (ancienne version), on reprend ceux du profil actif : sinon il paraîtrait modifié.
  Object.assign(S.cfg, withDefaults(saved.cfg ?? activeProfile()?.cfg));
  ui.base = currentKey();
  migrateBg();
  return saved;
}
export function save() {
  const { cfg, macros, sel, hk, corner, profiles, active, tray, hold, holdBy, theme, seen, bg, bgOn, bgHistory, slide, slideSec, wall, bgDim } = S;
  const json = JSON.stringify({ cfg, macros, sel, hk, corner, profiles, active, tray, hold, holdBy, theme, seen, bg, bgOn, bgHistory, slide, slideSec, wall, bgDim, lang: L.pref });
  try { localStorage.setItem('ac', json); } catch { /* quota : le fichier de préférences suffit */ } // copie de secours si le fichier est inaccessible
  invoke('save_store', { data: json }).catch(() => {});
}

// ── Images de fond ──
/** Les data URL d'une ancienne version deviennent des fichiers ; en cas d'échec elles restent telles quelles. */
async function migrateBg() {
  for (const old of S.bgHistory.filter((x) => x.startsWith('data:'))) {
    try {
      const name = await invoke<string>('bg_import', { data: old });
      S.bgHistory = [...new Set(S.bgHistory.map((x) => (x === old ? name : x)))];
      if (S.bg === old) S.bg = name;
    } catch { /* gardée : on réessaiera au prochain lancement */ }
  }
}
export function chooseBg(name: string) {
  const { history, dropped } = addBg(S.bgHistory, name);
  S.bgHistory = history;
  S.bg = name;
  dropped.forEach(bgForget);
}
export function removeBg(name: string) {
  S.bgHistory = S.bgHistory.filter((x) => x !== name);
  if (S.bg === name) S.bg = S.bgHistory[0] ?? '';
  bgForget(name);
}

export const cur = () => S.macros.find((m) => m.id === S.sel) ?? S.macros[0];

export const fr = (n: number) => n.toLocaleString(localeTag(), { maximumFractionDigits: 1, useGrouping: false });
export const MOUSE = ['Clic gauche', 'Clic milieu', 'Clic droit', 'Souris 4', 'Souris 5']; // numéros de `button` des événements souris
export const keyName = (k: string) =>
  k ? k.split('+').map((p) => (/^Mouse\d$/.test(p) ? tr(MOUSE[+p[5]]) : p.replace(/Key|Digit/, '').replace(/^(ctrl|alt|shift)$/, (m) => m[0].toUpperCase() + m.slice(1)))).join('+') : '—';

// Une seule exécution à la fois : « clic » ou l'id d'une macro.
export const toggle = (target: string = 'clic') => {
  if (ui.running) return invoke('stop');
  if (ui.recording) return;
  ui.prog = null;
  ui.notice = '';
  if (target === 'clic') {
    ui.runningMacro = null;
    // Maintenu = réaction immédiate : pas de départ différé.
    return invoke('start', { cfg: { ...$state.snapshot(S.cfg), steps: [], ...(S.hold && { startDelayMs: 0 }) } });
  }
  const m = S.macros.find((x) => x.id === target);
  if (!m?.steps.length) return;
  ui.runningMacro = m.id;
  return invoke('start', { cfg: { ...$state.snapshot(S.cfg), repeat: repeatOf(m), steps: $state.snapshot(m.steps), ...(m.hold && { startDelayMs: 0 }) } });
};

export const msOf = (c: typeof cfg) => ((c.hours * 60 + c.mins) * 60 + c.secs) * 1000 + c.millis;
// Lecture de l'intervalle total : le chiffre que l'utilisateur veut vraiment voir.
export const totalMs = () => msOf(S.cfg);
export const readout = () => {
  const ms = totalMs();
  if (ms < 1000) return `${ms} ms`;
  const s = ms / 1000;
  if (s < 60) return `${+s.toFixed(2)} s`;
  const [h, m, sec] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60), Math.round(s % 60)];
  return [h && `${h} h`, m && `${m} min`, sec && `${sec} s`].filter(Boolean).join(' ');
};
export const rate = () => (totalMs() > 0 ? (S.cfg.double ? 2000 : 1000) / totalMs() : 0);

// ── Profils : un réglage complet (clic + macros) sous un nom ──
export const activeProfile = () => S.profiles.find((p) => p.name === S.active);
const currentKey = () => settingsKey(S.cfg, S.macros);
export const dirty = () => {
  const p = activeProfile();
  return currentKey() !== (p ? settingsKey(p.cfg, p.macros) : ui.base);
};
export function saveProfile(name: string) {
  const i = S.profiles.findIndex((p) => p.name === name);
  const p: Profile = { name, apps: i >= 0 ? S.profiles[i].apps : [], cfg: $state.snapshot(S.cfg) as Cfg, macros: $state.snapshot(S.macros) as Macro[] };
  if (i >= 0) S.profiles[i] = p; else S.profiles.push(p);
  S.active = name;
}
export function loadProfile(p: Profile) {
  Object.assign(S.cfg, withDefaults($state.snapshot(p.cfg) as Cfg));
  S.macros = $state.snapshot(p.macros) as Macro[];
  if (!S.macros.some((m) => m.id === S.sel)) S.sel = S.macros[0]?.id ?? '';
  S.active = p.name;
}
export function deleteProfile(name: string) {
  S.profiles = S.profiles.filter((p) => p.name !== name);
  if (S.active === name) { S.active = null; ui.base = currentKey(); }
}
/** Bascule vers le profil lié à `exe`, seulement si rien ne serait perdu : les réglages actuels sont déjà dans un profil. */
export function autoSwitch(exe: string) {
  const p = S.profiles.find((x) => x.apps?.includes(exe));
  if (!p || p.name === S.active) return;
  if (S.active ? dirty() : !S.profiles.some((x) => settingsKey(x.cfg, x.macros) === currentKey())) return;
  loadProfile(p);
  ui.notice = tr('Profil « {0} » activé pour {1}', p.name, exe);
}

// ── Enregistreur : les gestes réels de l'utilisateur, ajoutés à la macro courante ──
let recInto = '', stopping = false;
export async function startRecording() {
  if (ui.running || ui.recording) return;
  ui.notice = '';
  recInto = cur().id;
  try { await invoke('record_start'); ui.recording = true; } catch { ui.notice = tr("Impossible de démarrer l'enregistrement."); }
}
export async function stopRecording() {
  if (stopping) return;
  stopping = true;
  try {
    const acts = await invoke<Macro['steps']>('record_stop');
    (S.macros.find((m) => m.id === recInto) ?? cur()).steps.push(...acts);
    if (!acts.length) ui.notice = tr('Rien n’a été enregistré.');
  } finally {
    ui.recording = false; // après l'ajout : aucune bascule de profil entre-temps
    stopping = false;
  }
}
/** Évènement `recording` : un arrêt qu'on n'a pas demandé (fenêtre fermée) perd ce qui était enregistré. */
export function onRecording(on: boolean) {
  if (on || stopping || !ui.recording) return;
  ui.recording = false;
  ui.notice = tr('Enregistrement abandonné : la fenêtre a été fermée.');
}
