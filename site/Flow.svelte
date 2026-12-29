<script lang="ts">
  import { onMount } from 'svelte';
  import { tr } from './i18n';

  // Le déroulé réel d'un clic : F1 reçu, délai tiré autour de 250 ms, point décalé de quelques pixels, clic envoyé.
  const steps = [tr('F1 reçu'), tr('Délai tiré'), tr('Point décalé'), tr('Clic envoyé')];
  const BASE = 250, JIT = 0.25;

  let running = $state(false), active = $state(-1), down = $state(false), delay = $state(0), dx = $state(0), dy = $state(0);
  let log = $state<{ id: number; n: number; delay: number; dx: number; dy: number }[]>([]);
  let n = 0, token = 0;
  const sleep = (t: number) => new Promise((r) => setTimeout(r, t));
  const sign = (v: number) => (v > 0 ? '+' : v < 0 ? '−' : '') + Math.abs(v);

  // Chaque exécution repart de zéro et ne touche plus à l'état dès qu'elle n'est plus la courante.
  async function loop(id: number) {
    const alive = () => running && id === token;
    while (alive()) {
      active = 0; await sleep(260); if (!alive()) return;
      delay = Math.round(BASE * (1 + (Math.random() * 2 - 1) * JIT)); active = 1; await sleep(320); if (!alive()) return;
      dx = Math.round((Math.random() * 2 - 1) * 4); dy = Math.round((Math.random() * 2 - 1) * 4); active = 2; await sleep(320); if (!alive()) return;
      active = 3; log = [{ id: n, n: ++n, delay, dx, dy }, ...log].slice(0, 4); await sleep(Math.max(120, delay - 900 > 0 ? delay : 360));
    }
  }
  let cur = $state<'away' | 'on'>('away'), press = $state(false), vis: IntersectionObserver, root: HTMLElement, auto = 0;

  // Boucle autonome : une fausse souris vient appuyer sur F1, quelques clics défilent, elle revient l'arrêter.
  async function hit() { press = true; down = true; await sleep(170); press = false; down = false; }
  async function demo(id: number) {
    while (id === auto) {
      cur = 'on'; await sleep(1100); if (id !== auto) return;
      await hit(); log = []; n = 0; delay = 0; running = true; loop(++token);
      await sleep(4200); if (id !== auto) return;
      await hit(); running = false; token++; active = -1;
      await sleep(500); cur = 'away'; await sleep(2200);
    }
  }
  onMount(() => {
    vis = new IntersectionObserver(([e]) => {
      if (e.isIntersecting) demo(++auto);
      else { auto++; token++; running = false; active = -1; cur = 'away'; }
    }, { threshold: .35 });
    vis.observe(root);
    return () => { auto++; token++; vis.disconnect(); };
  });
</script>

<section class="flow reveal" id="principe" bind:this={root}>
  <div class="head">
    <h2>{tr('Ce qui se passe quand tu appuies sur F1.')}</h2>
    <p class="intro">{tr('À chaque clic, l’app tire un délai, décale le point et clique. Les chiffres sont ceux d’un réglage à 250 ms et 25 % de variation.')}</p>
  </div>

  <div class="grid">
    <div class="keycol" aria-hidden="true">
      <div class="kw">
        <div class="keycap" class:down class:on={running}><span>F1</span></div>
        <svg class="mouse" class:on={cur === 'on'} class:press width="34" height="34" viewBox="0 0 24 24"><path d="M5 3l14 8-6 1.8L10 19z" fill="#17151d" stroke="#fff" stroke-width="1.4" stroke-linejoin="round"/></svg>
      </div>
    </div>

    <div class="trace">
      <ol class="steps" style="--a:{Math.max(active, 0)}" class:idle={active < 0}>
        <span class="rail"><span class="fill"></span></span>
        <span class="marker"></span>
        {#each steps as s, k}
          <li class:done={active > k} class:cur={active === k}>
            <span class="dotn">{k + 1}</span><b>{s}</b>
            <em>{#if k === 1 && delay}<u>{delay} ms</u>{:else if k === 2 && active > 1}<u>{sign(dx)} {sign(dy)} px</u>{:else if k === 0}F1{:else}&nbsp;{/if}</em>
          </li>
        {/each}
      </ol>

      <div class="log" aria-live="off">
        <div class="lh"><span>{tr('Clic')}</span><span>{tr('Délai')}</span><span>{tr('Décalage')}</span></div>
        {#each log as r, k (r.id)}
          <div class="lr" style="opacity:{1 - k * .18}"><span>#{r.n}</span><span>{r.delay} ms</span><span>{sign(r.dx)}, {sign(r.dy)} px</span></div>
        {:else}
          <p class="empty">{tr('Les clics apparaissent ici.')}</p>
        {/each}
      </div>
    </div>
  </div>
</section>

<style>
  .flow { background: var(--color-surface-container-low); border-radius: 40px; padding: 3.2rem 2.5rem; }
  h2 { font: 700 clamp(1.7rem, 3.4vw, 2.4rem)/1.05 var(--font-display); letter-spacing: -.02em; margin: 0; max-width: 20ch; text-wrap: balance; }
  .intro { color: var(--color-on-surface-variant); max-width: 56ch; margin: 1rem 0 0; }
  .grid { display: grid; grid-template-columns: 200px 1fr; gap: 2.5rem; margin-top: 2rem; align-items: center; }
  .keycol { display: grid; justify-items: center; gap: 1.4rem; }
  .kw { position: relative; }
  .keycap { width: 128px; height: 128px; border-radius: 32px; display: grid; place-items: center; background: var(--color-surface-container-lowest); color: var(--color-on-surface); font: 700 2.2rem var(--font-display);
    box-shadow: 0 8px 0 var(--color-outline-variant), 0 20px 28px -14px rgb(0 0 0 / .35); transition: transform .14s cubic-bezier(.3,1.5,.5,1), box-shadow .14s, background .3s, color .3s; }
  .keycap.down { transform: translateY(7px); box-shadow: 0 1px 0 var(--color-outline-variant), 0 6px 10px -8px rgb(0 0 0 / .35); }
  .keycap.on { background: var(--color-primary); color: #fff; }
  /* Fausse souris : arrive du coin, appuie sur la touche, repart. */
  .mouse { position: absolute; left: 50%; top: 50%; opacity: 0; transform: translate(110px, 120px); transition: transform 1s cubic-bezier(.45,0,.2,1), opacity .4s; filter: drop-shadow(0 3px 6px rgb(0 0 0 / .35)); pointer-events: none; }
  .mouse.on { opacity: 1; transform: translate(6px, 8px); } .mouse.press { transform: translate(6px, 8px) scale(.82); transition-duration: .12s; }

  .trace { display: grid; gap: 1.5rem; }
  .steps { position: relative; list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(4, 1fr); }
  .rail { position: absolute; left: 12.5%; right: 12.5%; top: 17px; height: 2px; background: var(--color-outline-variant); } 
  .fill { position: absolute; inset: 0; background: var(--color-primary); transform-origin: left; transform: scaleX(calc(var(--a) / 3)); transition: transform .35s cubic-bezier(.3,.9,.3,1); }
  .idle .fill { transform: scaleX(0); }
  .marker { position: absolute; top: 0; width: 36px; height: 36px; margin-left: -18px; border-radius: 50%; border: 2px solid var(--color-primary); left: calc(12.5% + var(--a) * 25%); transition: left .4s cubic-bezier(.3,1.4,.4,1), opacity .3s; opacity: 1; }
  .idle .marker { opacity: 0; }
  li { position: relative; display: grid; justify-items: center; gap: .3rem; text-align: center; }
  .dotn { width: 36px; height: 36px; display: grid; place-items: center; border-radius: 50%; background: var(--color-surface-container-lowest); font: 700 .9rem var(--font-display); color: var(--color-on-surface-variant); transition: background .3s, color .3s; z-index: 1; }
  li.done .dotn, li.cur .dotn { background: var(--color-primary); color: #fff; }
  li b { font-size: .92rem; } em { font-style: normal; font-size: .85rem; color: var(--color-on-surface-variant); min-height: 1.3em; }
  u { text-decoration: none; color: var(--color-on-surface); font-weight: 700; font-variant-numeric: tabular-nums; animation: num .3s ease both; }
  @keyframes num { from { opacity: 0; transform: translateY(6px); filter: blur(3px); } }

  .log { background: var(--color-surface-container-lowest); border-radius: 22px; padding: 1rem 1.25rem; min-height: 178px; font-variant-numeric: tabular-nums; }
  .lh, .lr { display: grid; grid-template-columns: 1fr 1fr 1.3fr; padding: .55rem 0; }
  .lh { font-size: .72rem; text-transform: uppercase; letter-spacing: .08em; color: var(--color-on-surface-variant); border-bottom: 1px solid var(--color-outline-variant); }
  .lr { animation: row .45s cubic-bezier(.2,.8,.2,1) both; border-bottom: 1px solid var(--color-outline-variant); font-weight: 600; transition: opacity .4s; }
  .lr:first-of-type { color: var(--color-primary); }
  @keyframes row { from { opacity: 0; transform: translateY(-14px); } }
  .empty { color: var(--color-on-surface-variant); text-align: center; margin: 2.4rem 0 0; }
  @media (max-width: 860px) { .grid { grid-template-columns: 1fr; gap: 2rem; } .flow { padding: 3rem 1.25rem; } .steps { font-size: .9rem; } }
</style>
