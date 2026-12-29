<!-- Bandeaux passagers au-dessus de la barre d'action : enregistrement, départ différé, raison d'un arrêt. -->
<script lang="ts">
  import Icon from './Icon.svelte';
  import { ui, stopRecording } from './state.svelte';
  import { tr } from './i18n.svelte';
</script>

<div class="bars">
  {#if ui.recording}
    <div class="strip rec" role="status">
      <i class="recdot"></i>
      <span class="grow"><b>{tr('Enregistrement en cours')}</b> · {tr('tout ce que vous tapez est enregistré, mots de passe compris')}</span>
      <button class="pillbtn" onclick={stopRecording}>{tr('Arrêter l’enregistrement')}</button>
    </div>
  {/if}
  {#if ui.countdown > 0}
    <div class="strip count" role="status"><span class="grow">{tr('Départ dans')} <b class="tnum">{ui.countdown} s</b></span></div>
  {/if}
  <div aria-live="polite">
    {#if ui.notice}
      <div class="strip">
        <span class="grow">{ui.notice}</span>
        <button class="ibtn" aria-label={tr('Fermer le message')} onclick={() => (ui.notice = '')}><Icon name="cross" size={12} /></button>
      </div>
    {/if}
  </div>
</div>
