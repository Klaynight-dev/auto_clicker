# Nouveautés

Source unique des notes de version : elle est affichée dans l'appli après une mise à jour et reprise telle quelle dans la release GitHub.
Une section par version, la plus récente en premier : `## x.y.z · AAAA-MM-JJ`, puis une puce par nouveauté.

## 0.4.0 · 2026-12-29
- Quand un réglage ou une macro change, « Non enregistré » apparaît en bas : un clic enregistre dans le profil actif, crée un nouveau profil ou annule les modifications.
- Les réglages du clic sont maintenant conservés d'un lancement à l'autre.
- Minuterie : arrêt automatique après une durée et départ différé avec compte à rebours.
- Arrêt d'urgence : pousser la souris dans un coin de l'écran arrête le clic ou la macro (désactivable dans les préférences).
- Nouvelles actions de macro : molette, glisser, déplacer le curseur et attendre une couleur à l'écran.
- « Enregistrer mes gestes » transforme vos clics, votre molette et votre clavier en actions de macro.
- Export et import des profils et des macros, avec vérification des actions avant tout ajout.
- Un profil peut s'activer tout seul quand une application choisie passe au premier plan.
- L'arrière-plan peut reprendre le fond d'écran de Windows, derrière l'interface.
- Les images de fond sont gardées dans un historique (20 au plus) : un clic en remet une, et un diaporama peut les faire défiler.
- Correction : choisir « Aucun » ne fait plus oublier l'image de fond.
- Correction : sur une image très sombre ou très claire, l'en-tête, la barre du bas et les cartes restent lisibles.
- Correction : la pastille des sélecteurs reste sous l'option choisie, même avec un libellé long.
- Les bulles d'aide ont toutes le même style, aux couleurs du thème.
- L’emoji d’une macro se choisit dans une liste.
- « Non enregistré » arrive avec une petite animation.
- Liste blanche et noire plus simples : un seul champ de recherche et une seule liste, les programmes ouverts en premier.
- Correction : ajouter un raccourci à la liste d'applications fonctionne.
- Correction : les positions fixes et les clics de macro visent mieux sur plusieurs écrans.
- Correction : dans les préférences, « Retour » reste visible au défilement et aucun onglet ne paraît sélectionné.
- Correction : le bouton de la documentation ouvre le site.

## 0.3.2 · 2026-12-16
- Correction : dans la liste blanche ou noire, « Applications » et « Détecter » ne recouvrent plus toute la fenêtre.
- Site : captures et vidéos refaites avec la nouvelle interface, avec la cadence à la règle et le voile de capture.

## 0.3.1 · 2026-12-14
- Nouveau look : la page Clic reprend les couleurs de Tafac (sable et cacao en clair, brun-noir chaud en sombre) et sa police SN Pro.
- La cadence se règle en tirant une règle de 1 à 100 clics par seconde, avec un aperçu des clics sur 2 secondes qui montre aussi le rendu humain.
- « Maintenir pour cliquer » peut aussi se faire avec le bouton de la souris : le clic tourne tant que tu le maintiens.
- « Capturer le point » ouvre un voile sur tout l'écran avec un curseur en croix : le clic est capté sans toucher l'application dessous, et une vignette de l'écran montre où ça va cliquer.
- Les explications des réglages passent dans de petites bulles au survol, sous un « i » ou sur les options du rendu humain.
- Les Préférences glissent par-dessus la page, et le bouton de mise à jour s'anime à chaque étape.
- Correction : le bloc « Rendu humain » n'est plus coupé quand on le modifie.
- Correction : la rangée « Répétition » des macros ne déborde plus.

## 0.3.0 · 2026-12-14
- Les boutons de la souris (milieu, précédent, suivant) peuvent maintenant servir de raccourci pour le clic et les macros.
- « Maintenir pour cliquer » se règle désormais séparément pour le clic et pour chaque macro (case « Maintenir pour lancer » dans la macro).
- Pendant le choix d'un raccourci, une touche déjà utilisée (F1 par exemple) peut être réaffectée sans être interceptée.
- Filtre par application, interface bilingue français/anglais et image de fond personnalisée.
- Correction : la croix des fenêtres s'affiche à nouveau dans la version installée.
- Correction : une touche déjà utilisée comme raccourci (F1 par exemple) n'est plus avalée quand on veut la réaffecter.
- Correction : le raccourci « maintenir » n'arrête plus une autre macro que celle qu'on vient de relâcher.

## 0.2.4 · 2026-12-10
- Les préférences s'ouvrent maintenant dans une page pleine fenêtre, plus dans une petite fenêtre.
- Après une mise à jour, une fenêtre « Nouveautés » résume ce qui a changé. Elle reste consultable depuis les préférences.
- Testeur : la bordure du bas de la zone de test n'est plus coupée.
- Site : le déploiement est fiabilisé.

## 0.2.3 · 2026-12-10
- Nouvelle préférence « Lancer au démarrage » : l'appli s'ouvre avec Windows, réduite dans la barre des tâches.
- Nouveau choix de thème dans les préférences : Auto (suit Windows), Clair ou Sombre.
- Site : la barre du haut contient désormais ses liens, le bouton de thème et « Télécharger » sans déborder.

## 0.2.2 · 2026-12-10
- Après une mise à jour, la nouvelle version repasse au premier plan au lieu de rester derrière les autres fenêtres.
- Site : le bouton « Télécharger » ne déborde plus de la barre sur petit écran.

## 0.2.1 · 2026-12-10
- Menu personnalisé de la zone de notification, avec une préférence pour garder l'appli en arrière-plan.
- Les touches sont envoyées en scancodes : le ², la ponctuation et les autres touches sont bien reconnus.
- Alt+F4 quitte vraiment l'application, même en arrière-plan.
- La colonne de droite défile quand son contenu dépasse la fenêtre.

## 0.2.0 · 2026-12-10
- Interface refaite : plusieurs macros, un testeur de clics et des profils de réglages.
- Macros à actions typées : clic, touche ou raccourci, lancement d'une application.
- Capture d'un point à l'écran, choix d'une application à parcourir ou à détecter, clic de souris utilisable comme touche.
- Site : section Documentation.

## 0.1.2 · 2026-12-10
- Version épinglée : une petite fenêtre toujours visible dans un coin de l'écran.
- Les touches déclencheurs sont affichées près du bouton Démarrer.

## 0.1.1 · 2026-12-10
- Installeur Windows en français, installé pour l'utilisateur courant.
