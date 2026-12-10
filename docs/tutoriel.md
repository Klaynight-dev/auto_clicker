# Tutoriel : premier clic en 2 minutes

![Écran principal](img/ecran-clic.jpg)

> Capture de l'écran « Clic ». Le thème suit celui de Windows ([version sombre](img/ecran-clic-sombre.jpg)).

## 1. Régler la cadence

Dans la carte en haut à gauche, saisissez l'intervalle. L'estimation (« ≈ 10 clics / seconde ») se met à jour sous le grand chiffre. Ici : 100 ms.

## 2. Choisir le comportement (colonne de droite)

1. **Bouton** : gauche, milieu ou droit.
2. **Double clic** : deux clics à chaque cycle.
3. **Répétition** : « Jusqu'à l'arrêt » ou « Nombre de fois ».
4. **Position** : « Sous le curseur », ou « Position fixe » puis **Capturer** et cliquez à l'endroit voulu.

## 3. Humaniser (optionnel)

Carte « Humanisation » : variation d'intervalle (± 20 % sur la capture), décalage de position (actif seulement en position fixe) et pauses aléatoires. Détails : [Humanisation](humanisation.md).

## 4. Démarrer

Cliquez sur **Démarrer**, ou appuyez sur **F1** depuis n'importe quelle fenêtre. F1 arrête aussi. Pour changer la touche, cliquez sur le badge `F1` puis appuyez sur la nouvelle combinaison (Échap annule).

## 5. Créer une macro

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

## 6. Garder l'appli discrète

- **Épingler** : petite fenêtre toujours visible dans un coin.
- **×** : masque la fenêtre, les raccourcis restent actifs ; **Alt+F4** quitte.

Détails : [Utilisation](utilisation.md).
