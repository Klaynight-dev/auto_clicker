<!-- Onglet Testeur : zone de clic, courbe des intervalles et statistiques. -->
<script lang="ts">
  import { SectionCard } from '@kotbo/ui';
  import { S, ui, fr, keyName } from './state.svelte';
  import { T, MAX, hit, reset, stats } from './tester.svelte';
  import { tr } from './i18n.svelte';

  const W = 300, H = 100;
  const st = $derived(stats());
  const curve = $derived.by(() => {
    const a = T.intervals;
    if (a.length < 2 || !st) return null;
    const top = Math.max(...a) * 1.2;
    const pts = a.map((v, i) => [((MAX - a.length + i) / (MAX - 1)) * W, H - (v / top) * H]);
    let d = `M${pts[0][0]},${pts[0][1]}`;
    for (let i = 1; i < pts.length; i++) {
      const [x0, y0] = pts[i - 1], [x1, y1] = pts[i], mx = (x0 + x1) / 2;
      d += ` C${mx},${y0} ${mx},${y1} ${x1},${y1}`;
    }
    const end = pts[pts.length - 1];
    return { d, area: `${d} L${end[0]},${H} L${pts[0][0]},${H} Z`, mean: H - (st.mean / top) * H, top, end };
  });
</script>

  <section class="col">
    <div class="pad card d0" role="button" tabindex="-1" aria-label={tr('Zone de test des clics')}
      onpointerdown={hit} oncontextmenu={(e) => e.preventDefault()} class:live={ui.running}>
      {#each T.ripples as r (r.id)}
        <i class="ripple" style="left:{r.x}px;top:{r.y}px" onanimationend={() => (T.ripples = T.ripples.filter((x) => x.id !== r.id))}></i>
      {/each}
      <div class="padtxt">
        <strong class="tnum">{T.clicks}</strong>
        <span>{tr(T.clicks === 1 ? 'clic reçu' : 'clics reçus')}</span>
      </div>
      <p>{tr('Cliquez ici, ou placez le curseur sur la zone puis appuyez sur {0}.', keyName(S.hk.clic))}</p>
    </div>
  </section>

  <section class="col">
    <SectionCard class="card chart d1">
      <div class="chead"><span class="name">{tr('Intervalle entre les clics')}</span>
        <button class="ghost" onclick={reset} disabled={!T.clicks}>{tr('Réinitialiser')}</button></div>
      <div class="plot">
        {#if curve}
          <svg viewBox="0 0 {W} {H}" preserveAspectRatio="none" aria-hidden="true">
            <defs><linearGradient id="fill" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="currentColor" stop-opacity=".28" /><stop offset="1" stop-color="currentColor" stop-opacity="0" />
            </linearGradient></defs>
            {#each [0.25, 0.5, 0.75] as g}<line class="grid" x1="0" x2={W} y1={H * g} y2={H * g} />{/each}
            <path d={curve.area} fill="url(#fill)" />
            <line class="avg" x1="0" x2={W} y1={curve.mean} y2={curve.mean} />
            <path class="line" d={curve.d} />
          </svg>
          <i class="dot" style="left:{(curve.end[0] / W) * 100}%;top:{(curve.end[1] / H) * 100}%"></i>
          <span class="ymax tnum">{Math.round(curve.top)} ms</span>
          <span class="ymean tnum" style="top:{(curve.mean / H) * 100}%">{tr('moy. {0} ms', Math.round(st?.mean ?? 0))}</span>
        {:else}
          <div class="empty">{tr('Cliquez au moins deux fois pour voir la courbe.')}</div>
        {/if}
      </div>
    </SectionCard>

    <div class="stats card d2">
      <div><span>{tr('Débit réel')}</span><b class="tnum">{st ? fr(st.cps) : '–'}<small> {tr('clics/s')}</small></b></div>
      <div><span>{tr('Régularité (écart-type)')}</span><b class="tnum">{st ? '± ' + Math.round(st.sd) : '–'}<small> ms</small></b></div>
      <div><span>{tr('Plus court')}</span><b class="tnum">{st ? Math.round(st.min) : '–'}<small> ms</small></b></div>
      <div><span>{tr('Plus long')}</span><b class="tnum">{st ? Math.round(st.max) : '–'}<small> ms</small></b></div>
    </div>
  </section>
