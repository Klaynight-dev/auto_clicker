# Auto Clicker

Petit auto-clicker de bureau (Windows) construit avec **Tauri 2**, **Svelte 5** et **Rust**, avec l'interface [`@kotbo/ui`](https://github.com/Kotbo-Bot/kotbo-ui).

🌐 **Site : https://klaynight-dev.github.io/auto_clicker/**

## Fonctionnalités

- Intervalle de clic en heures / minutes / secondes / millisecondes
- Bouton gauche, milieu ou droit, simple ou double clic
- Répétition infinie ou nombre de fois défini
- Position actuelle du curseur ou position fixe (bouton « Capturer »)
- Humanisation : variation d'intervalle, décalage de position, pauses aléatoires
- Raccourcis globaux pour démarrer / arrêter (**F1** clics, **F2** macro par défaut, modifiables)
- Macros : enchaînement de clics à des positions X/Y précises, dans l'ordre

## Jeux (Minecraft…)

Pour les jeux comme Minecraft, préférez [JAAJ Clicker](https://github.com/wheezaa/JAAJ-Clicker/), pensé pour ça. Cet auto-clicker simule la souris au niveau du système et n'est pas adapté aux jeux.

## Développement

Prérequis : [Bun](https://bun.sh), [Rust](https://rustup.rs) et les [prérequis Tauri](https://tauri.app/start/prerequisites/).

```bash
bun install
bun run tauri dev      # lance l'application
bun run tauri build    # génère l'installeur
bun run build:site     # construit le site vitrine dans dist-site/
```

## Site (GitHub Pages)

Le site vitrine vit dans [`site/`](site) (Svelte + `@kotbo/ui`, palette inspirée de [klaynight.fr](https://klaynight.fr)) et est déployé automatiquement à chaque tag `v*` par [`pages.yml`](.github/workflows/pages.yml).

## Release et mises à jour

Tout passe par un tag. `git tag v0.2.0 && git push origin v0.2.0` déclenche :
- [`release.yml`](.github/workflows/release.yml) : compile Windows, macOS (Apple Silicon + Intel) et Linux, crée la release GitHub avec les installeurs signés et `latest.json` ;
- [`pages.yml`](.github/workflows/pages.yml) : redéploie le site.

La version de l'app est celle du tag. Dans l'app, un bouton unique recherche, télécharge, installe et relance.

Configuration unique : ajouter le secret `TAURI_SIGNING_PRIVATE_KEY` (contenu de la clé privée générée avec `bun run tauri signer generate`) dans les secrets du dépôt.

## Licence

Voir [LICENSE](LICENSE).
