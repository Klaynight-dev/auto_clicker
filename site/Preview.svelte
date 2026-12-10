<script lang="ts">
  import { Papicon } from '@kotbo/ui';
  let { kind }: { kind: 'interval' | 'position' | 'human' | 'hotkey' } = $props();

  let clicks = $state(0), bars = $state(Array.from({ length: 28 }, () => 40 + Math.random() * 50));
  let spot = $state(0), on = $state(false), key = $state(false), ripple = $state(0);
  const spots = [[22, 30], [68, 24], [48, 66], [78, 72]];

  $effect(() => {
    const t: ReturnType<typeof setInterval>[] = [];
    if (kind === 'interval') t.push(setInterval(() => { clicks++; ripple++; }, 1200));
    if (kind === 'position') t.push(setInterval(() => { spot = (spot + 1) % spots.length; setTimeout(() => ripple++, 800); }, 1800));
    if (kind === 'human') t.push(setInterval(() => { bars = [...bars.slice(1), 30 + Math.random() * 65]; }, 380));
    if (kind === 'hotkey') t.push(setInterval(() => {
      key = true; setTimeout(() => { key = false; on = !on; }, 220);
    }, 2600), setInterval(() => { if (on) clicks++; }, 260));
    return () => t.forEach(clearInterval);
  });
</script>

<div class="frame glass-solid">
  {#if kind === 'interval'}
    <div class="digits">
      {#each [['0', 'h'], ['0', 'min'], ['1', 's'], ['200', 'ms']] as [v, u]}
        <div class="digit"><b>{v}</b><span>{u}</span></div>
      {/each}
    </div>
    <div class="track"><i class="sweep"></i></div>
    <p class="meta">Un clic toutes les 1,2 s <span class="pill-count">{clicks} clics</span></p>
    {#key ripple}<span class="ring" style="left:50%;top:78%"></span>{/key}
  {:else if kind === 'position'}
    <div class="screen">
      <i class="blk" style="left:8%;top:12%;width:34%;height:20%"></i><i class="blk" style="left:52%;top:10%;width:38%;height:30%"></i>
      <i class="blk" style="left:10%;top:48%;width:24%;height:34%"></i><i class="blk" style="left:42%;top:52%;width:48%;height:26%"></i>
      <div class="cur" style="left:{spots[spot][0]}%;top:{spots[spot][1]}%">
        <svg width="26" height="26" viewBox="0 0 24 24"><path d="M5 3l14 8-6 1.8L10 19z" fill="var(--color-primary)" stroke="#fff" stroke-width="1.4" stroke-linejoin="round"/></svg>
        {#key ripple}<span class="ring"></span>{/key}
      </div>
    </div>
    <p class="meta mono">X {Math.round(spots[spot][0] * 19.2)}  Y {Math.round(spots[spot][1] * 10.8)}<span class="pill-count"><Papicon icon="link" size={14} />Capturer</span></p>
  {:else if kind === 'human'}
    <div class="bars">{#each bars as b}<i style="height:{b}%"></i>{/each}</div>
    <p class="meta">Variation d’intervalle <span class="pill-count">25 %</span></p>
    <p class="meta">Variation de position <span class="pill-count">2 px</span></p>
  {:else}
    <div class="keywrap"><div class="keycap" class:down={key}>F1</div></div>
    <p class="meta"><span class="dot" class:live={on}></span>{on ? 'Démarré' : 'Arrêté'}<span class="pill-count">{clicks} clics</span></p>
  {/if}
</div>

<style>
  .frame { position: relative; min-height: 360px; border-radius: 32px; padding: 1.5rem; display: flex; flex-direction: column; justify-content: center; gap: 1.25rem; overflow: hidden; }
  .digits { display: grid; grid-template-columns: repeat(4, 1fr); gap: .6rem; }
  .digit { background: var(--color-surface-container); border-radius: 18px; padding: 1rem .5rem; text-align: center; }
  .digit b { display: block; font: 700 clamp(1.6rem, 4vw, 2.4rem)/1 var(--font-display); font-variant-numeric: tabular-nums; }
  .digit span { font-size: .8rem; color: var(--color-on-surface-variant); }
  .track { height: 8px; border-radius: 99px; background: var(--color-surface-container-high); overflow: hidden; }
  .sweep { display: block; height: 100%; background: var(--color-primary); border-radius: 99px; animation: sweep 1.2s linear infinite; transform-origin: left; }
  @keyframes sweep { from { transform: scaleX(0); } to { transform: scaleX(1); } }
  .meta { display: flex; align-items: center; gap: .5rem; margin: 0; color: var(--color-on-surface-variant); font-size: .95rem; }
  .mono { font-variant-numeric: tabular-nums; white-space: pre; }
  .pill-count { margin-left: auto; display: inline-flex; align-items: center; gap: .35rem; background: var(--color-surface-container); color: var(--color-on-surface); padding: .35rem .8rem; border-radius: 99px; font-weight: 600; font-size: .85rem; font-variant-numeric: tabular-nums; }
  .ring { position: absolute; width: 14px; height: 14px; margin: -7px; border: 2px solid var(--color-primary); border-radius: 50%; animation: rip .7s ease-out forwards; pointer-events: none; }
  @keyframes rip { to { transform: scale(7); opacity: 0; } }
  .screen { position: relative; height: 220px; border-radius: 20px; background: var(--color-surface-container); overflow: hidden; }
  .blk { position: absolute; border-radius: 10px; background: var(--color-surface-container-high); }
  .cur { position: absolute; transition: left .9s cubic-bezier(.5,0,.2,1), top .9s cubic-bezier(.5,0,.2,1); filter: drop-shadow(0 2px 6px rgb(0 0 0 / .3)); }
  .cur .ring { left: 4px; top: 4px; animation-delay: .85s; opacity: 0; animation-fill-mode: both; }
  .bars { height: 180px; display: flex; align-items: flex-end; gap: 4px; }
  .bars i { flex: 1; background: var(--color-primary); opacity: .7; border-radius: 4px; transition: height .35s ease; }
  .keywrap { display: grid; place-items: center; height: 200px; }
  .keycap { width: 120px; height: 120px; border-radius: 28px; display: grid; place-items: center; font: 700 2rem var(--font-display); background: var(--color-surface-container-lowest); box-shadow: 0 6px 0 var(--color-outline-variant), 0 14px 24px -10px rgb(0 0 0 / .3); transition: transform .12s, box-shadow .12s; }
  .keycap.down { transform: translateY(6px); box-shadow: 0 0 0 var(--color-outline-variant), 0 4px 8px -4px rgb(0 0 0 / .3); }
  .dot { width: 9px; height: 9px; border-radius: 50%; background: var(--color-outline); transition: background .3s; }
  .dot.live { background: var(--color-primary); animation: bl 1.1s infinite; }
  @keyframes bl { 50% { opacity: .35; } }
</style>
