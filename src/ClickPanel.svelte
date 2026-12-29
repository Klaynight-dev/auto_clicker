<!-- Onglet Clic : cadence, rendu humain et options du clic. -->
<script module lang="ts">
  import { Tween } from 'svelte/motion';
  import { cubicOut } from 'svelte/easing';

  // Hors du composant : tout cela survit à l'épinglage, qui démonte la page.
  const edit = $state({ int: false, hum: false, pos: false, timer: false });
  const shown = new Tween(0, { duration: 220, easing: cubicOut }); // le chiffre glisse vers sa nouvelle valeur au lieu de sauter
</script>

<script lang="ts">
  import { SectionCard, ToggleSwitch, FormInput, Button } from '@kotbo/ui';
  import { fly, slide } from 'svelte/transition';
  import AppFilter from './AppFilter.svelte';
  import Icon from './Icon.svelte';
  import Ruler from './Ruler.svelte';
  import Scope from './Scope.svelte';
  import Segmented from './Segmented.svelte';
  import { S, ui, fr, totalMs as total, readout as label, rate as cps } from './state.svelte';
  import { pin, pick } from './pin.svelte';
  import { tr } from './i18n.svelte';

  const cfg = S.cfg;
  const totalMs = $derived(total());
  const readout = $derived(label());
  const rate = $derived(cps());
  $effect(() => { shown.target = rate; });
  const heroNum = $derived(totalMs <= 0 ? '∞' : rate >= 1 ? fr(shown.current) : readout);
  const heroUnit = $derived(tr(totalMs <= 0 ? 'clics en continu' : rate >= 1 ? 'clics par seconde' : 'entre deux clics'));

  // Préréglages : un choix rapide ; « Modifier » ouvre les valeurs détaillées.
  const SPEEDS = [['400', 'Lent'], ['133', 'Normal'], ['74', 'Rapide'], ['40', 'Turbo']] as const;
  const STYLES = { none: [0, 0, false], light: [10, 1, true], natural: [20, 2, true], strong: [40, 6, true] } as const;
  const presets = $derived(SPEEDS.map(([v, l]) => [tr(l), +v] as const));
  const style = $derived(!edit.hum && Object.entries(STYLES).find(([, v]) => v[0] === cfg.intervalJitter && v[1] === cfg.posJitter && v[2] === cfg.pauses)?.[0] || 'custom');
  const setMs = (ms: number) => { if (!ui.running) Object.assign(cfg, { hours: 0, mins: 0, secs: 0, millis: ms }); };
  function setStyle(v: string) {
    if (ui.running) return;
    edit.hum = v === 'custom';
    if (!edit.hum) [cfg.intervalJitter, cfg.posJitter, cfg.pauses] = STYLES[v as keyof typeof STYLES];
  }
  // Ce que le réglage change concrètement, avec les chiffres de l'intervalle choisi.
  const noteOf = (ij: number, pj: number, pauses: boolean) => {
    const j = ij / 100, ms = (v: number) => `${Math.round(v)} ms`;
    if (!ij && !pj) return tr('Aucune variation : chaque clic tombe pile toutes les {0}.', readout);
    return [
      ij ? tr('Chaque clic arrive après {0} à {1} au lieu de {2} fixes.', ms(totalMs * (1 - j)), ms(totalMs * (1 + j)), readout) : '',
      cfg.fixed && pj ? tr("Le point visé bouge d'environ ± {0} px.", pj) : '',
      pauses && totalMs >= 200 ? tr('De courtes pauses se glissent de temps en temps.') : '',
    ].filter(Boolean).join(' ');
  };
  function closeStyle() {
    const near = Object.entries(STYLES).reduce((a, b) => (Math.abs(b[1][0] - cfg.intervalJitter) < Math.abs(a[1][0] - cfg.intervalJitter) ? b : a));
    setStyle(near[0]);
  }
  // Minuterie (rarement utile, repliée) : saisie en secondes, enregistrée en millisecondes.
  const toMs = (v: string) => Math.min(86_400_000, Math.max(0, Math.round(Number(v) * 1000) || 0));
  const timed = $derived([
    cfg.durationMs ? tr('arrêt après {0} s', fr(cfg.durationMs / 1000)) : '',
    cfg.startDelayMs ? tr('départ dans {0} s', fr(cfg.startDelayMs / 1000)) : '',
  ].filter(Boolean).join(' · '));

  const dot = $derived({
    x: Math.min(100, Math.max(0, ((cfg.x - (pin.shot?.x ?? 0)) / (pin.shot?.w ?? screen.width * devicePixelRatio)) * 100)),
    y: Math.min(100, Math.max(0, ((cfg.y - (pin.shot?.y ?? 0)) / (pin.shot?.h ?? screen.height * devicePixelRatio)) * 100)),
  });
</script>

  <section class="col l">
    <div class="panel card d0 cad">
      <div class="phead">
        <b>{tr('Cadence')}</b>
        <button class="link" onclick={() => (edit.int = !edit.int)} disabled={ui.running}>
          {tr(edit.int ? '‹ Revenir à la règle' : 'Régler l’intervalle précisément ›')}
        </button>
      </div>
      <div class="big">
        <strong class="tnum">{heroNum}</strong>
        <span>{heroUnit}</span>
        {#if totalMs > 0}<em class="tnum">{tr('1 clic / {0}', readout)}</em>{/if}
      </div>
      {#if edit.int}
        <div class="units" in:fly={{ y: 6, duration: 180 }}>
          <FormInput type="number" label={tr('Heures')} bind:value={cfg.hours} disabled={ui.running} />
          <FormInput type="number" label={tr('Minutes')} bind:value={cfg.mins} disabled={ui.running} />
          <FormInput type="number" label={tr('Secondes')} bind:value={cfg.secs} disabled={ui.running} />
          <FormInput type="number" label={tr('Millisecondes')} bind:value={cfg.millis} disabled={ui.running} />
        </div>
      {:else}
        <div class="cadbody" in:fly={{ y: 6, duration: 180 }}>
          <Ruler ms={totalMs} {presets} onchange={setMs} disabled={ui.running} label={tr('Cadence en clics par seconde')} />
          <Scope ms={totalMs} jitter={cfg.intervalJitter} running={ui.running} />
        </div>
      {/if}
    </div>

    <div class="panel card d1">
      <div class="phead">
        <b>{tr('Rendu humain')}</b>
        <Button variant="secondary" size="sm" onclick={() => (style === 'custom' ? closeStyle() : setStyle('custom'))} disabled={ui.running}>{tr(style === 'custom' ? 'Terminé' : 'Modifier')}</Button>
      </div>
      {#if style === 'custom'}
        <div class="sliders" in:fly={{ y: 6, duration: 180 }}>
          <div class="slider">
            <div class="head"><span class="name">{tr('Intervalle')}</span><b class="tnum">± {cfg.intervalJitter} %</b></div>
            <input type="range" min="0" max="60" aria-label={tr("Variation d'intervalle")} bind:value={cfg.intervalJitter} ondblclick={() => (cfg.intervalJitter = 20)} title={tr('Double-clic : valeur par défaut')} disabled={ui.running} />
          </div>
          <div class="slider">
            <div class="head"><span class="name">{tr('Position')}</span><b class="tnum">± {cfg.posJitter} px</b></div>
            <input type="range" min="0" max="20" aria-label={tr('Variation de position')} bind:value={cfg.posJitter} ondblclick={() => (cfg.posJitter = 2)} title={tr('Double-clic : valeur par défaut')} disabled={ui.running || !cfg.fixed} />
          </div>
          <div class="inline">
            <div><div class="name">{tr('Pauses aléatoires')}</div><div class="hint">{tr('Pauses de 0,3 à 1,5 s, seulement au-dessus de 200 ms')}</div></div>
            <ToggleSwitch checked={cfg.pauses} onToggle={(v) => (cfg.pauses = v)} ariaLabel={tr('Pauses aléatoires')} disabled={ui.running} />
          </div>
        </div>
      {:else}
        <div in:fly={{ y: 6, duration: 180 }}>
          <Segmented label="Style" stretch value={style} onchange={setStyle}
            options={([['none', 'Aucun'], ['light', 'Léger'], ['natural', 'Naturel'], ['strong', 'Lourd']] as const).map(([value, l]) => ({ value, label: tr(l), hint: noteOf(...STYLES[value]) }))} />
        </div>
      {/if}
    </div>
  </section>

  <section class="col">
    <SectionCard flush class="rows card d2">
      <div class="row">
        <div class="name">{tr('Bouton de la souris')}</div>
        <Segmented label={tr('Bouton de la souris')} stretch value={cfg.button} onchange={(v) => (cfg.button = v)}
          options={[{ value: 'left', label: tr('Gauche') }, { value: 'middle', label: tr('Milieu') }, { value: 'right', label: tr('Droit') }]} />
      </div>
      <div class="row inline">
        <div><div class="name">{tr('Double clic')}</div></div>
        <ToggleSwitch checked={cfg.double} onToggle={(v) => (cfg.double = v)} ariaLabel={tr('Double clic')} disabled={ui.running} />
      </div>
      <div class="row">
        <div class="row inline" style="padding:0;border:0">
          <div class="name">{tr('Maintenir pour cliquer')}<span class="info" tabindex="0" role="img" title={tr("Le clic tourne tant que tu maintiens le raccourci ou le bouton de la souris, et s'arrête dès que tu le relâches.")} aria-label={tr("Le clic tourne tant que tu maintiens le raccourci ou le bouton de la souris, et s'arrête dès que tu le relâches.")}>i</span></div>
          <ToggleSwitch checked={S.hold} onToggle={(v) => (S.hold = v)} ariaLabel={tr('Cliquer uniquement tant que le raccourci ou le bouton de la souris est maintenu')} />
        </div>
        {#if S.hold}
          <div transition:slide={{ duration: 280, easing: cubicOut }}>
            <Segmented label={tr('Ce qu’on maintient')} stretch value={S.holdBy} onchange={(v) => (S.holdBy = v)}
              options={[{ value: 'key', label: tr('Le raccourci') }, { value: 'mouse', label: tr('Le bouton de la souris') }]} />
          </div>
        {/if}
      </div>
      <div class="row">
        <AppFilter bind:mode={cfg.appMode} bind:apps={cfg.apps} disabled={ui.running} />
      </div>
      <div class="row">
        <div class="rhead"><div class="name">{tr('Répétition')}</div>
        <Segmented label={tr('Répétition')} stretch value={cfg.repeat === null ? 'inf' : 'n'}
          onchange={(v) => (cfg.repeat = v === 'inf' ? null : 1)}
          options={[{ value: 'inf', label: tr("Jusqu'à l'arrêt") }, { value: 'n', label: tr('Nombre de fois') }]} /></div>
        {#if cfg.repeat !== null}
          <div transition:slide={{ duration: 280, easing: cubicOut }}>
            <FormInput type="number" ariaLabel={tr('Nombre de répétitions')} bind:value={cfg.repeat} disabled={ui.running} />
          </div>
        {/if}
      </div>
      <div class="row">
        <div class="rhead">
          <div><div class="name">{tr('Minuterie')}</div>{#if timed}<div class="hint tnum">{timed}</div>{/if}</div>
          <Button variant="secondary" size="sm" aria-expanded={edit.timer} onclick={() => (edit.timer = !edit.timer)}>{tr(edit.timer ? 'Terminé' : 'Modifier')}</Button>
        </div>
        {#if edit.timer}
          <div class="timer" transition:slide={{ duration: 280, easing: cubicOut }}>
            <label>{tr('Arrêter après (s)')}<input class="ainp num" type="number" min="0" placeholder={tr('jamais')} value={cfg.durationMs ? cfg.durationMs / 1000 : ''} onchange={(e) => (cfg.durationMs = toMs(e.currentTarget.value) || null)} disabled={ui.running} /></label>
            <label>{tr('Démarrer après (s)')}<input class="ainp num" type="number" min="0" placeholder="0" value={cfg.startDelayMs ? cfg.startDelayMs / 1000 : ''} onchange={(e) => (cfg.startDelayMs = toMs(e.currentTarget.value))} disabled={ui.running} /></label>
            <div class="hint">{tr('Vaut aussi pour les macros. Pas de départ différé avec « Maintenir ».')}</div>
          </div>
        {/if}
      </div>
      <div class="row">
        <div class="rhead"><div class="name">{tr('Où cliquer')}</div>
        <Segmented label={tr('Position')} stretch value={cfg.fixed ? 'fixed' : 'current'} onchange={(v) => (cfg.fixed = v === 'fixed')}
          options={[{ value: 'current', label: tr('Sous le curseur') }, { value: 'fixed', label: tr('Position fixe') }]} /></div>
        {#if cfg.fixed}
          <div class="where" transition:slide={{ duration: 280, easing: cubicOut }}>
            <div class="screen" style="aspect-ratio:{pin.shot ? pin.shot.w / pin.shot.h : 104 / 64};{pin.shot ? `background-image:url(${pin.shot.url})` : ''}"><i style="left:{dot.x}%;top:{dot.y}%"></i></div>
            <div class="wcol">
              {#if edit.pos}
                <div class="xy">
                  <FormInput type="number" label="X" bind:value={cfg.x} disabled={ui.running} />
                  <FormInput type="number" label="Y" bind:value={cfg.y} disabled={ui.running} />
                </div>
              {:else}
                <span class="tnum coords">X {cfg.x} · Y {cfg.y}</span>
              {/if}
              <div class="wbtns">
                <Button variant="secondary" size="sm" onclick={pick} disabled={ui.running}><Icon name="pin" size={14} />{tr('Capturer le point')}</Button>
                <button class="ghost" onclick={() => (edit.pos = !edit.pos)}>{edit.pos ? 'OK' : tr('Modifier')}</button>
              </div>
            </div>
          </div>
        {/if}
      </div>
    </SectionCard>
  </section>
