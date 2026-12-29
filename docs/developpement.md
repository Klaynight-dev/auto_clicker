# Développement

## Prérequis

[Bun](https://bun.sh), [Rust](https://rustup.rs), et les [prérequis Tauri](https://tauri.app/start/prerequisites/) pour Windows.

## Commandes

```bash
bun install
bun run tauri dev      # lance l'application avec rechargement
bun run tauri build    # installeur NSIS (installation par utilisateur, FR/EN)
bun run build:site     # site vitrine → dist-site/
cargo test --manifest-path src-tauri/Cargo.toml
```

Les tests couvrent la cadence (≈1000 cycles/s à 1 ms), la table des scancodes, les boutons de souris, le JSON des actions et les bornes de la loi en cloche. Le test de cadence dépend de la machine.

## Interface

L'UI utilise [`@kotbo/ui`](https://github.com/Kotbo-Bot/kotbo-ui). Les textes sont en français, directement dans les composants.

Ajouter un type d'action de macro touche trois endroits :
1. `enum Action` dans `clicker.rs` et son traitement dans `run_macro` ;
2. le type `Act`, `ACTS` et la valeur par défaut dans `macros.ts`, l'édition de l'action dans `MacroPanel.svelte` ;
3. le test `actions_parse_from_ui_json`.

## Release

Tout passe par un tag :

```bash
git tag v0.2.2 && git push origin v0.2.2
```

- [`release.yml`](../.github/workflows/release.yml) compile **Windows uniquement**, crée la release GitHub avec l'installeur signé et `latest.json` ;
- [`pages.yml`](../.github/workflows/pages.yml) redéploie le site.

Mettre à jour `version` dans `src-tauri/tauri.conf.json` avant de tagger. Les clients vérifient `…/releases/latest/download/latest.json`.

### Signature des mises à jour

Une fois : `bun run tauri signer generate`, puis ajouter la clé privée comme secret de dépôt `TAURI_SIGNING_PRIVATE_KEY`. La clé publique correspondante est dans `tauri.conf.json` (`plugins.updater.pubkey`). Perdre la clé privée empêche toute mise à jour des installations existantes.

## Site vitrine

Dans `site/` (Svelte, build via `vite.site.config.ts`), publié sur https://klaynight.fr/auto_clicker/.
