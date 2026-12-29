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

Carte « Applications » (colonne de droite, qui se déplie en glissant) : **Toutes** (aucune restriction), **Liste blanche** (clique seulement quand la fenêtre au premier plan appartient à un des programmes listés) ou **Liste noire** (ne clique jamais dans ceux-là). Cherchez une application dans la liste (les programmes ouverts en premier) et cliquez pour l’ajouter. Un programme absent de la liste s’ajoute en tapant son nom en `.exe`, ou avec **Parcourir…**.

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
| Langue | Auto (suit Windows, sinon anglais), français, anglais, espagnol, allemand ou portugais du Brésil |
| Arrière-plan | aucun, image personnalisée (PNG, JPEG, GIF ou WebP, 3 Mo max) ou fond d'écran de Windows (y compris celui d'une application de fonds animés), avec réglage de l'assombrissement. Les 20 dernières images restent en historique (« Aucun » ne les efface pas) et peuvent défiler en diaporama (10 s à 30 min, en pause quand la fenêtre est cachée). Elles sont copiées dans le sous-dossier `backgrounds` du dossier de stockage |
| Nouveautés | ce qui a changé dans les dernières versions |
| Documentation | ouvre ce guide dans le navigateur |
| Stockage des données | dossier des profils, macros et préférences |

## Minuterie et arrêt d'urgence

La ligne **Minuterie** (bouton **Modifier**) permet d'arrêter après une durée et de différer le départ (compte à rebours affiché). Elle vaut aussi pour les macros ; pas de départ différé avec « Maintenir ».

**Arrêt d'urgence** (activé par défaut, réglable dans les Préférences) : pousser la souris dans un coin de l'écran arrête le clic ou la macro.

## Profils

Un profil = un réglage complet (clic simple + toutes les macros) sauvegardé sous un nom. Enregistrer sous un nom existant depuis le menu l'écrase. Charger un profil remplace les réglages courants.

Dès que les réglages diffèrent du profil actif, **Non enregistré** apparaît dans la barre du bas : **Enregistrer** (dans le profil actif), **+** (nouveau profil) ou la flèche (annuler les modifications).

L'icône à côté d'un profil lui associe des applications (`programme.exe`) : il s'active quand l'une d'elles passe au premier plan. La bascule n'a jamais lieu pendant un clic, une macro, un enregistrement ou une capture, ni quand des modifications ne sont pas enregistrées.

Les profils s'exportent et s'importent en JSON depuis le même menu (voir [Macros](macros.md)).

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
