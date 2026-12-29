<!-- Emoji d'une macro : un bouton qui ouvre une liste. L'API popover ferme au clic dehors et à Échap. -->
<script lang="ts">
  import { tr } from './i18n.svelte';

  let { value = $bindable(''), disabled = false }: { value?: string; disabled?: boolean } = $props();

  const LIST = ('😀 😎 🤖 👻 🔥 ⚡ ✨ 💥 ⭐ 🌟 ❤️ 💜 💙 💚 💛 🖤 ' +
    '🎮 🕹️ 🎯 🎲 🏆 ⚔️ 🛡️ 🏹 ⛏️ 🪓 🎣 🌾 💎 💰 🪙 📦 ' +
    '🖱️ ⌨️ 💻 📁 📝 ✉️ 🔒 🔑 ⚙️ 🔧 🧪 🔁 ▶️ ⏱️ ⏰ 🚀 ' +
    '🐱 🐶 🦊 🐸 🍀 🌙 ☀️ 🍕 ☕ 🎵 📷 🎨 💬 ✅ ❌ ⚠️').split(' ');

  let pop = $state<HTMLDivElement>();
  function place(e: MouseEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    pop!.style.left = `${r.left}px`;
    pop!.style.top = `${r.bottom + 6}px`;
  }
  function choose(v: string) {
    value = v;
    pop?.hidePopover();
  }
</script>

<button type="button" class="memoin" class:empty={!value} popovertarget="emojis" aria-label={tr('Emoji de la macro')} title={tr('Emoji de la macro')} onclick={place} {disabled}>{value || '🙂'}</button>
<div bind:this={pop} id="emojis" class="emojis" popover>
  <div class="egrid">
    {#each LIST as e (e)}<button type="button" aria-pressed={value === e} onclick={() => choose(e)}>{e}</button>{/each}
  </div>
  <button type="button" class="pillbtn" onclick={() => choose('')} disabled={!value}>{tr('Retirer')}</button>
</div>
