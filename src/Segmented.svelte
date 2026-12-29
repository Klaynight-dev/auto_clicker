<!-- Segmented de @kotbo/ui + pastille qui glisse (même courbe que les onglets du haut). Colonnes toujours égales (app.css). -->
<script lang="ts" generics="T extends string">
  const { options, value, onchange, label }: {
    options: ReadonlyArray<{ value: T; label: string; hint?: string }>; // hint : infobulle au survol
    value: T;
    onchange: (value: T) => void;
    label: string;
    stretch?: boolean;
  } = $props();

  let track = $state<HTMLDivElement>();
  const index = $derived(options.findIndex((o) => o.value === value)); // -1 = aucune option (valeur personnalisée)

  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const next = (Math.max(0, index) + step + options.length) % options.length;
    onchange(options[next].value);
    track?.querySelectorAll('button')[next]?.focus();
  }
</script>

<div bind:this={track} class="segmented segmented--stretch seg" role="radiogroup" aria-label={label} tabindex="-1"
  style="--i:{Math.max(0, index)};--n:{options.length}" {onkeydown}>
  <i class="seg-thumb" hidden={index < 0}></i>
  {#each options as option (option.value)}
    <button type="button" role="radio" aria-checked={option.value === value} tabindex={option.value === value || (index < 0 && option === options[0]) ? 0 : -1}
      class="segmented__option" title={option.hint} onclick={() => onchange(option.value)}><span>{option.label}</span></button>
  {/each}
</div>
