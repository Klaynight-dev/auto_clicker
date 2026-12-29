<script lang="ts">
  import { Papicon } from '@kotbo/ui';
  import { tag, tr } from './i18n';
  let { kind }: { kind: 'interval' | 'position' | 'human' | 'hotkey' } = $props();

  let rate = $state(40), clicks = $state(0), bars = $state(Array.from({ length: 28 }, () => 40 + Math.random() * 50));
  let spot = $state(0), on = $state(false), key = $state(false), ripple = $state(0);
  const spots = [[22, 30], [68, 24], [48, 66], [78, 72]];

  $effect(() => {
    const t: ReturnType<typeof setInterval>[] = [];
    if (kind === 'interval') t.push(setInterval(() => { clicks++; ripple++; }, 600), setInterval(() => { rate = 20 + ((rate + 23) % 60); }, 1800));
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
    <div class="big"><b>{(7.5).toLocaleString(tag)}</b><span>{tr('clics par seconde')}</span></div>
    <div class="rule"><i style="width:{rate}%"></i><u style="left:{rate}%"></u></div>
    <div class="ticks">{#each Array.from({ length: 24 }, (_, k) => k) as k}<i class:hot={k > 24 - 1 - Math.min(23, clicks % 24)} style="height:{50 + ((k * 37) % 40)}%"></i>{/each}</div>
    <p class="meta">{tr('Un clic toutes les 133 ms')} <span class="pill-count">{tr('{0} clics', clicks)}</span></p>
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
    <p class="meta mono">X {Math.round(spots[spot][0] * 19.2)}  Y {Math.round(spots[spot][1] * 10.8)}<span class="pill-count"><Papicon icon="link" size={14} />{tr('Capturer')}</span></p>
  {:else if kind === 'human'}
    <div class="bars">{#each bars as b}<i style="height:{b}%"></i>{/each}</div>
    <p class="meta">{tr('Variation d’intervalle')} <span class="pill-count">25 %</span></p>
    <p class="meta">{tr('Variation de position')} <span class="pill-count">2 px</span></p>
  {:else}
    <div class="keywrap"><div class="keycap" class:down={key}>F1</div></div>
    <p class="meta"><span class="dot" class:live={on}></span>{tr(on ? 'Démarré' : 'Arrêté')}<span class="pill-count">{tr('{0} clics', clicks)}</span></p>
  {/if}
</div>

<style>
  .frame { position: relative; min-height: 360px; border-radius: 32px; padding: 1.5rem; display: flex; flex-direction: column; justify-content: center; gap: 1.25rem; overflow: hidden; }
  .big { display: flex; align-items: baseline; gap: .6rem; }
  .big b { font: 700 clamp(3rem, 8vw, 4.5rem)/1 var(--font-display); font-variant-numeric: tabular-nums; }
  .big span { color: var(--color-on-surface-variant); }
  .rule { position: relative; height: 8px; border-radius: 99px; background: var(--color-surface-container-high); }
  .rule i { display: block; height: 100%; border-radius: 99px; background: var(--color-primary); transition: width .6s cubic-bezier(.3,0,.2,1); }
  .rule u { position: absolute; top: 50%; width: 22px; height: 22px; margin: -11px; border-radius: 50%; background: var(--color-surface-container-lowest); border: 2px solid var(--color-primary); transition: left .6s cubic-bezier(.3,0,.2,1); }
  .ticks { height: 56px; display: flex; align-items: flex-end; gap: 5px; padding: .6rem; border-radius: 16px; background: var(--color-surface-container); }
  .ticks i { flex: 1; border-radius: 2px; background: var(--color-outline-variant); transition: background .3s; }
  .ticks i.hot { background: var(--color-primary); }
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
