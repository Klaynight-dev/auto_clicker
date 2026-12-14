<!-- Voile plein écran pour choisir un point : curseur en croix, le clic est capté ici et ne touche rien d'autre. Esc ou clic droit annule. -->
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { tr } from './i18n.svelte';

  let x = $state(-10), y = $state(-10), armed = false;
  const done = (ok: boolean) => invoke('pick_screen_done', { ok });
  // Position réelle en pixels écran : même repère que celui du clic automatique.
  const px = (v: number) => Math.round(v * devicePixelRatio);
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && done(false)} oncontextmenu={(e) => { e.preventDefault(); done(false); }} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="pick" onpointermove={(e) => ([x, y] = [e.clientX, e.clientY])} onpointerdown={(e) => { if (e.button === 0) armed = true; }} onpointerup={(e) => { if (armed && e.button === 0) done(true); }}>
  <i class="hl" style="top:{y}px"></i><i class="vl" style="left:{x}px"></i>
  <span class="chip tnum" style="left:{x}px;top:{y}px">X {px(x)} · Y {px(y)}</span>
  <p>{tr("Cliquez à l'endroit voulu · Échap pour annuler")}</p>
</div>
