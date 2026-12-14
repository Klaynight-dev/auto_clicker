<!-- Aperçu des clics sur 2 s : au repos, la série que donneraient l'intervalle et la variation ; en marche, elle défile. Pure simulation. -->
<script lang="ts">
  import { tr } from './i18n.svelte';
  const { ms, jitter, running }: { ms: number; jitter: number; running: boolean } = $props();

  const WIN = 2000;
  let cv = $state<HTMLCanvasElement>();
  let evs: number[] = [], t0 = 0, next = 0;
  const gap = () => Math.max(5, ms) * (1 + (Math.random() * 2 - 1) * (jitter / 100));
  function seed() {
    evs = []; let t = 0;
    while (t < WIN + 400) { evs.push(t); t += gap(); }
    next = t; t0 = 0;
  }
  function draw() {
    if (!cv) return;
    const d = devicePixelRatio || 1, w = cv.clientWidth, h = cv.clientHeight;
    if (cv.width !== Math.round(w * d)) { cv.width = Math.round(w * d); cv.height = Math.round(h * d); }
    const g = cv.getContext('2d')!, cs = getComputedStyle(cv);
    const ink = cs.getPropertyValue('--on-surface').trim(), hot = cs.getPropertyValue(running ? '--error-color' : '--primary-color').trim();
    g.setTransform(d, 0, 0, d, 0, 0); g.clearRect(0, 0, w, h);
    const pad = 16, base = h - 22, top = Math.min(30, h * 0.34), span = w - 2 * pad;
    g.globalAlpha = 0.16; g.fillStyle = ink; g.fillRect(pad, base, span, 1); // ligne de temps
    for (const t of evs) {
      const f = (t - t0) / WIN;
      if (f < 0 || f > 1) continue;
      const x = pad + f * span;
      g.globalAlpha = 0.14 + 0.86 * f ** 1.4; // les plus anciens s'effacent, le plus récent ressort
      g.fillStyle = f > 0.93 ? hot : ink;
      g.beginPath(); g.roundRect(Math.round(x) - 1.5, top, 3, base - top, 1.5); g.fill();
    }
    g.globalAlpha = 1;
  }
  $effect(() => { ms; jitter; seed(); draw(); });
  $effect(() => {
    if (!running) { draw(); return; }
    let raf = 0, last = performance.now();
    const loop = (now: number) => {
      t0 += now - last; last = now;
      while (next < t0 + WIN + 400) { evs.push(next); next += gap(); }
      evs = evs.filter((t) => t >= t0 - 50);
      draw(); raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  });
  // Le thème change sans que ms ni jitter bougent : on redessine.
  $effect(() => {
    const o = new MutationObserver(draw);
    o.observe(document.documentElement, { attributes: true, attributeFilter: ['class', 'data-theme'] });
    return () => o.disconnect();
  });
</script>

<div class="scope" aria-hidden="true">
  <canvas bind:this={cv}></canvas>
  <span class="cap">{tr('Aperçu des clics')}</span>
  <span class="chip tnum">{jitter ? `± ${jitter} %` : tr('régulier')}</span>
  <span class="ax l">−2 s</span><span class="ax r">{tr('maintenant')}</span>
</div>
