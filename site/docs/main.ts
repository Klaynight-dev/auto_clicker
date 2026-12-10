import '@kotbo/ui/styles';
import '../site.css';
import './docs.css';
import { mount } from 'svelte';
import Docs from './Docs.svelte';

const dark = matchMedia('(prefers-color-scheme: dark)').matches;
document.documentElement.dataset.theme = localStorage.getItem('theme') ?? (dark ? 'dark' : 'light');
mount(Docs, { target: document.getElementById('app')! });
