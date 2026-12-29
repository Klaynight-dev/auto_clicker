// Macros : chacune a sa touche et sa liste d'actions.
export type Act =
  | { type: 'click'; x: number; y: number; button: string }
  | { type: 'wait'; ms: number }
  | { type: 'text'; text: string; enter: boolean }
  | { type: 'key'; combo: string }
  | { type: 'launch'; path: string }
  | { type: 'scroll'; x: number; y: number; dx: number; dy: number } // crans ; dy > 0 descend
  | { type: 'drag'; x: number; y: number; x2: number; y2: number; button: string; ms: number }
  | { type: 'move'; x: number; y: number }
  | { type: 'waitcolor'; x: number; y: number; color: string; tolerance: number; timeout: number }; // timeout 0 = attend sans fin
export type Macro = { id: string; hold?: boolean; emoji?: string; name: string; key: string; mode: 'once' | 'loop' | 'n'; n: number; steps: Act[] };
const uid = () => Math.random().toString(36).slice(2, 8);
// Anciennes étapes {x, y, button, delay} → un clic suivi d'une attente.
export const legacy = (steps: any[] = []): Act[] =>
  steps.flatMap((s) => ('type' in s ? [s] : [{ type: 'click', x: s.x, y: s.y, button: s.button } as Act, { type: 'wait', ms: s.delay } as Act]));
export const newMacro = (name: string, key = '', steps: Act[] = []): Macro => ({ id: uid(), emoji: '', name, key, mode: 'once', n: 5, steps });
export const ACTS = {
  click: { icon: 'pin', label: 'Clic' },
  wait: { icon: 'clock', label: 'Attente' },
  text: { icon: 'pen', label: 'Texte' },
  key: { icon: 'code', label: 'Touche' },
  launch: { icon: 'grid', label: 'Application' },
  scroll: { icon: 'mouseM', label: 'Molette' },
  drag: { icon: 'tr', label: 'Glisser' },
  move: { icon: 'br', label: 'Déplacer' },
  waitcolor: { icon: 'clock', label: 'Attendre une couleur' },
} as const;
export const BLANK = {
  click: { type: 'click', x: 0, y: 0, button: 'left' }, move: { type: 'move', x: 0, y: 0 },
  scroll: { type: 'scroll', x: 0, y: 0, dx: 0, dy: 3 }, drag: { type: 'drag', x: 0, y: 0, x2: 0, y2: 0, button: 'left', ms: 300 },
  waitcolor: { type: 'waitcolor', x: 0, y: 0, color: '#ffffff', tolerance: 10, timeout: 10000 },
  wait: { type: 'wait', ms: 250 }, text: { type: 'text', text: '', enter: false },
  key: { type: 'key', combo: '' }, launch: { type: 'launch', path: '' },
} as const;
export const repeatOf = (m: Macro) => (m.hold ? null : m.mode === 'once' ? 1 : m.mode === 'loop' ? null : Math.max(1, m.n || 1));
