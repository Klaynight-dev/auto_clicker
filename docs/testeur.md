# Testeur

L'onglet **Testeur** sert à vérifier ce que fait réellement le clic, sans risque : il compte les clics reçus dans une zone dédiée et en tire des mesures.

<div class="duo"><img src="img/testeur-dark.jpg" alt="Testeur, thème sombre"><img src="img/testeur-light.jpg" alt="Testeur, thème clair"></div>

## Utilisation

1. Réglez le clic dans l'onglet **Clic** (préréglage, rendu humain…).
2. Ouvrez **Testeur**, placez le curseur sur la zone puis appuyez sur **F1** (ou cliquez dans la zone à la main).
3. Les clics reçus s'affichent au centre, avec une onde à chaque impact.
4. **Réinitialiser** remet les mesures à zéro.

## Mesures

| Mesure | Signification |
|---|---|
| Débit réel | clics par seconde effectivement reçus, à comparer à la cible affichée en bas (« Cible 13,5 clics/s · mesuré 12,4 clics/s ») |
| Régularité (écart-type) | dispersion des intervalles, en ms. Proche de 0 sans rendu humain ; plus élevé avec. |
| Plus court / Plus long | intervalles extrêmes observés |
| Courbe | intervalle entre chaque clic, avec la moyenne en pointillé (il faut au moins deux clics) |

## Pourquoi le débit mesuré est un peu plus bas

Le rendu humain allonge volontairement certains intervalles et ajoute des pauses, donc le débit réel est inférieur à la cible. Voir [Humanisation](humanisation.md).
