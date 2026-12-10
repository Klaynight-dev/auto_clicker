# Architecture

```
src/                  interface Svelte 5
  App.svelte          écran principal : état, macros, profils, raccourcis
  Tray.svelte         menu de la zone de notification (fenêtre « tray »)
  Segmented.svelte    sélecteur segmenté ; Icon.svelte / NoIcon.svelte : icônes
src-tauri/src/
  main.rs             commandes Tauri, raccourcis globaux, icône de notification, fenêtres
  clicker.rs          boucle de clic, macros, scancodes, humanisation
  picker.rs           capture d'un point à l'écran (hook souris)
  apps.rs             programmes installés, lus depuis les raccourcis du menu Démarrer
site/                 site vitrine (Svelte), déployé sur GitHub Pages
```

## Principe

L'**interface possède l'état** (réglages, macros, touches). Le Rust ne garde rien : il reçoit une `Config` complète à chaque `start`, et un raccourci pressé se limite à dire à l'interface *lequel* a été déclenché (événement `hotkey`).

Deux fenêtres : `main` (900×600, sans décorations, masquée jusqu'à `ready` pour éviter un flash blanc) et `tray` (menu clic droit, transparente, se masque en perdant le focus).

## Commandes Tauri

| Commande | Rôle |
|---|---|
| `start(cfg)` | lance le thread de clic ; ignoré si déjà en cours |
| `stop` | baisse le drapeau d'exécution ; le thread émet `running: false` |
| `set_hotkeys(keys)` | remplace **tous** les raccourcis globaux (`[(nom, "ctrl+KeyA")]`) ; renvoie la première erreur |
| `cursor` | position du curseur |
| `pick_click` / `cancel_pick` | capture d'un clic (avalé) ; renvoie `picked [x, y]` |
| `pick_app` / `list_apps` | sélecteur de fichier natif / programmes du menu Démarrer |
| `pin(on, corner)` | fenêtre épinglée dans un coin, ou restaurée |
| `set_tray(on)` / `tray_action(action)` | préférence d'arrière-plan / actions du menu (afficher, quitter) |
| `ready` | affiche la fenêtre principale |

## Événements (Rust → interface)

| Événement | Charge | Quand |
|---|---|---|
| `running` | `bool` | début et fin d'exécution |
| `step` | `(index, tour)` | avant chaque action de macro |
| `hotkey` | nom du raccourci (`clic` ou `m:<id>`) | touche globale pressée |
| `picked` | `[x, y]` | point capturé |

## `Config` (interface → Rust)

Champs en camelCase : `hours, mins, secs, millis, button, double, repeat (null = infini), fixed, x, y, intervalJitter, posJitter, pauses, steps`. Si `steps` n'est pas vide, on est en **mode macro** : seuls `repeat`, `intervalJitter` et `posJitter` sont lus. Les actions sont un tableau d'objets `{ "type": "click" | "wait" | "text" | "key" | "launch", ... }` (voir [Macros](macros.md)).

## Entrées simulées

Crate `enigo`. Les touches passent par `enigo.raw` en scancodes (extension `EXT` pour flèches, Suppr, Début/Fin…) ; la souris par `button` / `move_mouse` en coordonnées absolues. L'arrêt est coopératif : chaque attente surveille un `AtomicBool`.
