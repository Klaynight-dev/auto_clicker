<script lang="ts">
  import { marked } from 'marked';

  // Les pages sont les fichiers de docs/ : une seule source, lisible aussi sur GitHub.
  const raw = import.meta.glob('../../docs/*.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
  const imgs = import.meta.glob('../../docs/img/*', { query: '?url', import: 'default', eager: true }) as Record<string, string>;
  const vids = import.meta.glob('../../docs/video/*', { query: '?url', import: 'default', eager: true }) as Record<string, string>;
  const repo = 'https://github.com/Klaynight-dev/auto_clicker';
  const pages: [string, string][] = [['README', 'Présentation'], ['tutoriel', 'Tutoriel'], ['utilisation', 'Utilisation'], ['testeur', 'Testeur'], ['macros', 'Macros'], ['humanisation', 'Humanisation'], ['architecture', 'Architecture'], ['developpement', 'Développement']];
  const src = (id: string) => raw[`../../docs/${id}.md`] ?? '';

  let id = $state(location.hash.slice(1));
  const known = (s: string) => pages.some(([p]) => p === s);
  if (!known(id)) id = 'README';
  addEventListener('hashchange', () => { const h = location.hash.slice(1); id = known(h) ? h : 'README'; scrollTo(0, 0); });

  const html = $derived(
    (marked.parse(src(id), { async: false }) as string)
      .replace(/src="img\/([^"]+)"/g, (_, f) => `src="${imgs[`../../docs/img/${f}`]}"`) // images de docs/img, empaquetées par Vite
      .replace(/src="video\/([^"]+)"/g, (_, f) => `src="${vids[`../../docs/video/${f}`]}"`)
      .replace(/href="([\w-]+)\.md"/g, (_, p) => `href="#${p === 'README' ? '' : p}"`)       // liens entre pages
      .replace(/href="\.\.\/(\.github[^"]*)"/g, `href="${repo}/blob/main/$1"`),             // fichiers hors de docs/
  );
  $effect(() => { document.title = `${pages.find(([p]) => p === id)![1]} — Documentation Auto Clicker`; });
</script>

<header class="bar-wrap">
  <div class="bar glass-solid scrolled">
    <a class="brand" href="../"><img src="../icon.svg" alt="" /><span>Auto Clicker</span><small>Docs</small></a>
    <div class="right"><a class="btn solid" href="../#download">Télécharger</a></div>
  </div>
</header>

<div class="docs">
  <nav aria-label="Documentation">
    {#each pages as [p, label]}
      <a href={p === 'README' ? '#' : `#${p}`} aria-current={id === p ? 'page' : undefined}>{label}</a>
    {/each}
    <a href="{repo}/tree/main/docs" target="_blank" rel="noopener">Sur GitHub ↗</a>
  </nav>
  <article>{@html html}</article>
</div>
