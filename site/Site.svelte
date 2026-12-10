<script lang="ts">
  import { Papicon } from '@kotbo/ui';
  import { onMount } from 'svelte';
  import Demo from './Demo.svelte';
  import Showcase from './Showcase.svelte';
  import Flow from './Flow.svelte';
  import Download from './Download.svelte';

  const repo = 'https://github.com/Klaynight-dev/auto_clicker';
  // Détection par user-agent : sert seulement à mettre une carte en avant.
  const ua = navigator.userAgent;
  const os = /Windows/i.test(ua) ? 'windows' : /Mac/i.test(ua) ? 'macos' : /Linux|X11/i.test(ua) ? 'linux' : 'windows';
  const osName = { windows: 'Windows', macos: 'macOS', linux: 'Linux' }[os];
  let open = $state<number | null>(0);
  const faq = [
    ['💸', 'C’est gratuit ?', 'Oui. Le code est ouvert sur GitHub, tu peux tout lire avant de lancer quoi que ce soit.'],
    ['🖥️', 'Ça marche sur quoi ?', 'Je le développe et je le teste sur Windows. Les versions macOS et Linux arrivent quand elles sont prêtes, sans date promise.'],
    ['🎮', 'Je peux l’utiliser dans un jeu ?', 'Techniquement oui, mais beaucoup de jeux et de sites interdisent les auto-clickers. Lis leurs règles avant : c’est toi qui risques le bannissement.'],
    ['🔒', 'Il envoie des données quelque part ?', 'Non. Tout reste sur ton PC, il n’y a ni compte ni connexion.'],
  ];

  let theme = $state(document.documentElement.dataset.theme as 'dark' | 'light');
  let scrolled = $state(false);
  function toggleTheme(e: MouseEvent) {
    const next = theme === 'dark' ? 'light' : 'dark';
    const apply = () => { theme = next; document.documentElement.dataset.theme = next; localStorage.setItem('theme', next); };
    const root = document.documentElement;
    if (!document.startViewTransition || matchMedia('(prefers-reduced-motion: reduce)').matches) {
      root.classList.add('theming'); apply(); setTimeout(() => root.classList.remove('theming'), 600); return;
    }
    // Le nouveau thème s'étend en cercle depuis le bouton.
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2;
    const end = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
    document.startViewTransition(apply).ready.then(() => root.animate(
      { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${end}px at ${x}px ${y}px)`] },
      { duration: 750, easing: 'cubic-bezier(.4,0,.2,1)', pseudoElement: '::view-transition-new(root)' }));
  }

  onMount(() => {
    const sc = () => (scrolled = scrollY > 12);
    addEventListener('scroll', sc, { passive: true }); sc();
    const io = new IntersectionObserver((es) => es.forEach((e) => e.isIntersecting && e.target.classList.add('in')), { threshold: 0.12 });
    document.querySelectorAll('.reveal').forEach((n) => io.observe(n));
    return () => { removeEventListener('scroll', sc); io.disconnect(); };
  });
</script>

<header class="bar-wrap">
  <div class="bar glass-solid" class:scrolled>
    <a class="brand" href="#top"><img src="./icon.svg" alt="" /><span>Auto Clicker</span><small>Bêta</small></a>
    <nav class="links glass-solid" aria-label="Sections">
      <a href="#fonctions">Fonctionnalités</a><a href="#principe">Principe</a><a href="#download">Télécharger</a><a href="#faq">FAQ</a>
      <a href={repo} target="_blank" rel="noopener"><Papicon icon="code" size={16} />Code source</a>
    </nav>
    <div class="right">
      <button class="icon" aria-label="Passer en thème {theme === 'dark' ? 'clair' : 'sombre'}" onclick={toggleTheme}>
        <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" class:moon={theme === 'dark'}>
          <g class="rays"><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></g>
          <mask id="bm"><rect x="-4" y="-4" width="32" height="32" fill="#fff"/><circle class="bite" cx="17" cy="8" r="4.5" fill="#000"/></mask>
          <circle class="disc" cx="12" cy="12" r="4.5" fill="currentColor" mask="url(#bm)"/>
        </svg>
      </button>
      <a class="btn solid" href="#download">Télécharger</a>
    </div>
  </div>
</header>

<main>
  <section class="hero" id="top">
    <div class="hero-copy">
      <h1><span style="--w:0">Des</span> <span style="--w:1">clics</span> <span style="--w:2">réguliers,</span> <span style="--w:3">qui</span> <span style="--w:4">ont</span> <span style="--w:5">l’air</span> <span style="--w:6">humains.</span></h1>
      <p class="lead">Règle l’intervalle, appuie sur F1, et laisse la souris travailler à ta place.</p>
      <div class="cta">
        <a class="btn solid big" href="#download"><Papicon icon="download" size={20} />Télécharger pour {osName}</a>
        <a class="btn glass-solid big" href="#fonctions">Voir ce qu’il fait</a>
      </div>
      
    </div>
    <Demo />
  </section>

  <Showcase />
  <Flow />

  <Download {repo} detected={os} />

  <section id="faq" class="faq reveal">
    <h2>Questions fréquentes</h2>
    <div class="qs">
      {#each faq as [e, q, a], n}
        <div class="qa glass-solid" class:open={open === n}>
          <button id="q{n}" aria-expanded={open === n} aria-controls="a{n}" onclick={() => (open = open === n ? null : n)}>
            <span class="emo" aria-hidden="true">{e}</span><span class="q">{q}</span><span class="plus" aria-hidden="true"><i></i><i></i></span>
          </button>
          <div class="body" id="a{n}" role="region" aria-labelledby="q{n}"><div class="inner"><p>{a}</p></div></div>
        </div>
      {/each}
    </div>
  </section>

  <section class="end reveal">
    <h2>Un bug, une idée&nbsp;?<br /><em>Dis-le-moi.</em></h2>
    <div class="cols">
      <p class="lead2">Auto Clicker est un projet que je fais évoluer seul. Si quelque chose casse ou manque, ouvre une issue sur GitHub : je les lis toutes.</p>
      <div class="links2">
        <a href={repo + '/issues/new'} target="_blank" rel="noopener"><span class="ci"><Papicon icon="add" size={16} /></span>Ouvrir une issue<Papicon icon="external-link" size={14} /></a>
        <a href={repo} target="_blank" rel="noopener"><span class="ci"><Papicon icon="code" size={16} /></span>Code source<Papicon icon="external-link" size={14} /></a>
        <a href="https://klaynight.fr" target="_blank" rel="noopener"><span class="ci"><Papicon icon="person" size={16} /></span>Klaynight, l’auteur<Papicon icon="external-link" size={14} /></a>
      </div>
    </div>
    <span class="wordmark">
      {#each 'Auto Clic'.split('') as ch, k}<i aria-hidden="true" style="--k:{k}">{ch === ' ' ? '\u00a0' : ch}</i>{/each}<a class="kk" style="--k:9" href="https://klaynight.fr" target="_blank" rel="noopener" aria-label="Klaynight, mon portfolio">k<span class="tip" aria-hidden="true"><b>Klaynight</b><em>klaynight.fr ↗</em></span></a>{#each 'er'.split('') as ch, k}<i aria-hidden="true" style="--k:{10 + k}">{ch}</i>{/each}
    </span>
  </section>
</main>

<footer>
  <div class="foot">
    <span class="brand"><img src="./icon.svg" alt="" />Auto Clicker</span>
    <a href={repo} target="_blank" rel="noopener">Code source</a><a href={repo + '/issues'} target="_blank" rel="noopener">Signaler un problème</a>
    <small>Interface @kotbo/ui. Polices Collab Sans et SN Pro (OFL).</small>
  </div>
</footer>
