<!-- Menu de l'icône de notification : une petite fenêtre sans cadre (label « tray »), ouverte par le clic droit sur l'icône. -->
<script lang="ts">
  import Icon from './Icon.svelte';
  import { tr } from './i18n.svelte';
  import { invoke } from '@tauri-apps/api/core';
</script>

<svelte:window oncontextmenu={(e) => e.preventDefault()} onkeydown={(e) => e.key === 'Escape' && invoke('tray_action', { action: 'close' })} />

<div class="tmenu" role="menu">
  <button role="menuitem" onclick={() => invoke('tray_action', { action: 'open' })}><Icon name="ext" size={16} />{tr('Ouvrir')}</button>
  <button role="menuitem" class="danger" onclick={() => invoke('tray_action', { action: 'quit' })}><Icon name="cross" size={14} />{tr('Quitter')}</button>
</div>

<style>
  :global(html.tray), :global(html.tray body) { background: transparent !important; } /* limité au menu : ce CSS est partagé avec la fenêtre principale */
  .tmenu { box-sizing: border-box; margin: 8px; display: grid; gap: 2px; padding: 0.4rem; border-radius: 16px; background: var(--surface-container-lowest); border: 1px solid var(--outline-variant); box-shadow: 0 6px 20px rgba(0, 0, 0, 0.28); }
  button { display: flex; align-items: center; gap: 0.6rem; text-align: left; border: 0; background: none; font: inherit; font-size: 0.85rem; color: var(--on-surface); padding: 0.55rem 0.7rem; border-radius: 10px; cursor: pointer; }
  button:hover { background: var(--surface-container); }
  .danger:hover { background: color-mix(in srgb, var(--error-color) 14%, transparent); color: var(--error-color); }
</style>
