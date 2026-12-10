# Utilisation

## Clic simple

| Réglage | Détail |
|---|---|
| Intervalle | heures + minutes + secondes + millisecondes, minimum 1 ms. Environ 1000 clics/s sont atteignables. |
| Bouton | gauche, milieu ou droit |
| Type | simple ou double clic |
| Répétition | infinie, ou un nombre de clics défini (arrêt automatique) |
| Position | curseur actuel, ou position fixe `X / Y` |

Pour une position fixe, **Capturer** avale le prochain clic gauche n'importe où à l'écran (l'application visée ne le reçoit pas) et en enregistre les coordonnées. Un variante à minuteur lit la position du curseur après 3 s, utile quand le clic est impossible (menu qui se ferme…). Pendant la capture, la fenêtre se réduit comme en mode épinglé pour ne pas gêner.

## Raccourcis globaux

- **F1** démarre / arrête le clic simple, **même fenêtre en arrière-plan**.
- Chaque macro peut avoir sa propre touche (voir [Macros](macros.md)).
- Un raccourci accepte `Ctrl`, `Alt`, `Maj` + une touche. **Échap** annule la capture.
- Les boutons de souris ne sont **pas** utilisables comme raccourci global (ils le sont comme action « Touche » dans une macro).
- Si une combinaison est déjà prise par un autre programme, l'erreur s'affiche sous le raccourci.

## Profils

Un profil = un réglage complet (clic simple + toutes les macros) sauvegardé sous un nom. Enregistrer sous un nom existant l'écrase. Charger un profil remplace les réglages courants.

## Mode épinglé

Réduit la fenêtre en une petite fenêtre (260×170) toujours au premier plan, posée dans un coin de l'écran (haut/bas, gauche/droite, dans la zone de travail hors barre des tâches). Le coin se change depuis le bouton d'épinglage ; désépingler restaure la fenêtre centrée.

## Zone de notification

Préférence « garder en arrière-plan » (activée par défaut) :

- le bouton **×** masque la fenêtre, l'application reste active (les raccourcis marchent toujours) ;
- clic gauche sur l'icône : réaffiche la fenêtre ; clic droit : menu (afficher / quitter) ;
- **Alt+F4** quitte vraiment l'application, même en arrière-plan ;
- désactivée, le bouton × quitte.

## Mises à jour

Un bouton unique recherche, télécharge, vérifie la signature, installe et relance. Les versions viennent des releases GitHub (`latest.json`).

## Données

Tout est enregistré localement dans le `localStorage` de la fenêtre (clé `ac`) : macros, raccourcis, profils, coin d'épinglage, préférences. Rien n'est envoyé en ligne en dehors de la vérification de mise à jour.
