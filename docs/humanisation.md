# Humanisation

Trois réglages rendent le rythme moins régulier. Les valeurs suivent une loi **en cloche** (somme de deux tirages uniformes) : les écarts proches de la moyenne sont plus fréquents, comme chez un humain.

| Réglage | Effet |
|---|---|
| **Variation d'intervalle** (% de l'intervalle) | allonge ou raccourcit chaque délai, jusqu'à ± ce pourcentage. Dans une macro, s'applique aux actions « Attente ». |
| **Décalage de position** (px) | écart aléatoire autour du point visé, jusqu'à ± ce nombre de pixels. Uniquement avec une position fixe, ou sur les actions « Clic » d'une macro. |
| **Pauses aléatoires** | 3 % des cycles ajoutent une pause de 0,3 à 1,5 s. Actif seulement si l'intervalle est ≥ 200 ms : à cadence rapide, ces pauses ressembleraient à de gros accrocs. Clic simple uniquement. |

## Durée d'appui

Indépendamment des réglages, le bouton n'est jamais pressé instantanément : l'appui dure une fraction de l'intervalle, plafonnée à 80 ms, pour que les cadences élevées restent atteignables. Un double clic place un court intervalle entre ses deux clics.

## Précision

L'intervalle est mesuré **depuis le début du cycle** (la durée d'appui ne s'y ajoute pas). L'attente dort par petites tranches pour réagir vite à l'arrêt, puis boucle activement sur les 2 dernières ms, car Windows dépasse ses `sleep` jusqu'à ~15 ms, ce qui limiterait sinon la cadence à environ 60/s.
