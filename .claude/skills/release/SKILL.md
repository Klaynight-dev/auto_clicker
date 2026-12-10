---
name: release
description: Publier une version d'Auto Clicker (tag vX.Y.Z). À utiliser pour toute demande de release, de tag, de « sors la 0.x.y » ou de push d'une nouvelle version. À chaque tag, les nouveautés doivent être écrites dans CHANGELOG.md, qui alimente la fenêtre « Nouveautés » de l'appli et le corps de la release GitHub.
---

# Publier une version d'Auto Clicker

**Règle : chaque tag a ses notes de version.** Aucun tag `vX.Y.Z` n'est poussé tant que `CHANGELOG.md` n'a pas une section pour cette version. `CHANGELOG.md` est la source unique :

- l'appli l'embarque (`src/changelog.ts`) et affiche une fenêtre « Nouveautés » à la première ouverture après une mise à jour ;
- le workflow `.github/workflows/release.yml` en extrait la section du tag pour le corps de la release GitHub, et **échoue** s'il n'y en a pas.

## Étapes

1. **Lister ce qui a changé** depuis le dernier tag : `git log $(git describe --tags --abbrev=0)..HEAD --oneline`. Regrouper par ce que l'utilisateur voit (pas par commit), en français, ton simple, sans jargon de code.
2. **Écrire la section** tout en haut de `CHANGELOG.md`, juste sous l'introduction :
   ```
   ## X.Y.Z · AAAA-MM-JJ
   - Une puce par nouveauté ou correction visible par l'utilisateur.
   ```
   Seules les lignes commençant par `- ` sont reprises. Une phrase par puce, sur une seule ligne. Préfixer par « Site : » ce qui ne concerne que le site web.
3. **Monter la version** aux quatre endroits : `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` et l'entrée `auto_clicker` de `src-tauri/Cargo.lock`. Vérifier avec `cargo +stable-x86_64-pc-windows-msvc check` (la toolchain gnu par défaut échoue sur `dlltool`) et `bun run build`.
4. **Commiter** : les changements d'abord, puis `build: version X.Y.Z` (messages en français, `type(portée)`, sans trailer `Co-Authored-By`).
5. **Pousser `main`, puis le tag** : `git push origin main`, `git tag vX.Y.Z`, `git push origin vX.Y.Z`. Le tag déclenche la release (~7 min).
6. **Vérifier** : `gh run list --workflow release.yml`, puis `gh release view vX.Y.Z` : le corps doit contenir les nouveautés et les assets (installeur NSIS, `latest.json`) être présents.

## À savoir

- Le tag fait foi pour la version de l'updater ; les fichiers du dépôt doivent quand même être alignés.
- Windows Defender peut mettre l'exécutable en quarantaine (faux positif, binaire non signé). Le signaler si l'utilisateur teste une version fraîchement compilée.
- Corriger les notes d'une release déjà publiée : modifier `CHANGELOG.md`, puis `gh release edit vX.Y.Z --notes-file <fichier>`.
