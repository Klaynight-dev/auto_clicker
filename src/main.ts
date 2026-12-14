import '@kotbo/ui/styles';
import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import Tray from './Tray.svelte';
import Picker from './Picker.svelte';
import { invoke } from '@tauri-apps/api/core';

// La même page sert la fenêtre principale et le menu de l'icône de notification (#tray).
const target = document.getElementById('app')!;
if (location.hash === '#tray') { document.documentElement.classList.add('tray'); mount(Tray, { target }); }
else if (location.hash === '#picker') { document.documentElement.classList.add('picker'); mount(Picker, { target }); }
else {
  // Le fichier de données fait foi ; sans fichier (première fois), on garde le localStorage actuel, qui sera copié dedans.
  const [data] = await invoke<[string | null]>('load_store').catch(() => [null] as [null]);
  if (data) localStorage.setItem('ac', data);
  mount(App, { target });
}
