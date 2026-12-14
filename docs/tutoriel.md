# Tutoriel : premier clic en 2 minutes

<div class="duo"><img src="img/clic-dark.jpg" alt="Écran Clic, thème sombre"><img src="img/clic-light.jpg" alt="Écran Clic, thème clair"></div>

> L'écran « Clic » dans les deux thèmes. Le thème suit celui de Windows (réglable dans les préférences).

## 1. Régler la cadence

Dans la carte **Cadence**, en haut à gauche, tirez la règle de 1 à 100 clics par seconde, ou choisissez un préréglage : **Lent** (2,5/s), **Normal** (7,5/s), **Rapide** (13,5/s) ou **Turbo** (25/s). Le grand chiffre indique le nombre de clics par seconde, et l'aperçu en dessous montre les clics des 2 dernières secondes, rendu humain compris. Pour une valeur exacte, cliquez sur **Régler l'intervalle précisément** (heures, minutes, secondes, millisecondes).

## 2. Choisir le comportement (colonne de droite)

1. **Bouton** : gauche, milieu ou droit.
2. **Double clic** : deux clics à chaque cycle.
3. **Maintenir pour cliquer** : le clic tourne tant que vous maintenez la touche (ou le bouton de la souris).
4. **Applications** : « Toutes », ou une liste blanche / noire de programmes.
5. **Répétition** : « Jusqu'à l'arrêt » ou « Nombre de fois ».
6. **Où cliquer** : « Sous le curseur », ou « Position fixe » puis **Capturer** : l'écran se voile, cliquez à l'endroit voulu.

## 3. Humaniser (optionnel)

Carte « Rendu humain » : choisissez **Aucun**, **Léger**, **Naturel** ou **Lourd**. **Modifier** ouvre le détail : variation d'intervalle, variation de position (position fixe seulement) et pauses aléatoires. Détails : [Humanisation](humanisation.md).

## 4. Vérifier avec le Testeur

L'onglet **Testeur** est une zone de test : lancez le clic au-dessus et lisez le débit réel, la régularité et la courbe des intervalles. Voir [Testeur](testeur.md).

<video src="video/demo-light.mp4" controls muted loop playsinline preload="metadata"></video>

## 5. Démarrer

Cliquez sur **Démarrer**, ou appuyez sur **F1** depuis n'importe quelle fenêtre. F1 arrête aussi. Pour changer la touche, cliquez sur le badge `F1` puis appuyez sur la nouvelle combinaison (Échap annule).

## 6. Créer une macro

1. Passez à l'onglet des macros et créez-en une.
2. **Ajouter une action** : Clic (cliquez à l'écran pour prendre la position), Attente, Texte, Touche ou Application.
3. Donnez-lui une touche de lancement et un mode (une fois / boucle / N fois).
4. Lancez-la avec sa touche ; la progression s'affiche pendant l'exécution.

Exemple : ouvrir le Bloc-notes, taper un texte, l'enregistrer.

| # | Action | Valeur |
|---|---|---|
| 1 | Application | `notepad` |
| 2 | Attente | 800 ms |
| 3 | Texte | `Bonjour` + Entrée |
| 4 | Touche | `ctrl+KeyS` |

Référence complète : [Macros](macros.md).

## 7. Garder l'appli discrète

- **Épingler** : petite fenêtre toujours visible dans un coin.
- **×** : masque la fenêtre, les raccourcis restent actifs ; **Alt+F4** quitte.

Détails : [Utilisation](utilisation.md).
