<!-- Cadence : on tire la poignée sur une règle de 1 à 100 clics/s (échelle logarithmique) ; les préréglages sont des crans cliquables. -->
<script lang="ts">
  const { ms, presets, onchange, disabled = false, label }: {
    ms: number; presets: ReadonlyArray<readonly [string, number]>; onchange: (ms: number) => void; disabled?: boolean; label: string;
  } = $props();

  const MAX = 100, LOG = Math.log(MAX);
  const TICKS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100];
  const pct = (cps: number) => (Math.log(cps) / LOG) * 100;
  const clamp = (c: number) => Math.min(MAX, Math.max(1, c));
  const cps = $derived(ms > 0 ? clamp(1000 / ms) : MAX);

  let rail = $state<HTMLDivElement>();
  function fromPointer(e: PointerEvent) {
    if (disabled || !rail) return;
    const r = rail.getBoundingClientRect();
    onchange(Math.round(1000 / Math.pow(MAX, Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)))));
  }
  const down = (e: PointerEvent) => { rail?.setPointerCapture(e.pointerId); fromPointer(e); };
  const move = (e: PointerEvent) => { if (rail?.hasPointerCapture(e.pointerId)) fromPointer(e); };
  function key(e: KeyboardEvent) {
    const k = ({ ArrowRight: 1.08, ArrowUp: 1.08, ArrowLeft: 1 / 1.08, ArrowDown: 1 / 1.08 } as Record<string, number>)[e.key];
    if (!k || disabled) return;
    e.preventDefault();
    onchange(Math.round(1000 / clamp(cps * k)));
  }
</script>

<div class="ruler" class:off={disabled}>
  <div class="pills">
    {#each presets as [name, v] (name)}
      <button class="p" class:on={Math.abs(ms - v) < 1} style="left:{pct(1000 / v)}%" {disabled} onclick={() => onchange(v)}>{name}</button>
    {/each}
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div bind:this={rail} class="rl" role="slider" tabindex="0" aria-label={label} aria-valuemin="1" aria-valuemax={MAX} aria-valuenow={Math.round(cps)}
    onpointerdown={down} onpointermove={move} onkeydown={key}>
    <div class="track"><i style="width:{pct(cps)}%"></i></div>
    {#each TICKS as t (t)}<b class="t" class:M={t === 1 || t === 10 || t === 100} style="left:{pct(t)}%"></b>{/each}
    <span class="n" style="left:0">1</span><span class="n" style="left:{pct(10)}%">10</span><span class="n" style="left:100%;transform:translateX(-100%)">100</span>
    <span class="knob" style="left:{pct(cps)}%"></span>
  </div>
</div>
