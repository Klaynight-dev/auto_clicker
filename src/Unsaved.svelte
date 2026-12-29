<!-- Modifications non enregistrées : dans la barre du bas, entre le résumé et le bouton Démarrer. -->
<script module lang="ts">
  const form = $state({ naming: false, name: '' }); // hors du composant : survit à l'épinglage
</script>

<script lang="ts">
  import Icon from './Icon.svelte';
  import { fly, fade } from 'svelte/transition';
  import { backOut } from 'svelte/easing';
  import { prefersReducedMotion } from 'svelte/motion';
  import { S, ui, activeProfile, dirty, saveProfile, loadProfile } from './state.svelte';
  import { tr } from './i18n.svelte';

  const changed = $derived(dirty());
  const active = $derived(activeProfile());
  const taken = $derived(S.profiles.some((p) => p.name === form.name.trim()));
  $effect(() => { if (!changed) form.naming = false; });
  const ask = () => { form.name = ''; form.naming = true; };
  function create(e: Event) {
    e.preventDefault();
    const name = form.name.trim();
    if (!name || taken) return;
    saveProfile(name);
    form.naming = false;
  }
  const ms = (n: number) => (prefersReducedMotion.current ? 0 : n);
  const focus = (el: HTMLInputElement) => el.focus();
</script>

{#if changed && !ui.recording}
  <div class="unsaved" in:fly={{ y: 14, duration: ms(320), easing: backOut }} out:fade={{ duration: ms(140) }} role="group" aria-label={tr('Modifications non enregistrées')}>
    {#if form.naming}
      <form onsubmit={create}>
        <input class="ainp" class:bad={taken} placeholder={tr('Nom du profil')} aria-label={tr('Nom du profil')} aria-invalid={taken} maxlength="30" bind:value={form.name} use:focus onkeydown={(e) => e.key === 'Escape' && (form.naming = false)} />
        <button class="ibtn" type="submit" aria-label={tr('Enregistrer')} title={tr(taken ? 'Ce nom existe déjà.' : 'Enregistrer')} disabled={!form.name.trim() || taken}><Icon name="check" size={15} /></button>
        <button class="ibtn" type="button" aria-label={tr('Annuler')} title={tr('Annuler')} onclick={() => (form.naming = false)}><Icon name="cross" size={12} /></button>
      </form>
      {#if taken}<span class="bad" role="alert">{tr('Ce nom existe déjà.')}</span>{/if}
    {:else}
      <span role="status">{tr('Non enregistré')}</span>
      {#if active}
        <button class="pillbtn main" title={tr('Enregistrer dans « {0} »', active.name)} aria-label={tr('Enregistrer dans « {0} »', active.name)} onclick={() => saveProfile(active.name)} disabled={ui.running}>{tr('Enregistrer')}</button>
        <button class="ibtn" aria-label={tr('Nouveau profil…')} title={tr('Nouveau profil…')} onclick={ask}><Icon name="plus" size={16} /></button>
        <button class="ibtn" aria-label={tr('Annuler les modifications')} title={tr('Annuler les modifications')} onclick={() => loadProfile(active)} disabled={ui.running}><Icon name="undo" size={15} /></button>
      {:else}
        <button class="pillbtn main" title={tr('Nouveau profil…')} onclick={ask}>{tr('Enregistrer…')}</button>
      {/if}
    {/if}
  </div>
{/if}
