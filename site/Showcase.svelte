<script lang="ts">
  import { Papicon } from '@kotbo/ui';
  import Preview from './Preview.svelte';
  import { onMount } from 'svelte';
  import { tr } from './i18n';

  const tabs = [
    { id: 'interval', icon: 'timer', label: tr('Cadence'), title: tr('Tire la règle, vois les clics'),
      lead: tr('De 1 à 100 clics par seconde, avec un aperçu des deux dernières secondes, et le bouton que tu veux.'),
      items: [['timer', tr('Une règle et quatre préréglages'), tr('Lent, Normal, Rapide, Turbo, ou l’intervalle précis en heures, minutes, secondes et millisecondes.')],
        ['person', tr('Gauche, milieu ou droit'), tr('Le bouton de ton choix, en simple ou en double clic.')],
        ['history', tr('Jusqu’à l’arrêt ou n fois'), tr('Il s’arrête tout seul après le nombre de clics demandé.')]] },
    { id: 'position', icon: 'link', label: tr('Position'), title: tr('Clique là où tu veux'),
      lead: tr('Sous le curseur, ou sur des coordonnées précises de l’écran.'),
      items: [['link', tr('Position actuelle'), tr('Il clique là où ta souris se trouve au moment du clic.')],
        ['settings', tr('Coordonnées fixes'), tr('X et Y saisis à la main, ou capturés en un clic.')],
        ['visibility', tr('Voile de capture'), tr('L’écran se voile, tu cliques où tu veux, une vignette montre l’endroit retenu.')]] },
    { id: 'human', icon: 'person', label: tr('Humanisation'), title: tr('Jamais deux clics identiques'),
      lead: tr('Un rythme parfait se repère. Un rythme qui respire, beaucoup moins.'),
      items: [['timer', tr('Intervalle variable'), tr('Jusqu’à 60 % d’écart autour de ton réglage.')],
        ['link', tr('Position qui dérive'), tr('Quelques pixels autour du point visé, jusqu’à 20.')],
        ['schedule', tr('Pauses aléatoires'), tr('Il lui arrive de lever la main, comme toi.')]] },
    { id: 'hotkey', icon: 'lightning', label: tr('Raccourci'), title: tr('Un seul geste pour tout'),
      lead: tr('F1 démarre et arrête, quelle que soit la fenêtre au premier plan.'),
      items: [['lightning', tr('Raccourci global'), tr('Il marche même quand l’app n’a pas le focus.')],
        ['sync', tr('Statut en direct'), tr('Le bouton de la fenêtre suit l’état réel du clicker.')],
        ['block', tr('Arrêt immédiat'), tr('Un second appui et il lâche la souris.')]] },
  ] as const;

  let i = $state(0), track: HTMLElement, pinned = false;
  const N = tabs.length, STEP = 0.6; // chaque onglet occupe 60 % de la hauteur d'écran de défilement

  // Sur grand écran, la section se fige et le défilement choisit l'onglet ; en dessous, onglets classiques.
  const onScroll = () => {
    if (!pinned) return;
    const r = track.getBoundingClientRect();
    i = Math.max(0, Math.min(N - 1, Math.floor(-r.top / (innerHeight * STEP))));
  };
  onMount(() => {
    const mq = matchMedia('(min-width: 821px) and (prefers-reduced-motion: no-preference)');
    const sync = () => { pinned = mq.matches; track.classList.toggle('pinned', pinned); onScroll(); };
    sync(); mq.addEventListener('change', sync); addEventListener('scroll', onScroll, { passive: true });
    return () => { mq.removeEventListener('change', sync); removeEventListener('scroll', onScroll); };
  });
  function select(n: number) {
    if (!pinned) { i = n; return; }
    // Un clic sur un onglet descend jusqu'à sa position dans la piste.
    const top = scrollY + track.getBoundingClientRect().top + n * innerHeight * STEP + 4;
    const l = (window as any).__lenis;
    if (l) l.scrollTo(top, { duration: 1.1 }); else scrollTo({ top, behavior: 'smooth' });
  }
  function nav(e: KeyboardEvent) {
    const d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (!d) return;
    e.preventDefault();
    const n = (i + d + N) % N; select(n);
    (document.getElementById('tab-' + tabs[n].id) as HTMLElement)?.focus();
  }
</script>

<section id="fonctions" class="showcase reveal" style="--n:{N};--step:{STEP}" bind:this={track}>
  <div class="pin">
  <h2>{tr('Tout ce qu’il faut pour cliquer à ta place.')}</h2>
  <p class="intro">{tr('Quatre réglages, et c’est réglé.')}</p>

  <div class="tabs glass-solid" role="tablist" aria-label={tr('Fonctionnalités')} style="--i:{i}">
    <span class="lens" aria-hidden="true"></span>
    {#each tabs as t, n}
      <button id="tab-{t.id}" role="tab" aria-selected={i === n} aria-controls="panel-{t.id}" tabindex={i === n ? 0 : -1}
        onclick={() => select(n)} onkeydown={nav}><Papicon icon={t.icon} size={20} /><span>{t.label}</span></button>
    {/each}
  </div>

  <div class="panels">
    {#each tabs as t, n}
      <div id="panel-{t.id}" role="tabpanel" aria-labelledby="tab-{t.id}" class="panel" class:on={i === n} inert={i !== n}>
        <div class="copy">
          <h3>{t.title}</h3>
          <p>{t.lead}</p>
          <ul>
            {#each t.items as [icon, title, text], k}
              <li style="--k:{k}"><span class="ic glass-solid"><Papicon {icon} size={18} /></span><span><b>{title}</b><em>{text}</em></span></li>
            {/each}
          </ul>
        </div>
        {#if i === n}<Preview kind={t.id} />{:else}<div class="frame-ph"></div>{/if}
      </div>
    {/each}
  </div>
  </div>
</section>

<style>
  .pin { display: flex; flex-direction: column; align-items: center; text-align: center; }
  /* Piste de défilement : la hauteur d'un écran plus un pas par onglet restant ; le contenu reste collé en haut. */
  @media (min-width: 821px) and (prefers-reduced-motion: no-preference) {
    .showcase:global(.pinned) { height: calc(100svh + (var(--n) - 1) * var(--step) * 100svh); margin-top: 4rem; }
    .showcase:global(.pinned) .pin { position: sticky; top: 0; height: 100svh; justify-content: center; padding: 5.5rem 0 2rem; box-sizing: border-box; }
    .showcase:global(.pinned) .panels { margin-top: 1.6rem; }
    .showcase:global(.pinned) .frame-ph { min-height: 320px; }
  }
  h2 { font: 700 clamp(1.8rem, 3.6vw, 2.6rem)/1.05 var(--font-display); letter-spacing: -.02em; margin: 0; text-wrap: balance; }
  .intro { color: var(--color-on-surface-variant); margin: .75rem 0 0; }
  .tabs { position: relative; display: flex; gap: .25rem; margin-top: 2rem; padding: .4rem; border-radius: 99px; width: min(520px, 100%); }
  .lens { position: absolute; top: .4rem; bottom: .4rem; left: .4rem; width: calc((100% - .8rem) / 4); border-radius: 99px; background: var(--color-surface-container-lowest); box-shadow: 0 1px 3px rgb(0 0 0 / .14); transform: translateX(calc(var(--i) * 100%)); transition: transform .45s cubic-bezier(.3,1.25,.4,1); }
  .tabs button { position: relative; z-index: 1; flex: 1; display: flex; flex-direction: column; align-items: center; gap: 3px; padding: .55rem .25rem; border: 0; background: none; color: var(--color-on-surface); font: 600 .72rem var(--font-body); cursor: pointer; border-radius: 99px; transition: transform .15s; }
  .tabs button:active { transform: scale(.94); }
  .tabs button[aria-selected='false'] { color: var(--color-on-surface-variant); }
  .panels { display: grid; width: 100%; margin-top: 3rem; text-align: left; }
  .panel { grid-area: 1 / 1; display: grid; grid-template-columns: 1fr 1.1fr; gap: 3rem; align-items: center; opacity: 0; visibility: hidden; transform: translateY(24px); transition: opacity .45s, transform .45s cubic-bezier(.2,.7,.2,1), visibility 0s .45s; }
  .panel.on { opacity: 1; visibility: visible; transform: none; transition-delay: 0s; }
  .copy h3 { font: 700 clamp(1.5rem, 2.6vw, 1.9rem)/1.1 var(--font-display); margin: 0; }
  .copy > p { color: var(--color-on-surface-variant); margin: .6rem 0 1.5rem; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 1.1rem; }
  li { display: flex; gap: .8rem; align-items: flex-start; }
  .panel.on li { animation: rise .55s cubic-bezier(.2,.7,.2,1) both; animation-delay: calc(.12s + var(--k) * .08s); }
  @keyframes rise { from { opacity: 0; transform: translateY(12px); } }
  .ic { width: 36px; height: 36px; border-radius: 50%; display: grid; place-items: center; flex: none; }
  li b { display: block; font-size: .95rem; } li em { font-style: normal; color: var(--color-on-surface-variant); font-size: .9rem; line-height: 1.4; }
  .frame-ph { min-height: 360px; }
  @media (max-width: 820px) { .panel { grid-template-columns: 1fr; gap: 1.5rem; } .frame-ph { display: none; } }
</style>
