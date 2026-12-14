# Documentation

<div class="duo"><img src="img/clic-dark.jpg" alt="Écran Clic, thème sombre"><img src="img/clic-light.jpg" alt="Écran Clic, thème clair"></div>

## Démonstration

<video src="video/demo-dark.mp4" controls muted loop playsinline preload="metadata"></video>

Choix d'un préréglage, rendu humain, puis le **Testeur** qui mesure le débit réel et la régularité des clics.

Auto Clicker est un auto-clicker de bureau pour **Windows** (Tauri 2 + Svelte 5 + Rust).

| Page | Pour qui | Contenu |
|---|---|---|
| [Tutoriel](tutoriel.md) | débutants | premier clic et première macro, pas à pas |
| [Utilisation](utilisation.md) | utilisateurs | clic simple, raccourcis, position, profils, mode épinglé, zone de notification, mises à jour |
| [Macros](macros.md) | utilisateurs | les 5 types d'action, répétition, noms de touches |
| [Testeur](testeur.md) | utilisateurs | vérifier le débit réel et la régularité, avec courbe et statistiques |
| [Humanisation](humanisation.md) | utilisateurs | ce que font réellement les variations d'intervalle, de position et les pauses |
| [Architecture](architecture.md) | contributeurs | découpage front / Rust, commandes et événements Tauri, données stockées |
| [Développement](developpement.md) | contributeurs | build, tests, release, site vitrine, signature des mises à jour |

## Limites à connaître

- Windows uniquement (le code Win32 ne compile pas ailleurs).
- Les clics sont simulés au niveau du système. Les jeux qui lisent la souris en entrée brute (Minecraft…) les ignorent souvent : préférez [JAAJ Clicker](https://github.com/wheezaa/JAAJ-Clicker/).
- Une seule exécution à la fois : le clic simple **ou** une macro.
