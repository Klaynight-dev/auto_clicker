import '@kotbo/ui/styles';
import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import Tray from './Tray.svelte';

// La même page sert la fenêtre principale et le menu de l'icône de notification (#tray).
mount(location.hash === '#tray' ? Tray : App, { target: document.getElementById('app')! });
