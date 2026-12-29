import '@kotbo/ui/styles';
import { tooltips } from '@kotbo/ui';
import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import Tray from './Tray.svelte';
import Picker from './Picker.svelte';
import { invoke } from '@tauri-apps/api/core';

// La même page sert la fenêtre principale et le menu de l'icône de notification (#tray).
const target = document.getElementById('app')!;
// Bulles d'aide de Kotbo UI à la place des `title` natifs, sur tout le document (fenêtres modales comprises).
tooltips(document.body, { delay: 150 });
// L'action rend le title au clic : au mouvement suivant on le reprend, sinon la bulle native réapparaît.
document.body.addEventListener('pointermove', (e) => {
  const el = (e.target as Element).closest('[title]');
  if (el) el.dispatchEvent(new PointerEvent('pointerover', { bubbles: true, pointerType: e.pointerType }));
});
if (location.hash === '#tray') { document.documentElement.classList.add('tray'); mount(Tray, { target }); }
else if (location.hash === '#picker') { document.documentElement.classList.add('picker'); mount(Picker, { target }); }
else {
  // Le fichier de données fait foi ; sans fichier (première fois), on garde le localStorage actuel, qui sera copié dedans.
  // Passé tel quel à l'appli : un gros fichier (ancienne image en data URL) dépasserait le quota du localStorage.
  const [data] = await invoke<[string | null]>('load_store').catch(() => [null] as [null]);
  mount(App, { target, props: { file: data } });
}
