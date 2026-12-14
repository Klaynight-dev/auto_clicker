# Utilisation

<video src="video/demo-dark.mp4" controls muted loop playsinline preload="metadata"></video>

## Clic simple

| Réglage | Détail |
|---|---|
| Cadence | règle de 1 à 100 clics par seconde avec aperçu des 2 dernières secondes, préréglages Lent / Normal / Rapide / Turbo, ou intervalle précis (heures, minutes, secondes, millisecondes, minimum 1 ms). Intervalle nul : clics en continu. |
| Bouton | gauche, milieu ou droit |
| Type | simple ou double clic |
| Maintenir pour cliquer | le clic tourne tant que le raccourci ou le bouton de la souris est maintenu |
| Répétition | infinie, ou un nombre de clics défini (arrêt automatique) |
| Position | curseur actuel, ou position fixe `X / Y` |

Pour une position fixe, **Capturer** voile tout l'écran avec un curseur en croix : le prochain clic gauche est avalé (l'application dessous ne le reçoit pas) et ses coordonnées sont enregistrées, avec une vignette de l'écran qui montre où cliquer. Un variante à minuteur lit la position du curseur après 3 s, utile quand le clic est impossible (menu qui se ferme…). Pendant la capture, la fenêtre se réduit comme en mode épinglé pour ne pas gêner.

## Filtre d'applications

Carte « Applications » (colonne de droite, qui se déplie en glissant) : **Toutes** (aucune restriction), **Liste blanche** (clique seulement quand la fenêtre au premier plan appartient à un des programmes listés) ou **Liste noire** (ne clique jamais dans ceux-là). Ajoutez un programme par son nom, avec **Parcourir…** ou **Détecter** (programmes ayant une fenêtre ouverte).

## Raccourcis globaux

- **F1** démarre / arrête le clic simple, **même fenêtre en arrière-plan**.
- Chaque macro peut avoir sa propre touche (voir [Macros](macros.md)).
- Un raccourci accepte `Ctrl`, `Alt`, `Maj` + une touche. **Échap** annule la capture.
- Les boutons de souris ne sont **pas** utilisables comme raccourci global (ils le sont comme action « Touche » dans une macro).
- Si une combinaison est déjà prise par un autre programme, l'erreur s'affiche sous le raccourci.

## Préférences

Bouton **Préférences** en haut :

| Réglage | Effet |
|---|---|
| Zone de notification | fermer la fenêtre la garde en arrière-plan |
| Lancer au démarrage | ouvre l'application réduite à l'ouverture de session Windows |
| Thème | Auto, Clair ou Sombre |
| Langue | Auto, français ou anglais |
| Arrière-plan | image personnalisée derrière l'interface (3 Mo max) avec réglage de l'assombrissement |
| Nouveautés | ce qui a changé dans les dernières versions |
| Documentation | ouvre ce guide dans le navigateur |
| Stockage des données | dossier des profils, macros et préférences |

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

Tout est enregistré localement (par défaut dans le stockage de la fenêtre, ou dans le dossier choisi dans Préférences) : macros, raccourcis, profils, coin d'épinglage, préférences. Rien n'est envoyé en ligne en dehors de la vérification de mise à jour.
