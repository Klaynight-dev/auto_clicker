<script lang="ts">
  import Segmented from './Segmented.svelte';
  import { SectionCard, ToggleSwitch, FormInput, Button } from '@kotbo/ui';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';
  import { Tween } from 'svelte/motion';
  import { fly, slide } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import icon from '../app-icon.svg';

  let cfg = $state({
    hours: 0, mins: 0, secs: 0, millis: 100,
    button: 'left', double: false,
    repeat: null as number | null,
    fixed: false, x: 0, y: 0,
    intervalJitter: 20, posJitter: 2, pauses: true,
  });
  let running = $state(false);

  // Macro et touches déclencheurs : gardés d'une session à l'autre.
  type Step = { x: number; y: number; button: string; delay: number };
  const saved = JSON.parse(localStorage.getItem('ac') ?? '{}');
  let steps = $state<Step[]>(saved.steps ?? []);
  let hk = $state<Record<'clic' | 'macro', string>>({ clic: 'F1', macro: 'F2', ...saved.hk });
  let capturing = $state<'clic' | 'macro' | null>(null);
  let hkErr = $state('');
  let arming = $state(0); // secondes restantes avant la capture d'un point de macro
  let corner = $state<string>(saved.corner ?? 'br');
  let pinned = $state(false);
  let menu = $state(false); // popover des touches déclencheurs
  $effect(() => localStorage.setItem('ac', JSON.stringify({ steps, hk, corner })));
  const setPin = (on: boolean, c = corner) => {
    corner = c;
    pinned = on;
    menu = false;
    invoke('pin', { on, corner: c });
  };

  const toggle = (mode: 'clic' | 'macro' = 'clic') => {
    if (running) return invoke('stop');
    if (mode === 'macro' && !steps.length) return;
    return invoke('start', { cfg: { ...$state.snapshot(cfg), steps: mode === 'macro' ? $state.snapshot(steps) : [] } });
  };
  const keyName = (k: string) => k.replace(/Key|Digit/g, '').replace(/\b(ctrl|alt|shift)\b/g, (m) => m[0].toUpperCase() + m.slice(1));
  const applyKeys = () => invoke('set_hotkeys', { keys: Object.entries(hk) }).then(() => (hkErr = ''), (e) => (hkErr = String(e)));
  function onkey(e: KeyboardEvent) {
    if (!capturing) return;
    e.preventDefault();
    if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
    if (e.code !== 'Escape') {
      hk[capturing] = [e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift', e.code].filter(Boolean).join('+');
      applyKeys();
    }
    capturing = null;
  }
  // Compte à rebours pour laisser le temps d'aller placer la souris, puis lit sa position.
  function addStep() {
    arming = 3;
    const t = setInterval(async () => {
      if (--arming > 0) return;
      clearInterval(t);
      const p = await invoke<[number, number] | null>('cursor');
      if (p) steps.push({ x: p[0], y: p[1], button: 'left', delay: 500 });
    }, 1000);
  }
  async function pick() {
    const p = await invoke<[number, number] | null>('cursor');
    if (p) [cfg.x, cfg.y, cfg.fixed] = [p[0], p[1], true];
  }

  // Lecture de l'intervalle total : le chiffre que l'utilisateur veut vraiment voir.
  const totalMs = $derived(((cfg.hours * 60 + cfg.mins) * 60 + cfg.secs) * 1000 + cfg.millis);
  const readout = $derived.by(() => {
    const ms = totalMs;
    if (ms < 1000) return `${ms} ms`;
    const s = ms / 1000;
    if (s < 60) return `${+s.toFixed(2)} s`;
    const [h, m, sec] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60), Math.round(s % 60)];
    return [h && `${h} h`, m && `${m} min`, sec && `${sec} s`].filter(Boolean).join(' ');
  });
  const rate = $derived(totalMs > 0 ? (cfg.double ? 2000 : 1000) / totalMs : 0);
  const rateLabel = $derived(
    totalMs <= 0 ? 'Intervalle nul : clics en continu'
      : rate >= 1 ? `≈ ${+rate.toFixed(1)} clics / seconde`
      : `≈ 1 clic toutes les ${readout}`);

  // Le chiffre glisse vers sa nouvelle valeur au lieu de sauter.
  const shown = new Tween(0, { duration: 220, easing: cubicOut });
  $effect(() => { shown.target = totalMs; });
  const fmt = (ms: number) => {
    if (ms < 1000) return `${Math.round(ms)} ms`;
    const s = ms / 1000;
    if (s < 60) return `${+s.toFixed(2)} s`;
    return readout;
  };

  const win = getCurrentWindow();
  let tab = $state<'clic' | 'macro' | 'test'>('clic');

  // ── Testeur : capte chaque clic reçu (manuel ou automatique) et trace la courbe des intervalles ──
  const MAX = 60, GAP = 5000, W = 300, H = 100;
  let last = 0;
  let intervals = $state<number[]>([]);
  let clicks = $state(0);
  let ripples = $state<{ id: number; x: number; y: number }[]>([]);
  let rid = 0;

  function hit(e: PointerEvent) {
    const now = performance.now();
    if (last) intervals = now - last > GAP ? [] : [...intervals, now - last].slice(-MAX); // pause longue = nouvelle série
    last = now;
    clicks++;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    ripples.push({ id: rid++, x: e.clientX - r.left, y: e.clientY - r.top });
  }
  const reset = () => { intervals = []; clicks = 0; last = 0; };

  const st = $derived.by(() => {
    const a = intervals;
    if (!a.length) return null;
    const mean = a.reduce((t, v) => t + v, 0) / a.length;
    const sd = Math.sqrt(a.reduce((t, v) => t + (v - mean) ** 2, 0) / a.length);
    return { mean, sd, min: Math.min(...a), max: Math.max(...a), cps: 1000 / mean };
  });
  const curve = $derived.by(() => {
    const a = intervals;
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

  // One button: shows the state of the update and does check → download → install → relaunch.
  type Update = import('@tauri-apps/plugin-updater').Update;
  let upd = $state<'checking' | 'uptodate' | 'available' | 'installing' | 'error'>('checking');
  let found = null as Update | null;
  let progress = $state(0);

  async function check() {
    upd = 'checking';
    try {
      // Loaded lazily so the updater never delays the first paint.
      found = await (await import('@tauri-apps/plugin-updater')).check();
      upd = found ? 'available' : 'uptodate';
    } catch {
      upd = 'error';
    }
  }
  async function install() {
    if (!found) return;
    upd = 'installing';
    let total = 0, got = 0;
    try {
      await found.downloadAndInstall((e) => {
        if (e.event === 'Started') total = e.data.contentLength ?? 0;
        if (e.event === 'Progress') progress = total ? Math.round((got += e.data.chunkLength) / total * 100) : 0;
      });
      await (await import('@tauri-apps/plugin-process')).relaunch();
    } catch {
      upd = 'error';
    }
  }
  const updLabel = $derived({
    checking: 'Vérification…',
    uptodate: 'À jour',
    available: `Mettre à jour · v${found?.version ?? ''}`,
    installing: `Installation ${progress} %`,
    error: 'Mise à jour indisponible · réessayer',
  }[upd]);

  onMount(() => {
    // La fenêtre est déjà affichée par index.html ; la recherche de mise à jour attend que le premier rendu soit passé.
    const t = setTimeout(check, 1200);
    const subs = [listen<boolean>('running', (e) => (running = e.payload)), listen<'clic' | 'macro'>('hotkey', (e) => !capturing && toggle(e.payload))];
    applyKeys();
    return () => { clearTimeout(t); subs.forEach((s) => s.then((off) => off())); };
  });
</script>

<svelte:window onkeydown={onkey} onpointerdown={(e) => menu && !(e.target as Element).closest('.hkwrap') && (menu = false)} />

{#snippet keyRow(m: 'clic' | 'macro', label: string)}
  <div class="hkrow">
    <span>{label}</span>
    <button class="keycap" class:on={capturing === m} onclick={() => (capturing = m)} disabled={running}>
      {capturing === m ? 'Appuyez sur une touche…' : keyName(hk[m])}
    </button>
  </div>
{/snippet}

{#if pinned}
<div class="mini">
  <header data-tauri-drag-region>
    <b>Auto Clicker</b>
    <div class="corners" role="group" aria-label="Coin d'affichage">
      {#each [['tl', '↖'], ['tr', '↗'], ['bl', '↙'], ['br', '↘']] as [c, a]}
        <button class:on={corner === c} aria-label="Coin {c}" onclick={() => setPin(true, c)}>{a}</button>
      {/each}
    </div>
    <button class="ghost" aria-label="Agrandir" title="Revenir à la fenêtre normale" onclick={() => setPin(false)}>⤢</button>
  </header>
  <div class="units">
    <FormInput type="number" label="Secondes" bind:value={cfg.secs} disabled={running} />
    <FormInput type="number" label="Millisecondes" bind:value={cfg.millis} disabled={running} />
  </div>
  <button class="go" class:stop={running} onclick={() => toggle()}>
    <span class="halo"></span>
    {running ? 'Arrêter' : 'Démarrer'} <kbd>{keyName(hk.clic)}</kbd>
  </button>
</div>
{:else}
<div class="shell">
  <header class="top" data-tauri-drag-region>
    <img src={icon} alt="" />
    <h1>Auto Clicker</h1>
    <div class="tabs" role="tablist" aria-label="Sections" style="--i:{['clic', 'macro', 'test'].indexOf(tab)}">
      <i class="thumb"></i>
      <button role="tab" aria-selected={tab === 'clic'} onclick={() => (tab = 'clic')}>Clic</button>
      <button role="tab" aria-selected={tab === 'macro'} onclick={() => (tab = 'macro')}>Macro</button>
      <button role="tab" aria-selected={tab === 'test'} onclick={() => (tab = 'test')}>Testeur</button>
    </div>
    <div class="grow" data-tauri-drag-region></div>
    <button class="upd" aria-label="Épingler" title="Épingler en petit, par-dessus les autres fenêtres" onclick={() => setPin(true)}>Épingler</button>
    <button class="upd" class:avail={upd === 'available'} onclick={upd === 'available' ? install : check}
      disabled={upd === 'checking' || upd === 'installing'}>{updLabel}</button>
    <div class="win">
      <button aria-label="Réduire" onclick={() => win.minimize()}>
        <svg viewBox="0 0 12 12"><path d="M2 6h8" /></svg>
      </button>
      <button class="close" aria-label="Fermer" onclick={() => win.close()}>
        <svg viewBox="0 0 12 12"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg>
      </button>
    </div>
  </header>

  {#key tab}
  <main class="page" in:fly={{ y: 10, duration: 220, easing: cubicOut }}>
    {#if tab === 'clic'}
      <section class="col">
        <SectionCard class="hero card d0">
          <div class="readout">
            <strong class="tnum">{fmt(shown.current)}</strong>
            <span>{rateLabel}</span>
          </div>
          <div class="units">
            <FormInput type="number" label="Heures" bind:value={cfg.hours} disabled={running} />
            <FormInput type="number" label="Minutes" bind:value={cfg.mins} disabled={running} />
            <FormInput type="number" label="Secondes" bind:value={cfg.secs} disabled={running} />
            <FormInput type="number" label="Millisecondes" bind:value={cfg.millis} disabled={running} />
          </div>
        </SectionCard>

        <SectionCard flush class="rows card d1" title="Humanisation">
          <div class="row sliders">
            <div class="slider">
              <div class="head"><span class="name">Intervalle</span><b class="tnum">± {cfg.intervalJitter} %</b></div>
              <input type="range" min="0" max="60" aria-label="Variation d'intervalle" bind:value={cfg.intervalJitter} disabled={running} />
            </div>
            <div class="slider">
              <div class="head"><span class="name">Position</span><b class="tnum">± {cfg.posJitter} px</b></div>
              <input type="range" min="0" max="20" aria-label="Variation de position" bind:value={cfg.posJitter} disabled={running || !cfg.fixed} />
            </div>
          </div>
          <div class="row inline">
            <div><div class="name">Pauses aléatoires</div><div class="hint">De courtes pauses, comme une vraie main</div></div>
            <ToggleSwitch checked={cfg.pauses} onToggle={(v) => (cfg.pauses = v)} ariaLabel="Pauses aléatoires" disabled={running} />
          </div>
        </SectionCard>
      </section>

      <section class="col">
        <SectionCard flush class="rows card d2">
          <div class="row pair">
            <div class="name">Bouton</div>
            <Segmented label="Bouton" stretch value={cfg.button} onchange={(v) => (cfg.button = v)}
              options={[{ value: 'left', label: 'Gauche' }, { value: 'middle', label: 'Milieu' }, { value: 'right', label: 'Droit' }]} />
          </div>
          <div class="row inline">
            <div><div class="name">Double clic</div><div class="hint">Deux clics à chaque cycle</div></div>
            <ToggleSwitch checked={cfg.double} onToggle={(v) => (cfg.double = v)} ariaLabel="Double clic" disabled={running} />
          </div>
          <div class="row pair">
            <div class="name">Répétition</div>
            <Segmented label="Répétition" stretch value={cfg.repeat === null ? 'inf' : 'n'}
              onchange={(v) => (cfg.repeat = v === 'inf' ? null : 1)}
              options={[{ value: 'inf', label: "Jusqu'à l'arrêt" }, { value: 'n', label: 'Nombre de fois' }]} />
            {#if cfg.repeat !== null}
              <div class="more" transition:slide={{ duration: 200 }}>
                <FormInput type="number" ariaLabel="Nombre de répétitions" bind:value={cfg.repeat} disabled={running} />
              </div>
            {/if}
          </div>
          <div class="row pair">
            <div class="name">Position</div>
            <Segmented label="Position" stretch value={cfg.fixed ? 'fixed' : 'current'} onchange={(v) => (cfg.fixed = v === 'fixed')}
              options={[{ value: 'current', label: 'Sous le curseur' }, { value: 'fixed', label: 'Position fixe' }]} />
            {#if cfg.fixed}
              <div class="more fields" transition:slide={{ duration: 200 }}>
                <FormInput type="number" label="X" bind:value={cfg.x} disabled={running} />
                <FormInput type="number" label="Y" bind:value={cfg.y} disabled={running} />
                <Button variant="secondary" onclick={pick} disabled={running}>Capturer</Button>
              </div>
            {/if}
          </div>
        </SectionCard>
      </section>
    {:else if tab === 'macro'}
      <section class="col">
        <SectionCard flush class="rows card d0" title="Enchaînement de clics">
          {#each steps as s, i (s)}
            <div class="row step" transition:slide={{ duration: 200 }}>
              <b class="tnum">{i + 1}</b>
              <input type="number" aria-label="X" bind:value={s.x} disabled={running} />
              <input type="number" aria-label="Y" bind:value={s.y} disabled={running} />
              <select aria-label="Bouton" bind:value={s.button} disabled={running}>
                <option value="left">Gauche</option><option value="middle">Milieu</option><option value="right">Droit</option>
              </select>
              <input type="number" min="1" aria-label="Attente après le clic (ms)" title="Attente après le clic (ms)" bind:value={s.delay} disabled={running} />
              <button class="ghost" aria-label="Supprimer l'étape" onclick={() => steps.splice(i, 1)} disabled={running}>✕</button>
            </div>
          {:else}
            <div class="row hint">Aucune étape. Ajoutez un point : le curseur est lu après 3 secondes.</div>
          {/each}
          <div class="row">
            <Button variant="secondary" onclick={addStep} disabled={running || arming > 0}>
              {arming > 0 ? `Placez le curseur… ${arming}` : 'Ajouter un point (curseur)'}
            </Button>
          </div>
        </SectionCard>
      </section>
      <section class="col">
        <SectionCard flush class="rows card d1">
          <div class="row pair">
            <div class="name">Répétition</div>
            <Segmented label="Répétition" stretch value={cfg.repeat === null ? 'inf' : 'n'}
              onchange={(v) => (cfg.repeat = v === 'inf' ? null : 1)}
              options={[{ value: 'inf', label: "Jusqu'à l'arrêt" }, { value: 'n', label: 'Nombre de tours' }]} />
            {#if cfg.repeat !== null}
              <div class="more" transition:slide={{ duration: 200 }}>
                <FormInput type="number" ariaLabel="Nombre de tours" bind:value={cfg.repeat} disabled={running} />
              </div>
            {/if}
          </div>
        </SectionCard>
      </section>
    {:else}
      <section class="col">
        <div class="pad card d0" role="button" tabindex="-1" aria-label="Zone de test des clics"
          onpointerdown={hit} oncontextmenu={(e) => e.preventDefault()} class:live={running}>
          {#each ripples as r (r.id)}
            <i class="ripple" style="left:{r.x}px;top:{r.y}px" onanimationend={() => (ripples = ripples.filter((x) => x.id !== r.id))}></i>
          {/each}
          <div class="padtxt">
            <strong class="tnum">{clicks}</strong>
            <span>{clicks === 1 ? 'clic' : 'clics'}</span>
          </div>
          <p>Cliquez ici, ou placez le curseur sur la zone puis appuyez sur <kbd>{keyName(hk.clic)}</kbd>.</p>
        </div>
      </section>

      <section class="col">
        <SectionCard class="card chart d1">
          <div class="chead"><span class="name">Intervalle entre les clics</span>
            <button class="ghost" onclick={reset} disabled={!clicks}>Réinitialiser</button></div>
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
              <span class="ymean tnum" style="top:{(curve.mean / H) * 100}%">moy. {Math.round(st?.mean ?? 0)} ms</span>
            {:else}
              <div class="empty">Cliquez au moins deux fois pour voir la courbe.</div>
            {/if}
          </div>
        </SectionCard>

        <div class="stats card d2">
          <div><b class="tnum">{st ? st.cps.toFixed(1) : '–'}</b><span>clics / s</span></div>
          <div><b class="tnum">{st ? Math.round(st.mean) : '–'}</b><span>ms en moyenne</span></div>
          <div><b class="tnum">{st ? '± ' + Math.round(st.sd) : '–'}</b><span>ms de variation</span></div>
          <div><b class="tnum">{st ? `${Math.round(st.min)}–${Math.round(st.max)}` : '–'}</b><span>ms min–max</span></div>
        </div>
      </section>
    {/if}
  </main>
  {/key}

  <footer class="dock">
    <span class="sum tnum">{rateLabel}</span>
    <div class="hkwrap">
      <button class="go" class:stop={running} onclick={() => toggle(tab === 'macro' ? 'macro' : 'clic')}>
        <span class="halo"></span>
        {running ? 'Arrêter' : 'Démarrer'} <kbd>{keyName(hk[tab === 'macro' ? 'macro' : 'clic'])}</kbd>
        <span class="chev" role="button" tabindex="0" aria-label="Touches déclencheurs" aria-expanded={menu}
          onclick={(e) => { e.stopPropagation(); menu = !menu; }} onkeydown={(e) => e.key === 'Enter' && (e.stopPropagation(), (menu = !menu))}>
          <svg viewBox="0 0 12 12"><path d="M2.5 7.5L6 4l3.5 3.5" /></svg>
        </span>
      </button>
      {#if menu}
        <div class="hkmenu" transition:fly={{ y: 6, duration: 150, easing: cubicOut }}>
          <div class="hint">{hkErr || 'Touches pour démarrer et arrêter, même en arrière-plan'}</div>
          {@render keyRow('clic', 'Clic')}
          {@render keyRow('macro', 'Macro')}
        </div>
      {/if}
    </div>
  </footer>
</div>
{/if}
