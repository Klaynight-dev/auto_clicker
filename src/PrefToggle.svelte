<!-- Ligne de préférence : titre, explication, et un interrupteur à droite. -->
<script lang="ts">
  import { ToggleSwitch } from '@kotbo/ui';
  import Icon from './Icon.svelte';
  const { name, hint, checked, onToggle, label, icon }: { icon?: string; name: string; hint: string; checked: boolean; onToggle: (v: boolean) => void; label: string } = $props();
</script>

<div class="inline prow">
  <div><div class="name ic">{#if icon}<Icon name={icon as any} size={16} />{/if}{name}</div><div class="hint">{hint}</div></div>
  <ToggleSwitch {checked} {onToggle} ariaLabel={label} />
</div>
