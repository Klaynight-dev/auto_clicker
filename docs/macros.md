# Macros

Une macro est une liste d'actions exécutées dans l'ordre. Chaque macro a un **nom**, une **touche** (optionnelle, globale) et un **mode de répétition**.

| Mode | Effet |
|---|---|
| Une fois | une seule exécution |
| Boucle | recommence jusqu'à l'arrêt (touche, bouton ou fermeture) |
| N fois | `n` exécutions (minimum 1) |

Entre deux tours, il y a toujours au moins 20 ms : une macro sans attente ne sature pas la machine.

## Actions

| Action | Paramètres | Comportement |
|---|---|---|
| **Clic** | `x`, `y`, bouton | déplace le curseur puis clique (appui de 15 à 45 ms). Le décalage de position s'applique. |
| **Attente** | `ms` | pause. La variation d'intervalle s'applique. |
| **Texte** | texte, « Entrée » | tape le texte ; avec « Entrée », valide ensuite. |
| **Touche** | combinaison | `Ctrl`/`Alt`/`Maj` + une touche **ou un bouton de souris** (clic gauche, milieu, droit, souris 4 et 5, au curseur courant). |
| **Application** | chemin | ouvre un programme, un fichier ou un lien via l'Explorateur. Le texte n'est pas interprété par un shell. |
| **Molette** | `x`, `y`, crans | fait tourner la molette au point donné (positif : vers le bas, ±100). |
| **Glisser** | départ, arrivée, bouton, durée | maintient le bouton d'un point à l'autre (300 ms par défaut). |
| **Déplacer** | `x`, `y` | place le curseur sans cliquer. |
| **Attendre une couleur** | `x`, `y`, couleur, tolérance, délai | attend que le pixel ait la couleur voulue (tolérance 0 à 255 par canal). Après le délai (10 s par défaut, 0 : sans limite), la macro s'arrête. |

Molette, glisser, déplacer et attendre une couleur sont sous « Plus d'actions… ». La couleur est lue pendant que le curseur est sur le point : si la cible change de teinte au survol, corrigez-la avec le sélecteur de couleur.

## Enregistrer ses gestes

**Enregistrer mes gestes** ajoute à la macro courante vos clics, glissés, molette et touches, avec les pauses entre eux, jusqu'à **Arrêter l'enregistrement** (aussi disponible dans la fenêtre épinglée). **Tout ce que vous tapez est enregistré, mots de passe compris** : relisez la macro avant de la partager. Ce qui se passe dans la fenêtre d'Auto Clicker et vos raccourcis ne sont pas enregistrés. Fermer la fenêtre avec le bouton système pendant l'enregistrement l'abandonne.

## Exporter et importer

**Exporter…** (sous la liste) écrit la macro courante dans un fichier JSON ; le menu des profils exporte tous les profils. **Importer…** accepte les deux. Le fichier est vérifié, ses actions sont affichées, et rien n'est ajouté sans confirmation. Les touches de raccourci ne sont jamais reprises, et un profil portant un nom existant est renommé.

Ajouter une action « Clic » avale le prochain clic à l'écran pour en prendre la position, comme **Capturer**. Pour une action « Touche », appuyez sur la combinaison voulue, ou cliquez avec la souris pour enregistrer un bouton.

La macro en cours affiche sa progression (action et tour courants).

## Noms de touches

Les touches sont enregistrées par leur **position physique** (`KeyboardEvent.code`) et envoyées en **scancodes** : la disposition du clavier (AZERTY…) n'a pas d'effet et les jeux voient une vraie touche.

Reconnues : lettres `KeyA`–`KeyZ`, chiffres `Digit0`–`Digit9`, `F1`–`F12`, `Escape`, `Tab`, `Enter`, `Space`, `Backspace`, `Delete`, `Home`, `End`, `PageUp`, `PageDown`, flèches, et la ponctuation (`Minus`, `Equal`, `Comma`, `Period`, `Slash`, `Semicolon`, `Quote`, `Backquote`, `Backslash`, crochets, `IntlBackslash`).

Une touche inconnue est ignorée sans erreur.

## Compatibilité

Les anciennes macros (étapes `{x, y, button, delay}`) sont converties automatiquement en un clic suivi d'une attente.
