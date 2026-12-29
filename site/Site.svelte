<script lang="ts">
  import { Papicon } from '@kotbo/ui';
  import { onMount } from 'svelte';
  import Demo from './Demo.svelte';
  import Showcase from './Showcase.svelte';
  import Flow from './Flow.svelte';
  import Download from './Download.svelte';
  import Lenis from 'lenis';
  import { lang, tr, setLang } from './i18n';
  import { LANGS, NAMES } from '../src/locales';

  const repo = 'https://github.com/Klaynight-dev/auto_clicker';
  // Détection par user-agent : sert seulement à mettre une carte en avant.
  const ua = navigator.userAgent;
  const os = /Windows/i.test(ua) ? 'windows' : /Mac/i.test(ua) ? 'macos' : /Linux|X11/i.test(ua) ? 'linux' : 'windows';
  const osName = { windows: 'Windows', macos: 'macOS', linux: 'Linux' }[os];
  let open = $state<number | null>(0);
  const faq = [
    ['💸', tr('C’est gratuit ?'), tr('Oui. Le code est ouvert sur GitHub, tu peux tout lire avant de lancer quoi que ce soit.')],
    ['🖥️', tr('Ça marche sur quoi ?'), tr('Je le développe et je le teste sur Windows. Les versions macOS et Linux arrivent quand elles sont prêtes, sans date promise.')],
    ['🎮', tr('Je peux l’utiliser dans un jeu ?'), tr('Techniquement oui, mais beaucoup de jeux et de sites interdisent les auto-clickers. Lis leurs règles avant : c’est toi qui risques le bannissement. Pour Minecraft et les jeux, préfère <a href="https://github.com/wheezaa/JAAJ-Clicker/" target="_blank" rel="noopener">JAAJ Clicker</a>, pensé pour ça.')],
    ['🔒', tr('Il envoie des données quelque part ?'), tr('Non. Tout reste sur ton PC, il n’y a ni compte ni connexion.')],
  ];

  let docOpen = $state<number | null>(0);
  const docs = [
    ['⏱️', tr('Régler l’intervalle'), tr('Tire la règle de 1 à 100 clics par seconde, ou indique l’intervalle précis. Choisis le bouton (gauche, milieu, droit), simple ou double clic, puis une répétition infinie ou un nombre de fois défini.')],
    ['⌨️', tr('Démarrer et arrêter'), tr('Les raccourcis fonctionnent même quand la fenêtre est en arrière-plan : <b>F1</b> lance ou arrête les clics, <b>F2</b> la macro par défaut. Tu peux les modifier près du bouton Démarrer.')],
    ['🎯', tr('Choisir où cliquer'), tr('Par défaut, le clic part de la position actuelle du curseur. Pour une position fixe, utilise « Capturer » puis clique à l’endroit voulu sur l’écran.')],
    ['🧑', tr('Humanisation'), tr('Varie l’intervalle, décale légèrement la position et ajoute des pauses aléatoires pour que les clics ressemblent à ceux d’une vraie personne.')],
    ['📋', tr('Macros'), tr('Enchaîne des clics à des positions X/Y précises, dans l’ordre, avec un délai et un bouton pour chaque étape.')],
    ['📌', tr('Épingler la fenêtre'), tr('Garde la fenêtre dans un coin de l’écran, en version compacte, pour garder les touches déclencheurs à portée.')],
  ];

  let theme = $state(document.documentElement.dataset.theme as 'dark' | 'light');
  let scrolled = $state(false);
  let switching = false;
  // Une souris entre par la droite avec le nouveau thème en main (une goutte de sa couleur), la dépose au milieu
  // de l'écran : la goutte devient le cercle qui recouvre la page.
  async function toggleTheme(e: MouseEvent) {
    if (switching) return;
    const next = theme === 'dark' ? 'light' : 'dark';
    const apply = () => { theme = next; document.documentElement.dataset.theme = next; localStorage.setItem('theme', next); };
    const root = document.documentElement;
    if (!document.startViewTransition || matchMedia('(prefers-reduced-motion: reduce)').matches) {
      root.classList.add('theming'); apply(); setTimeout(() => root.classList.remove('theming'), 600); return;
    }
    switching = true;
    const color = next === 'dark' ? '#0f0f0f' : '#fcfbf8'; // fonds de Night et de Sand dans @kotbo/ui
    const c = document.createElement('div');
    c.className = 'theme-cursor';
    c.innerHTML = `<svg width="34" height="34" viewBox="0 0 24 24"><path d="M5 3l14 8-6 1.8L10 19z" fill="${theme === 'dark' ? '#fff' : '#17151d'}" stroke="${theme === 'dark' ? '#17151d' : '#fff'}" stroke-width="1.4" stroke-linejoin="round"/></svg>`
      + `<i class="drop" style="background:${color}"></i>`;
    document.body.append(c);
    const drop = c.querySelector<HTMLElement>('.drop')!;
    const at = (x: number, y: number) => `translate(${x}px, ${y}px)`;
    // La goutte pend sous la pointe : son centre est à (24, 31) de la position de la souris.
    // Elle tombe à un endroit différent à chaque fois, hors de la barre du haut.
    const tx = innerWidth * (0.15 + Math.random() * 0.7) - 24, ty = innerHeight * (0.25 + Math.random() * 0.55) - 31;
    const fx = innerWidth + 60, fy = Math.max(110, Math.min(innerHeight - 80, ty + (Math.random() - .5) * 260));
    const mx = fx + (tx - fx) * .55, my = Math.min(fy, ty) - 40 - Math.random() * 50; // la trajectoire passe au-dessus, comme un geste
    await c.animate([{ transform: at(fx, fy), opacity: 1 }, { transform: at(mx, my), offset: .5 }, { transform: at(tx + 36, ty - 22), offset: .85 }, { transform: at(tx, ty) }],
      { duration: 380, easing: 'cubic-bezier(.3,.1,.25,1)', fill: 'forwards' }).finished;
    // Le clic : la souris s'enfonce, la goutte tombe d'un cran et rebondit.
    await Promise.all([
      c.firstElementChild!.animate([{ transform: 'scale(1)' }, { transform: 'scale(.72)' }, { transform: 'scale(1)' }], { duration: 100, easing: 'ease-out' }).finished,
      drop.animate([{ transform: 'translateY(0) scale(1)' }, { transform: 'translateY(6px) scale(1.18, .9)' }, { transform: 'translateY(0) scale(1)' }], { duration: 110, easing: 'ease-out' }).finished,
    ]);
    const ox = tx + 24, oy = ty + 31, end = Math.hypot(Math.max(ox, innerWidth - ox), Math.max(oy, innerHeight - oy));
    drop.style.opacity = '0'; // la goutte devient le cercle de la transition, qui part exactement de sa taille
    const vt = document.startViewTransition(apply);
    vt.ready.then(() => root.animate(
      { clipPath: [`circle(13px at ${ox}px ${oy}px)`, `circle(${end}px at ${ox}px ${oy}px)`] },
      { duration: 480, easing: 'cubic-bezier(.5,0,.15,1)', pseudoElement: '::view-transition-new(root)' }));
    await vt.finished;
    await c.animate([{ opacity: 1 }, { opacity: 0, transform: at(tx + 120, ty - 40) }], { duration: 160, easing: 'ease-in', fill: 'forwards' }).finished;
    c.remove(); switching = false;
  }

  onMount(() => {
    const sc = () => (scrolled = scrollY > 12);
    addEventListener('scroll', sc, { passive: true }); sc();

    // Défilement amorti, sauf si l'utilisateur préfère moins de mouvement. Les ancres passent par Lenis.
    let lenis: Lenis | undefined, raf = 0;
    if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
      lenis = new Lenis({ lerp: 0.1, anchors: { offset: -80 } });
      (window as any).__lenis = lenis;
      const tick = (t: number) => { lenis!.raf(t); raf = requestAnimationFrame(tick); };
      raf = requestAnimationFrame(tick);
    }

    // Apparition au défilement : l'observateur, doublé d'un contrôle direct, pour ne jamais laisser une section invisible.
    const reveals = [...document.querySelectorAll<HTMLElement>('.reveal')];
    const show = () => reveals.forEach((n) => { if (!n.classList.contains('in')) { const r = n.getBoundingClientRect(); if (r.top < innerHeight * 0.92 && r.bottom > 0) n.classList.add('in'); } });
    const io = new IntersectionObserver((es) => es.forEach((e) => e.isIntersecting && e.target.classList.add('in')), { threshold: 0.08 });
    reveals.forEach((n) => io.observe(n));
    addEventListener('scroll', show, { passive: true }); addEventListener('resize', show); show(); setTimeout(show, 600);
    return () => { removeEventListener('scroll', sc); removeEventListener('scroll', show); removeEventListener('resize', show); io.disconnect(); cancelAnimationFrame(raf); lenis?.destroy(); delete (window as any).__lenis; };
  });
</script>

<header class="bar-wrap">
  <div class="bar glass-solid" class:scrolled>
    <a class="brand" href="#top"><img src="./icon.svg" alt="" /><span>Auto Clicker</span><small>{tr('Bêta')}</small></a>
    <nav class="links glass-solid" aria-label="Sections">
      <a href="#fonctions">{tr('Fonctionnalités')}</a><a href="#principe">{tr('Principe')}</a><a href="./docs/">{tr('Documentation')}</a><a href="#download">{tr('Télécharger')}</a><a href="#faq">{tr('FAQ')}</a>
      <a href={repo} target="_blank" rel="noopener"><Papicon icon="code" size={16} />{tr('Code source')}</a>
    </nav>
    <div class="right">
      <select class="lang" aria-label={tr('Langue')} value={lang} onchange={(e) => setLang(e.currentTarget.value)}>
        {#each LANGS as l (l)}<option value={l} lang={l} title={NAMES[l]} aria-label={NAMES[l]}>{l.slice(0, 2).toUpperCase()}</option>{/each}
      </select>
      <button class="icon" aria-label={tr(theme === 'dark' ? 'Passer en thème clair' : 'Passer en thème sombre')} onclick={toggleTheme}>
        <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" class:moon={theme === 'dark'}>
          <g class="rays"><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></g>
          <mask id="bm"><rect x="-4" y="-4" width="32" height="32" fill="#fff"/><circle class="bite" cx="17" cy="8" r="4.5" fill="#000"/></mask>
          <circle class="disc" cx="12" cy="12" r="4.5" fill="currentColor" mask="url(#bm)"/>
        </svg>
      </button>
      <a class="btn solid" href="#download">{tr('Télécharger')}</a>
    </div>
  </div>
</header>

<main>
  <section class="hero" id="top">
    <div class="hero-copy">
      <h1>{#each tr('Des clics réguliers, qui ont l’air humains.').split(' ') as w, k}<span style="--w:{k}">{w}</span>{' '}{/each}</h1>
      <p class="lead">{tr('Règle l’intervalle, appuie sur F1, et laisse la souris travailler à ta place.')}</p>
      <div class="cta">
        <a class="btn solid big" href="#download"><Papicon icon="download" size={20} />{tr('Télécharger pour {0}', osName)}</a>
        <a class="btn glass-solid big" href="#fonctions">{tr('Voir ce qu’il fait')}</a>
      </div>
      
    </div>
    <Demo />
  </section>

  <Showcase />
  <Flow />

  <Download {repo} detected={os} />

  <section id="docs" class="faq reveal">
    <h2>{tr('Documentation')}</h2>
    <p class="intro"><a href="./docs/">{tr('Lire la documentation complète')}</a>{lang === 'fr' ? ' ' : ''}{tr(': tutoriel, macros, architecture…')}</p>
    <div class="qs">
      {#each docs as [e, q, a], n}
        <div class="qa glass-solid" class:open={docOpen === n}>
          <button id="d{n}" aria-expanded={docOpen === n} aria-controls="da{n}" onclick={() => (docOpen = docOpen === n ? null : n)}>
            <span class="emo" aria-hidden="true">{e}</span><span class="q">{q}</span><span class="plus" aria-hidden="true"><i></i><i></i></span>
          </button>
          <div class="body" id="da{n}" role="region" aria-labelledby="d{n}"><div class="inner"><p>{@html a}</p></div></div>
        </div>
      {/each}
    </div>
  </section>

  <section id="faq" class="faq reveal">
    <h2>{tr('Questions fréquentes')}</h2>
    <div class="qs">
      {#each faq as [e, q, a], n}
        <div class="qa glass-solid" class:open={open === n}>
          <button id="q{n}" aria-expanded={open === n} aria-controls="a{n}" onclick={() => (open = open === n ? null : n)}>
            <span class="emo" aria-hidden="true">{e}</span><span class="q">{q}</span><span class="plus" aria-hidden="true"><i></i><i></i></span>
          </button>
          <div class="body" id="a{n}" role="region" aria-labelledby="q{n}"><div class="inner"><p>{@html a}</p></div></div>
        </div>
      {/each}
    </div>
  </section>

  <section class="end reveal">
    <h2>{tr('Un bug, une idée ?')}<br /><em>{tr('Dis-le-moi.')}</em></h2>
    <div class="cols">
      <p class="lead2">{tr('Auto Clicker est un projet que je fais évoluer seul. Si quelque chose casse ou manque, ouvre une issue sur GitHub : je les lis toutes.')}</p>
      <div class="links2">
        <a href={repo + '/issues/new'} target="_blank" rel="noopener"><span class="ci"><Papicon icon="add" size={16} /></span>{tr('Ouvrir une issue')}<Papicon icon="external-link" size={14} /></a>
        <a href={repo} target="_blank" rel="noopener"><span class="ci"><Papicon icon="code" size={16} /></span>{tr('Code source')}<Papicon icon="external-link" size={14} /></a>
        <a href="https://klaynight.fr" target="_blank" rel="noopener"><span class="ci"><Papicon icon="person" size={16} /></span>{tr('Klaynight, l’auteur')}<Papicon icon="external-link" size={14} /></a>
      </div>
    </div>
    <span class="wordmark">
      {#each 'Auto Clic'.split('') as ch, k}<i aria-hidden="true" style="--k:{k}">{ch === ' ' ? '\u00a0' : ch}</i>{/each}<a class="kk" style="--k:9" href="https://klaynight.fr" target="_blank" rel="noopener" aria-label={tr('Klaynight, mon portfolio')}>k<span class="tip" aria-hidden="true"><b>Klaynight</b><em>klaynight.fr ↗</em></span></a>{#each 'er'.split('') as ch, k}<i aria-hidden="true" style="--k:{10 + k}">{ch}</i>{/each}
    </span>
  </section>
</main>

<footer>
  <div class="foot">
    <span class="brand"><img src="./icon.svg" alt="" />Auto Clicker</span>
    <a href={repo} target="_blank" rel="noopener">{tr('Code source')}</a><a href={repo + '/issues'} target="_blank" rel="noopener">{tr('Signaler un problème')}</a>
    <small>{tr('Interface @kotbo/ui. Polices Collab Sans et SN Pro (OFL).')}</small>
  </div>
</footer>
