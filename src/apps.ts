import { invoke } from '@tauri-apps/api/core';

/** Programmes du menu Démarrer [(nom, chemin du raccourci)] : lus une seule fois, partagés par tous les sélecteurs. */
let cached: Promise<[string, string][]> | null = null;
export const installedApps = () => (cached ??= invoke<[string, string][]>('list_apps'));

/** Nom du fichier d'un chemin, en minuscules : c'est ce que le filtre d'applications compare. */
export const exeOf = (p: string) => (p.split(/[\\/]/).pop() ?? '').toLowerCase();
