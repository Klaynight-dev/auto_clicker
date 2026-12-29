<!-- Fenêtre réduite : épinglée, ou le temps de capturer un point. -->
<script lang="ts">
  import { FormInput, Button } from '@kotbo/ui';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import Icon from './Icon.svelte';
  import { ACTS } from './macros';
  import { S, ui, cur as current, keyName, toggle, stopRecording } from './state.svelte';
  import { pin, setPin, endPick } from './pin.svelte';
  import { tr, many } from './i18n.svelte';

  const win = getCurrentWindow();
  const cur = $derived(current());
  const target = $derived(ui.tab === 'macro' ? cur?.id : 'clic'); // ce que démarre le gros bouton
  const runName = $derived(S.macros.find((m) => m.id === ui.runningMacro)?.name);
  const ORDER = ['tr', 'br', 'bl', 'tl'];
  const nextCorner = $derived(ORDER[(ORDER.indexOf(S.corner) + 1) % 4] as 'tr' | 'br' | 'bl' | 'tl');
  // Fenêtre réduite : un appui prolongé avec un léger mouvement la déplace, même depuis un bouton.
  let grab: [number, number] | null = null;
  const dragMove = (e: PointerEvent) => {
    if (grab && e.buttons && Math.hypot(e.clientX - grab[0], e.clientY - grab[1]) > 4) { grab = null; win.startDragging(); }
  };
</script>

<div class="mini">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <header data-tauri-drag-region onpointerdown={(e) => (grab = [e.clientX, e.clientY])} onpointermove={dragMove} onpointerup={() => (grab = null)}>
    <span class="tack" aria-hidden="true"><Icon name="tack" size={14} /></span>
    <b>{pin.picking ? tr('Ajouter un point') : ui.tab === 'macro' ? (runName ?? cur?.name) : 'Auto Clicker'}</b>
    {#if !pin.picking}
      <button class="ibtn" aria-label={tr('Déplacer dans le coin suivant')} title={tr('Déplacer dans le coin suivant')} onclick={() => setPin(true, nextCorner)}><Icon name={nextCorner} size={15} /></button>
      <button class="ibtn" aria-label={tr('Agrandir la fenêtre')} title={tr('Agrandir la fenêtre')} onclick={() => setPin(false)}><Icon name="ext" size={15} /></button>
    {/if}
  </header>
  {#if pin.picking}
    <p class="pickmsg">
      {pin.picking === 'screen' ? tr("Cliquez à l'endroit voulu · Échap pour annuler") : pin.picking === 'click' ? tr("Cliquez à l'endroit voulu. Ce clic est bloqué : la fenêtre visée ne le reçoit pas.") : tr('Placez le curseur sur le point… {0}', pin.arming)}
    </p>
    <Button variant="secondary" onclick={() => endPick()}>{tr('Annuler')}</Button>
  {:else if ui.recording}
    <p class="pickmsg" role="status"><i class="recdot"></i> {tr('Enregistrement en cours')} · {tr('tout ce que vous tapez est enregistré, mots de passe compris')}</p>
    <Button variant="secondary" onclick={stopRecording}>{tr('Arrêter l’enregistrement')}</Button>
  {:else}
    {#if ui.notice}
      <button class="ghost pickmsg" title={tr('Fermer le message')} onclick={() => (ui.notice = '')}>{ui.notice}</button>
    {:else if ui.tab === 'macro' && cur}
      <div class="mprog">
        {#if ui.running && ui.runningMacro && ui.prog}
          <div><span>{tr('Action {0} sur {1} · {2}', ui.prog[0] + 1, cur.steps.length, tr(ACTS[cur.steps[ui.prog[0]]?.type ?? 'wait'].label))}</span>{#if cur.mode !== 'once'}<span class="tnum">{tr('tour {0}', ui.prog[1])}{cur.mode === 'n' ? '/' + cur.n : ''}</span>{/if}</div>
          <i class="bar"><b style="width:{((ui.prog[0] + 1) / cur.steps.length) * 100}%"></b></i>
        {:else}
          <div><span>{tr(many(cur.steps.length) ? '{0} actions' : '{0} action', cur.steps.length)}</span><span>{tr('Touche {0}', keyName(cur.key))}</span></div>
        {/if}
      </div>
    {:else}
      <div class="units">
        <FormInput type="number" label={tr('Secondes')} bind:value={S.cfg.secs} disabled={ui.running} />
        <FormInput type="number" label={tr('Millisecondes')} bind:value={S.cfg.millis} disabled={ui.running} />
      </div>
    {/if}
    <button class="go" class:stop={ui.running} onclick={() => toggle(target)}>
      {tr(ui.running ? 'Arrêter' : 'Démarrer')}
      {#if ui.countdown > 0}<span class="tnum" role="status">· {tr('Départ dans')} {ui.countdown} s</span>{:else}<kbd>{keyName(ui.tab === 'macro' && cur ? cur.key : S.hk.clic)}</kbd>{/if}
    </button>
  {/if}
</div>
