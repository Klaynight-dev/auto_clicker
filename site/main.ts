import '@kotbo/ui/styles';
import './site.css';
import { mount } from 'svelte';
import Site from './Site.svelte';
import { lang, tr } from './i18n';

document.documentElement.lang = lang;
document.title = tr('Auto Clicker — clics réguliers, rendus naturels');
document.querySelector('meta[name=description]')!.setAttribute('content', tr('Auto Clicker : application de bureau légère (Tauri + Svelte) avec intervalle précis, position fixe et humanisation des clics.'));

// Le contenu reste visible sans JS : les apparitions ne se masquent que si cette classe est posée.
document.documentElement.classList.add('js');
const dark = matchMedia('(prefers-color-scheme: dark)').matches;
document.documentElement.dataset.theme = localStorage.getItem('theme') ?? (dark ? 'dark' : 'light');
mount(Site, { target: document.getElementById('app')! });
