<!-- Fond d'écran de Windows derrière l'interface : on redemande l'image tant que l'option est active et la page visible. -->
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  type Frame = { key: string; data: string | null; live: boolean; x: number; y: number; width: number; height: number };
  let box = $state<Frame | null>(null);
  let data = $state.raw(''); // jamais enregistrée : elle reste en mémoire

  onMount(() => {
    let key: string | null = null, live = false, busy = false, alive = true, timer: ReturnType<typeof setTimeout>;
    async function tick() {
      clearTimeout(timer);
      if (busy || !alive || document.hidden) return;
      busy = true;
      try {
        const f: Frame | null = await invoke<Frame | null>('wallpaper_frame', { key });
        if (f && alive) { [key, live, box] = [f.key, f.live, f]; if (f.data) data = f.data; } // null : on garde ce qui est dessiné
      } catch { /* au prochain tour */ }
      busy = false;
      if (alive && !document.hidden) timer = setTimeout(tick, live ? 300 : 1500);
    }
    document.addEventListener('visibilitychange', tick);
    tick();
    return () => { alive = false; clearTimeout(timer); document.removeEventListener('visibilitychange', tick); };
  });
</script>

<div class="wall" aria-hidden="true">
  {#if box && data}<img src={data} alt="" style="left:{box.x}px;top:{box.y}px;width:{box.width}px;height:{box.height}px" />{/if}
</div>
