import { invoke } from '@tauri-apps/api/core';

/** Programmes du menu Démarrer [(nom, chemin du raccourci)] : lus une seule fois, partagés par tous les sélecteurs. */
let cached: Promise<[string, string][]> | null = null;
export const installedApps = () => (cached ??= invoke<[string, string][]>('list_apps'));

/** Nom du fichier d'un chemin, en minuscules : c'est ce que le filtre d'applications compare. */
export const exeOf = (p: string) => (p.split(/[\\/]/).pop() ?? '').toLowerCase();

export type AppRow = { name: string; path: string; group?: string };

/**
 * Ce que le filtre propose : programmes ouverts puis installés, sans ceux déjà choisis, filtrés par `query`.
 * `targets` : raccourci → exe visé, connu seulement pour les raccourcis déjà résolus.
 * shortcut: ouvert et installé sont rapprochés par le nom (« discord.exe » = « Discord ») ; résoudre tous les raccourcis si les doublons gênent.
 */
export function pickRows(open: [string, string][], installed: [string, string][], apps: string[], targets: Record<string, string>, query: string) {
  const stem = (n: string) => n.toLowerCase().replace(/\.exe$/, '');
  const chosen = new Set(apps.map((a) => stem(exeOf(a))));
  const running = new Set(open.map(([n]) => stem(n)));
  const q = query.trim().toLowerCase();
  const rows = (list: [string, string][], group: string, hidden: (name: string, path: string) => boolean): AppRow[] =>
    list.filter(([n, p]) => n.toLowerCase().includes(q) && !hidden(n, p)).map(([name, path]) => ({ name, path, group }));
  return [
    ...rows(open, 'Ouvertes', (n) => chosen.has(stem(n))),
    ...rows(installed, 'Installées', (n, p) => running.has(stem(n)) || chosen.has(stem(n)) || chosen.has(stem(targets[p] ?? ''))),
  ];
}
