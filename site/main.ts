import '@kotbo/ui/styles';
import './site.css';
import { mount } from 'svelte';
import Site from './Site.svelte';

// Le contenu reste visible sans JS : les apparitions ne se masquent que si cette classe est posée.
document.documentElement.classList.add('js');
const dark = matchMedia('(prefers-color-scheme: dark)').matches;
document.documentElement.dataset.theme = localStorage.getItem('theme') ?? (dark ? 'dark' : 'light');
mount(Site, { target: document.getElementById('app')! });
