// Fenêtre réduite (épinglée) et capture d'un point : la capture réduit la fenêtre le temps du choix.
import { invoke } from '@tauri-apps/api/core';
import { S, ui } from './state.svelte';

type Shot = { url: string; x: number; y: number; w: number; h: number };
export const pin = $state({
  pinned: false,
  pinning: false, // la punaise s'enfonce
  picking: null as 'click' | 'timer' | 'screen' | null, // capture d'un point : la fenêtre se réduit comme en mode épinglé
  arming: 0, // secondes restantes avant la capture d'un point
  // Capture de l'écran (sans la fenêtre de l'appli) prise au moment du choix : elle sert d'aperçu de l'endroit où ça va cliquer.
  shot: null as Shot | null,
});

// La punaise s'enfonce, puis la fenêtre se réduit : le geste se voit avant le changement.
export const goPin = () => { pin.pinning = true; setTimeout(() => { setPin(true); pin.pinning = false; }, 280); };
export const setPin = (on: boolean, c = S.corner) => {
  S.corner = c;
  pin.pinned = on;
  ui.menu = false;
  invoke('pin', { on, corner: c });
};

let timer: ReturnType<typeof setInterval>, again: ReturnType<typeof setTimeout>;
let pickCfg = false, keepCorner = '';
type Point = [number, number];
// Ce qu'on fait du point choisi. Renvoie true si un second point suit (glisser).
type Then = (p: Point) => unknown;
let then: Then | null = null;

/** Choix d'un point : « click » avale le prochain clic, « timer » lit le curseur après 3 s. */
export function capture(mode: 'click' | 'timer', done: Then) {
  then = done;
  pin.picking = mode;
  setPin(true);
  if (mode === 'click') return invoke('pick_click');
  pin.arming = 3;
  timer = setInterval(async () => {
    if (--pin.arming > 0) return;
    endPick(await invoke<Point | null>('cursor'));
  }, 1000);
}
/** Second point : on attend que le bouton du premier clic soit relâché avant de réarmer la capture. */
export function captureNext(done: Then) {
  then = done;
  again = setTimeout(() => invoke('pick_click'), 600); // shortcut: un clic tenu plus de 600 ms ferait rater le second point
  return true;
}
export async function endPick(p?: Point | null) {
  clearInterval(timer);
  clearTimeout(again);
  // Après un clic réussi on laisse la capture avaler aussi le relâchement : elle se retire seule.
  if (!p || pin.picking !== 'click') invoke('cancel_pick');
  const done = then;
  then = null;
  if (p && pickCfg) [S.cfg.x, S.cfg.y, S.cfg.fixed] = [p[0], p[1], true];
  // Avant de rouvrir la fenêtre : elle pourrait recouvrir le point dont on lit la couleur.
  else if (p && done && (await done(p)) === true) return;
  if (pickCfg) S.corner = keepCorner;
  pickCfg = false;
  pin.picking = null;
  setPin(false);
}
// Capture du point fixe du clic.
export function pick() {
  pickCfg = true; keepCorner = S.corner; S.corner = 'br';
  pin.picking = 'screen';
  setPin(true);
  invoke<Shot | null>('pick_screen').then((r) => { if (r) pin.shot = r; }, () => endPick());
} // fenêtre réduite en bas à droite pendant la capture
