<script lang="ts">
  import { onMount } from 'svelte';
  import { tr } from './i18n';
  // Vidéo de la vraie application (enregistrée en clair et en sombre), purement démonstrative : aucune interaction.
  let box: HTMLDivElement;
  onMount(() => {
    const vids = box.querySelectorAll('video');
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    // Ne tourne que visible, et pas du tout si l'utilisateur préfère moins d'animation (l'affiche reste).
    const io = new IntersectionObserver(([e]) => vids.forEach((v) => (e.isIntersecting && !still ? v.play().catch(() => {}) : v.pause())), { threshold: .25 });
    io.observe(box);
    return () => io.disconnect();
  });
</script>

<div class="demo" bind:this={box} role="img" aria-label={tr("Démonstration de l'application : choix d'une vitesse, du rendu humain, puis démarrage avec F1 et mesure des clics reçus dans le testeur.")}>
  {#each ['light', 'dark'] as t}
    <video class={t} muted loop playsinline preload="auto" poster="./demo-{t}.jpg" disablepictureinpicture tabindex="-1" aria-hidden="true">
      <source src="./demo-{t}.webm" type="video/webm" /><source src="./demo-{t}.mp4" type="video/mp4" />
    </video>
  {/each}
</div>

<style>
  .demo { position: relative; border-radius: 28px; overflow: hidden; aspect-ratio: 3 / 2; background: var(--color-surface-container-low); pointer-events: none; user-select: none;
    box-shadow: 0 1px 2px rgb(0 0 0 / .1), 0 40px 80px -30px rgb(0 0 0 / .55); animation: word 1s .3s both; }
  video { position: absolute; inset: 0; width: 100%; height: 100%; display: block; object-fit: cover; }
  :global(:root[data-theme='dark']) .light, :global(:root:not([data-theme='dark'])) .dark { display: none; }
</style>
