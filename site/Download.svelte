<script lang="ts">
  import { Papicon } from '@kotbo/ui';
  import { untrack } from 'svelte';
  let { repo, detected }: { repo: string; detected: string } = $props();

  const dists = [
    ['windows', 'Windows', 'Installeur .msi ou .exe'],
    ['macos', 'macOS', 'Image disque .dmg'],
    ['linux', 'Linux', 'AppImage ou .deb'],
  ];
  let sel = $state(untrack(() => detected)); // départ seulement : l'utilisateur choisit ensuite
  let waves = $state<number[]>([]);
  let w = 0;
  const cur = $derived(dists.find((d) => d[0] === sel)!);
  const idx = $derived(dists.findIndex((d) => d[0] === sel));

  // Un clic lance trois ondes qui traversent le panneau, comme un clic de l'app.
  function fire() {
    for (let i = 0; i < 3; i++) {
      const id = w++;
      setTimeout(() => (waves = [...waves, id]), i * 160);
      setTimeout(() => (waves = waves.filter((x) => x !== id)), 1700 + i * 160);
    }
  }
</script>

<section id="download" class="dl reveal">
  <div class="panel">
    {#each waves as id (id)}<span class="wave"></span>{/each}
    <i class="bg b1"></i><i class="bg b2"></i><i class="bg b3"></i>

    <h2>Pour ton ordinateur</h2>
    <p class="intro">Choisis ta version, puis clique sur la cible.</p>

    <div class="switch" role="radiogroup" aria-label="Système" style="--i:{idx}">
      <span class="lens"></span>
      {#each dists as [id, name]}
        <button role="radio" aria-checked={sel === id} class:on={sel === id} onclick={() => (sel = id)}>
          {#if id === 'windows'}<svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor"><path d="M3 5.5l7.5-1v7H3zM11.5 4.4L21 3v8.5h-9.5zM3 12.5h7.5v7L3 18.5zM11.5 12.5H21V21l-9.5-1.4z"/></svg>
          {:else if id === 'macos'}<svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor"><path d="M12.15 6.9c-.95 0-2.42-1.08-3.96-1.04-2.04.03-3.91 1.18-4.96 3.01-2.12 3.68-.55 9.1 1.52 12.09 1.01 1.45 2.2 3.09 3.79 3.04 1.52-.07 2.09-.99 3.94-.99 1.83 0 2.35.99 3.96.95 1.64-.03 2.68-1.48 3.68-2.95 1.16-1.69 1.64-3.33 1.66-3.42-.04-.01-3.18-1.22-3.22-4.86-.03-3.04 2.48-4.49 2.6-4.56-1.43-2.09-3.62-2.32-4.39-2.38-2-.16-3.68 1.09-4.61 1.09zM15.53 3.83c.84-1.01 1.4-2.43 1.25-3.83-1.21.05-2.66.8-3.53 1.82-.78.9-1.45 2.34-1.27 3.71 1.34.1 2.72-.69 3.56-1.7z"/></svg>
          {:else}<Papicon icon="terminal" size={16} />{/if}
          {name}
        </button>
      {/each}
    </div>

    <a class="big" href="{repo}/releases/latest" target="_blank" rel="noopener" aria-label="Télécharger pour {cur[1]}" onclick={fire}>
      <i class="ring r1"></i><i class="ring r2"></i><i class="ring r3"></i>
      <span class="core"><Papicon icon="download" size={38} /></span>
    </a>

    {#key sel}
      <p class="label"><b>Télécharger pour {cur[1]}</b><span>{cur[2]}</span></p>
    {/key}
  </div>
</section>

<style>
  .dl { text-align: center; }
  /* Panneau toujours sombre, quel que soit le thème : c'est la zone d'action de la page. */
  .panel { position: relative; overflow: hidden; border-radius: 48px; background: #14110f; color: #f3ede8; padding: 4.5rem 1.5rem 4rem; display: flex; flex-direction: column; align-items: center; isolation: isolate; }
  h2 { font: 700 clamp(1.8rem, 3.6vw, 2.6rem)/1.05 var(--font-display); letter-spacing: -.02em; margin: 0; }
  .intro { color: #a79c94; margin: .75rem 0 2rem; }
  .bg { position: absolute; left: 50%; bottom: -6%; translate: -50% 0; border-radius: 50%; border: 1px solid rgb(255 255 255 / .06); z-index: -1; pointer-events: none; }
  .b1 { width: 460px; height: 460px; } .b2 { width: 760px; height: 760px; } .b3 { width: 1080px; height: 1080px; }
  .switch { position: relative; display: flex; padding: .35rem; border-radius: 99px; background: rgb(255 255 255 / .07); }
  .lens { position: absolute; top: .35rem; bottom: .35rem; left: .35rem; width: calc((100% - .7rem) / 3); border-radius: 99px; background: #f3ede8; transform: translateX(calc(var(--i) * 100%)); transition: transform .5s cubic-bezier(.3,1.3,.4,1); }
  .switch button { position: relative; z-index: 1; display: flex; align-items: center; gap: .5rem; padding: .65rem 1.3rem; border: 0; background: none; border-radius: 99px; font: 600 .95rem var(--font-body); color: #cfc6bf; cursor: pointer; transition: color .3s; }
  .switch button.on { color: #14110f; }

  .big { position: relative; display: grid; place-items: center; width: 220px; height: 220px; margin: 3.5rem 0 2rem; border-radius: 50%; text-decoration: none; color: #fff; }
  .core { position: relative; z-index: 2; width: 110px; height: 110px; border-radius: 50%; display: grid; place-items: center; background: var(--color-primary); transition: transform .35s cubic-bezier(.3,1.6,.5,1); }
  .ring { position: absolute; border-radius: 50%; border: 2px solid var(--color-primary); transition: transform .5s cubic-bezier(.3,1.4,.5,1), opacity .4s; }
  .r1 { inset: 40px; opacity: .55; animation: breathe 3.2s ease-in-out infinite; } .r2 { inset: 18px; opacity: .3; animation: breathe 3.2s .4s ease-in-out infinite; } .r3 { inset: 0; opacity: .15; animation: breathe 3.2s .8s ease-in-out infinite; }
  @keyframes breathe { 50% { transform: scale(1.06); } }
  .big:hover .core { transform: scale(1.1); } .big:hover .r1 { transform: scale(1.12); opacity: .8; } .big:hover .r2 { transform: scale(1.14); opacity: .5; } .big:hover .r3 { transform: scale(1.16); opacity: .3; }
  .big:active .core { transform: scale(.9); }
  .big:focus-visible { outline: 3px solid #f3ede8; outline-offset: 8px; }
  .wave { position: absolute; left: 50%; top: 50%; width: 240px; height: 240px; margin: -120px; border-radius: 50%; border: 3px solid var(--color-primary); animation: wave 1.5s cubic-bezier(.2,.6,.3,1) forwards; pointer-events: none; z-index: 0; }
  .panel .wave { top: calc(100% - 300px); }
  @keyframes wave { to { transform: scale(9); opacity: 0; } }
  .label { display: grid; gap: .2rem; animation: roll .5s cubic-bezier(.2,.8,.2,1) both; margin: 0; }
  .label b { font: 700 1.3rem var(--font-display); } .label span { color: #a79c94; font-size: .95rem; }
  @keyframes roll { from { opacity: 0; transform: translateY(14px); filter: blur(4px); } }
  @media (max-width: 560px) { .switch button { padding: .6rem .8rem; font-size: .85rem; } .panel { border-radius: 36px; } }
</style>
