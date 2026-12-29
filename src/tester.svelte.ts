// Testeur : capte chaque clic reçu (manuel ou automatique) et mesure les intervalles. Partagé avec la barre du bas.
export const MAX = 60;
const GAP = 5000;
export const T = $state({ intervals: [] as number[], clicks: 0, ripples: [] as { id: number; x: number; y: number }[] });
let last = 0, rid = 0;

export function hit(e: PointerEvent) {
  const now = performance.now();
  if (last) T.intervals = now - last > GAP ? [] : [...T.intervals, now - last].slice(-MAX); // pause longue = nouvelle série
  last = now;
  T.clicks++;
  const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
  // Capped: at ~1000 clicks/s unbounded ripples make the webview itself lag and skew the measurement.
  T.ripples = [...T.ripples, { id: rid++, x: e.clientX - r.left, y: e.clientY - r.top }].slice(-12);
}
export const reset = () => { T.intervals = []; T.clicks = 0; last = 0; };

export const stats = () => {
  const a = T.intervals;
  if (!a.length) return null;
  const mean = a.reduce((t, v) => t + v, 0) / a.length;
  const sd = Math.sqrt(a.reduce((t, v) => t + (v - mean) ** 2, 0) / a.length);
  return { mean, sd, min: Math.min(...a), max: Math.max(...a), cps: 1000 / mean };
};
