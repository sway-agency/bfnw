# ui.md : à quoi ressemble l'application

> **Version 0.1, 17 décembre 2026.** À lire avant toute modification d'un écran iOS ou Android.
> Ce fichier dit *à quoi ça ressemble* ; [`ux.md`](ux.md) dit *comment ça se comporte*.
> Reprend l'esprit de la direction artistique de Sway, adapté aux applications natives.

## Comment lire ce fichier

- **[Décidé]** : tranché par Louise. On l'applique sans discuter.
- **[Proposé]** : proposition à valider avant de s'en servir comme d'une règle.
- **[À trancher]** : personne n'a encore choisi. Voir les questions en fin de fichier.

Si un cas n'est pas couvert : ne pas inventer. Poser la question à Louise, puis ajouter la règle ici.

Les deux applications doivent se ressembler. **Toute évolution d'un composant commun se reporte
sur l'autre plateforme dans le même changement.**

---

## 0. L'esprit

On manipule de l'argent et des preuves : l'interface doit inspirer confiance au premier regard.

- **[Proposé] La retenue.** Noir, blanc, greige. Une seule couleur vive par écran : l'accent. Les
  autres couleurs n'apparaissent que pour porter un sens, jamais pour décorer.
- **[Proposé] Le vide est un matériau.** Un écran montre une chose à la fois. Quand il paraît
  chargé, on enlève avant de réorganiser.
- **[Proposé] La typographie fait le travail.** La hiérarchie vient de la taille, de la graisse et
  de l'espace, pas de cadres ni d'icônes en plus.
- **[Proposé] La précision.** Mêmes rayons, mêmes marges, mêmes couleurs d'un écran à l'autre.
- **[Proposé] Le mouvement est feutré.** Il accompagne, il ne se montre pas.
- **[Proposé] Le ton des textes suit.** Phrases courtes, mots justes, aucun point d'exclamation,
  aucun emoji.
- **[Proposé] Natif d'abord.** Chaque application respecte les codes de sa plateforme : navigation,
  gestes de retour, feuilles, boutons système. La marque se reconnaît, l'application ne se déguise
  pas.

Ce qu'on ne fait pas : des couleurs vives côte à côte, des ombres marquées, des badges partout, des
dégradés sur des boutons, des chiffres qui clignotent, un écran plein à ras bord.

---

## 1. Couleurs

- **[À trancher]** Le projet n'a pas encore d'identité. En attendant, on part de la palette de Sway.

| Rôle | Nom | Valeur claire |
|---|---|---|
| Texte et bouton principal | `ink` | `#1d1d1f` |
| Accent | `accent` | `#dc5d38` |
| Accent, fond doux | `accentSoft` | `#ffe8e0` |
| Succès | `success` | `#1f8a5b` |
| Texte secondaire | `subtle` | `#4b4b50` |
| Texte discret | `muted` | `#5f5f66` |
| Filet | `hairline` | noir à 12 % |
| Fond | `canvas` | `#f3f0ec` |
| Surface (carte, feuille) | `surface` | `#fefefd` |

- **[Proposé]** Aucune couleur en dur dans une vue. Les couleurs vivent dans le catalogue d'assets
  (iOS) et le thème Compose (Android), sous les mêmes noms.
- **[Proposé]** Chaque couleur a sa variante sombre. L'application suit le réglage du téléphone.
- **[Proposé]** Une erreur s'écrit à la couleur d'accent, pas en rouge.
- **[Proposé]** Le rouge est réservé aux actions destructives (section 4).

---

## 2. Typographie

- **[À trancher]** Police système (SF Pro, Roboto) ou police de marque (Satoshi). Voir la question 2.
- **[Proposé]** Le texte suit la taille choisie par l'utilisateur dans ses réglages (Dynamic Type,
  échelle de police Android). Aucun écran ne casse en très grande taille.
- **[Proposé]** Un montant s'affiche en chiffres à chasse fixe, toujours avec son unité, jamais
  tronqué. S'il ne tient pas, la police réduit, le nombre ne se coupe pas.

---

## 3. Formes

- **[Proposé]** Une échelle de rayons, et rien d'autre :

| Élément | Rayon |
|---|---|
| Bouton, pilule | capsule |
| Champ, tuile | 12 pt |
| Feuille, toast | 20 pt |
| Carte | 22 pt |

- **[Proposé]** Deux éléments côte à côte se séparent par un espace, jamais par un glyphe (N-ALL-04).
- **[Proposé]** On n'emboîte pas une carte dans une carte.

---

## 4. Les composants communs

**[Proposé]** Avant d'écrire un bouton, une carte ou un état vide, on prend celui qui existe. Les
composants portent le même nom sur les deux plateformes.

| Besoin | Composant |
|---|---|
| Bouton | `ActionButton` (`solid`, `ghost`, `soft`, `danger`) |
| Montant | `AmountText` |
| Adresse ou identifiant | `AddressText` (début et fin visibles, copie au toucher) |
| Statut | `StatusPill` |
| Carte | `Card` |
| État vide ou erreur | `EmptyState` |
| Chargement | `SkeletonRows` |
| Confirmation | `ConfirmSheet` |
| Message bref | `Toast` |

- **[Proposé]** `solid` : noir, l'action principale, une seule par écran. `ghost` : l'action
  secondaire. `soft` : une action discrète. `danger` : rouge effacé, fond clair et texte rouge.
- **[Proposé]** Un bouton tient sur une seule ligne. Un bouton à icône seule a toujours un libellé
  d'accessibilité.

---

## 5. Animations

- **[Proposé]** Ça entre vite, ça se pose doucement. Jamais de mouvement linéaire, jamais d'attente
  imposée.
- **[Proposé]** Les valeurs vivent dans un seul fichier par plateforme, sous les mêmes noms :

| Jeton | Valeur | Sert à |
|---|---|---|
| `enter` | 0,55 s, sortie douce | apparition |
| `exit` | 0,2 s | disparition |
| `springSnap` | raideur 380, amortissement 32 | ouverture, filtres |
| `springOrganic` | raideur 180, amortissement 15 | appui |

- **[Proposé]** Le réglage « réduire les animations » du téléphone est toujours respecté.
- **[Proposé]** Une animation dit d'où vient un élément, où il va ou ce qui a changé. Sinon, on
  l'enlève.

---

## 6. Chargement, vide, erreur

- **[Proposé]** Chargement : un squelette à la forme de ce qui arrive. Pas de roue qui tourne au
  milieu d'un écran.
- **[Proposé]** Vide : `EmptyState`, une phrase et l'action qui permet d'en sortir.
- **[Proposé]** Hors ligne : l'écran le dit, montre les dernières données connues et leur date.

---

## Questions ouvertes

1. **Identité** : nom, couleur d'accent et logo du projet.
2. **Police** : police système, plus accessible et plus légère, ou police de marque ?
3. **Mode sombre** : dès la première version, ou plus tard ?

## Décisions prises

| Date | Décision |
|---|---|
| 17/12/2026 | Interface native : SwiftUI sur iOS, Kotlin sur Android, cœur Rust partagé |
