// Réglages par défaut, comparaison « modifié ou non » et lecture des fichiers importés. Sans Svelte : vérifié par settings.check.ts.
import { BLANK, type Act, type Macro } from './macros.ts';

export const DEFAULTS = {
  hours: 0, mins: 0, secs: 0, millis: 133,
  button: 'left', double: false,
  repeat: null as number | null,
  fixed: false, x: 0, y: 0,
  intervalJitter: 20, posJitter: 2, pauses: true,
  appMode: 'off' as 'off' | 'white' | 'black', apps: [] as string[], // clique seulement dans (white) / jamais dans (black) ces programmes
  durationMs: null as number | null, // arrêt après cette durée (null = jamais)
  startDelayMs: 0,
  emergencyStop: true, // pousser la souris dans un coin de l'écran arrête tout
};
export type Cfg = typeof DEFAULTS;
export type Profile = { name: string; cfg: Cfg; macros: Macro[]; apps?: string[] }; // apps : programmes (exe) qui activent le profil

/** Les réglages d'une ancienne version reçoivent les nouvelles clés ; la copie ne partage rien avec l'original. */
export const withDefaults = (c: Partial<Cfg> = {}): Cfg => ({ ...DEFAULTS, ...c, apps: [...(c.apps ?? [])] });

/** Empreinte des réglages : deux états identiques pour l'utilisateur donnent la même chaîne. */
export const settingsKey = (cfg: Partial<Cfg>, macros: Macro[]) =>
  JSON.stringify([withDefaults(cfg), macros.map((m) => ({ ...m, hold: !!m.hold, emoji: m.emoji ?? '' }))], (_, v) =>
    v && typeof v === 'object' && !Array.isArray(v) ? Object.fromEntries(Object.entries(v).sort()) : v);

// ── Import : le fichier vient d'on ne sait où. Tout est vérifié et recopié champ par champ, le reste est refusé. ──
export const FILE_VERSION = 1;
const MAX_STEPS = 20_000; // au total : la fenêtre de confirmation les affiche toutes

type Check = (v: unknown) => any;
const fail = (): never => { throw new Error('invalid'); };
const int = (min: number, max: number): Check => (v) => (Number.isInteger(v) && (v as number) >= min && (v as number) <= max ? v : fail());
const str = (max: number): Check => (v) => (typeof v === 'string' && v.length <= max ? v : fail());
const bool: Check = (v) => (typeof v === 'boolean' ? v : fail());
const one = (...list: string[]): Check => (v) => (list.includes(v as string) ? v : fail());
const list = (item: Check, max: number): Check => (v) => (Array.isArray(v) && v.length <= max ? v.map(item) : fail());
const orNull = (c: Check): Check => (v) => (v === null ? null : c(v));
const object = (v: unknown, keys: string[]): Record<string, unknown> =>
  v && typeof v === 'object' && !Array.isArray(v) && Object.keys(v).every((k) => keys.includes(k)) ? (v as Record<string, unknown>) : fail();

const coord = int(-100_000, 100_000), time = int(0, 86_400_000), button = one('left', 'middle', 'right');
const STEP: Record<Act['type'], Record<string, Check>> = {
  click: { x: coord, y: coord, button },
  wait: { ms: time },
  text: { text: str(10_000), enter: bool },
  key: { combo: (v) => (/^((ctrl|alt|shift)\+)*[A-Za-z0-9]{0,20}$/.test(str(60)(v)) ? v : fail()) },
  launch: { path: str(2000) },
  scroll: { x: coord, y: coord, dx: int(-100, 100), dy: int(-100, 100) },
  drag: { x: coord, y: coord, x2: coord, y2: coord, button, ms: time },
  move: { x: coord, y: coord },
  waitcolor: { x: coord, y: coord, color: (v) => (/^#[0-9a-f]{6}$/i.test(str(7)(v)) ? (v as string).toLowerCase() : fail()), tolerance: int(0, 255), timeout: time },
};
const step: Check = (v) => {
  const type = (v as { type?: string })?.type as Act['type'];
  if (!Object.hasOwn(BLANK, type)) fail();
  const o = object(v, ['type', ...Object.keys(STEP[type])]);
  return { type, ...Object.fromEntries(Object.entries(STEP[type]).map(([k, check]) => [k, check(o[k])])) };
};

const uint = int(0, 4_000_000_000), ms = (v: unknown) => (v === null ? 0 : uint(v)); // champ vidé à la main = 0
const CFG: Record<keyof Cfg, Check> = {
  hours: ms, mins: ms, secs: ms, millis: ms, button, double: bool, repeat: orNull(uint), fixed: bool,
  x: (v) => (v === null ? 0 : coord(v)), y: (v) => (v === null ? 0 : coord(v)),
  intervalJitter: int(0, 100), posJitter: int(0, 1000), pauses: bool,
  appMode: one('off', 'white', 'black'), apps: list(str(500), 200),
  durationMs: orNull(uint), startDelayMs: ms, emergencyStop: bool,
};
const cfg: Check = (v) => {
  const o = object(v, Object.keys(CFG));
  const out = withDefaults(Object.fromEntries(Object.entries(o).map(([k, x]) => [k, CFG[k as keyof Cfg](x)])) as Partial<Cfg>);
  out.emergencyStop = true; // un fichier ne désactive pas la sécurité
  return out;
};

const newId = () => Math.random().toString(36).slice(2, 8);

/** Lève une erreur si le fichier n'a pas exactement la forme attendue. Les touches liées ne sont jamais reprises. */
export function parseImport(text: string): { profiles: Profile[]; macros: Macro[] } {
  let steps = 0;
  const macro: Check = (v) => {
    const o = object(v, ['id', 'hold', 'emoji', 'name', 'key', 'mode', 'n', 'steps']);
    const acts: Act[] = list(step, MAX_STEPS)(o.steps);
    if ((steps += acts.length) > MAX_STEPS) fail();
    return {
      id: newId(), hold: o.hold === undefined ? false : bool(o.hold), emoji: o.emoji === undefined ? '' : str(16)(o.emoji), name: str(60)(o.name),
      key: '', mode: one('once', 'loop', 'n')(o.mode), n: o.n === null ? 1 : int(0, 1_000_000)(o.n), steps: acts,
    } satisfies Macro;
  };
  const profile: Check = (v) => {
    const o = object(v, ['name', 'cfg', 'macros', 'apps']);
    const name = str(30)(o.name).trim() || fail();
    return { name, cfg: cfg(o.cfg), macros: list(macro, 100)(o.macros), apps: o.apps === undefined ? [] : list(str(260), 100)(o.apps).map((a: string) => a.toLowerCase()) };
  };
  const o = object(JSON.parse(text), ['autoClicker', 'profiles', 'macros']);
  if (o.autoClicker !== FILE_VERSION) fail();
  const out = { profiles: list(profile, 100)(o.profiles ?? []), macros: list(macro, 100)(o.macros ?? []) };
  return out.profiles.length || out.macros.length ? out : fail();
}

// ── Images de fond : des noms de fichiers gérés par Rust (une ancienne version gardait l'image elle-même, en data URL). ──
export const BG_MAX = 20;
/** Image affichée, choix « Image » et historique ; « Aucun » n'oublie rien. */
export function bgState(saved: { bg?: string; bgOn?: boolean; bgHistory?: string[]; slide?: boolean; slideSec?: number }) {
  const bg = saved.bg ?? '';
  return { bg, bgOn: saved.bgOn ?? !!bg, bgHistory: saved.bgHistory ?? (bg ? [bg] : []), slide: saved.slide ?? false, slideSec: saved.slideSec ?? 60 };
}
/** La nouvelle image en tête (une image déjà là garde sa place) ; `dropped` : celles qui sortent de l'historique. */
export function addBg(history: string[], name: string) {
  const all = history.includes(name) ? history : [name, ...history];
  return { history: all.slice(0, BG_MAX), dropped: all.slice(BG_MAX) };
}

/** Nom libre : « Jeu », puis « Jeu (2) »… Un import n'écrase rien. */
export function freeName(name: string, taken: string[]) {
  let out = name;
  for (let i = 2; taken.includes(out); i++) out = `${name.slice(0, 25)} (${i})`;
  return out;
}
