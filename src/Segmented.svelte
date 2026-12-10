<!-- Segmented de @kotbo/ui + pastille qui glisse (même courbe que les onglets du haut). Stretch uniquement. -->
<script lang="ts" generics="T extends string">
  const { options, value, onchange, label }: {
    options: ReadonlyArray<{ value: T; label: string }>;
    value: T;
    onchange: (value: T) => void;
    label: string;
    stretch?: boolean;
  } = $props();

  let track = $state<HTMLDivElement>();
  const index = $derived(Math.max(0, options.findIndex((o) => o.value === value)));

  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const next = (index + step + options.length) % options.length;
    onchange(options[next].value);
    track?.querySelectorAll('button')[next]?.focus();
  }
</script>

<div bind:this={track} class="segmented segmented--stretch seg" role="radiogroup" aria-label={label} tabindex="-1"
  style="--i:{index};--n:{options.length}" {onkeydown}>
  <i class="seg-thumb"></i>
  {#each options as option (option.value)}
    <button type="button" role="radio" aria-checked={option.value === value} tabindex={option.value === value ? 0 : -1}
      class="segmented__option" onclick={() => onchange(option.value)}><span>{option.label}</span></button>
  {/each}
</div>
