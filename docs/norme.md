# La Norme du projet

> **Version 0.1, 17 décembre 2026.** Reprend la Norme de Sway (`~/.claude/norme/NORME.md`) et
> l'adapte à Rust, Swift et Kotlin. Le code est écrit par des humains ou par des agents : la règle
> est la même.

## Comment lire ce fichier

- **[Décidé]** : on l'applique.
- **[Proposé]** : à valider avant d'en faire une règle.
- Les règles **N-ALL** sont vérifiées par la norminette. Les règles **N-RS**, **N-SW** et **N-KT**
  sont vérifiées par les linters quand c'est possible, sinon en revue de code.

---

## Chapitre I : pourquoi une norme

Deux objectifs, comme chez Sway :

- **Uniformiser** le code, pour que tout le monde le lise facilement, humains et agents.
- Écrire un code **simple, court et clair** : la bonne quantité de complexité est le minimum nécessaire.

Ici s'ajoute un troisième objectif, propre à une blockchain : **un code vérifiable**. Une erreur
dans le cœur peut faire perdre de l'argent à tout le monde, et ne se corrige pas après coup.

---

## Chapitre II : règles communes

### Partie obligatoire [Décidé]

- **N-ALL-01** : une ligne ne se termine jamais par des espaces ou des tabulations.
- **N-ALL-02** : deux lignes vides consécutives sont interdites.
- **N-ALL-03** : tout fichier se termine par un unique retour à la ligne.
- **N-ALL-04** : pas de point médian ni de tiret long dans un texte destiné à l'utilisateur. On
  sépare avec une virgule, un deux-points, des parenthèses ou un point. Dans l'interface, deux
  éléments côte à côte s'espacent, sans glyphe décoratif (`•`, `|`, `/`). Le détail des exceptions
  est dans la Norme de Sway.
- Le code est en **anglais** (identifiants, messages techniques). La documentation et la
  communication d'équipe sont en **français**.
- **Aucun commentaire** par défaut. Un code qui a besoin d'un commentaire a besoin d'un meilleur
  nom ou d'un découpage. Seule exception : une ligne courte quand le *pourquoi* est invisible
  (contrainte externe, contournement d'un bug tiers).
- **Ne jamais éditer un fichier généré** (liaisons UniFFI, code de build). On régénère.
- Un fichier ne dépasse pas **200 lignes** (400 pour un fichier de test). Une fonction ne dépasse
  pas **100 lignes**, et **25 lignes** dans un module utilitaire.

---

## Chapitre III : Rust (`core/`)

### Partie obligatoire [Décidé]

- **N-RS-01** : aucun `unsafe` dans le cœur (`#![forbid(unsafe_code)]`). Le code `unsafe` éventuel
  vit dans une crate de liaison séparée, la plus petite possible.
- **N-RS-02** : jamais `unwrap()`, `expect()`, `panic!()`, `todo!()` ni `unimplemented!()` hors
  des tests. Une erreur se propage avec `?`. Un nœud qui plante est un nœud qui ne valide plus.
- **N-RS-03** : chaque module a son type d'erreur, une `enum` typée. Jamais d'erreur sous forme de
  `String`.
- **N-RS-04** : `cargo fmt` et `cargo clippy -- -D warnings` passent sans aucune alerte. Les règles
  de lint sont posées dans `Cargo.toml`, jamais désactivées dans le code.

### Déterminisme (obligatoire, vérifié en revue) [Décidé]

Tous les nœuds doivent arriver au même résultat à partir des mêmes données, au bit près. Sinon le
réseau se coupe en deux.

- **N-RS-05** : aucun nombre à virgule flottante (`f32`, `f64`) dans les règles du réseau.
- **N-RS-06** : aucune itération sur un `HashMap` ou un `HashSet` dans les règles du réseau, car
  leur ordre change d'une machine à l'autre. On utilise `BTreeMap` et `BTreeSet`.
- **N-RS-07** : les règles du réseau ne lisent ni l'horloge, ni le hasard, ni le système de
  fichiers. Elles reçoivent tout en paramètre.
- **N-RS-08** : un montant a son propre type. Toute opération sur un montant est vérifiée
  (`checked_add`, `checked_sub`) : jamais de dépassement silencieux, jamais de conversion `as`.

### Cryptographie (obligatoire, vérifiée en revue) [Décidé]

- **N-RS-09** : on n'écrit jamais d'algorithme cryptographique soi-même. On utilise des
  bibliothèques reconnues et auditées.
- **N-RS-10** : une clé secrète est effacée de la mémoire après usage (`zeroize`) et n'apparaît
  jamais dans un log, une erreur ou un `Debug`.
- **N-RS-11** : chaque algorithme est désigné par un identifiant de version, pour pouvoir être
  remplacé sans reconstruire le réseau.

### Architecture (obligatoire, vérifiée en revue) [Décidé]

- **Architecture hexagonale** : les règles du réseau sont des fonctions pures. Le stockage, le
  réseau, l'horloge et la puce de sécurité sont des ports (`trait`), avec une implémentation réelle
  et une implémentation de test.
- **Le moins de dépendances possible.** Chaque nouvelle dépendance est justifiée dans la pull
  request.
- **Les tests unitaires** d'un module vivent dans un fichier `tests.rs` à côté de lui, déclaré par
  `#[cfg(test)] mod tests;`.

---

## Chapitre IV : Swift (`apps/ios/`)

### Partie obligatoire [Proposé]

- **N-SW-01** : une vue SwiftUI par fichier, du même nom que le fichier.
- **N-SW-02** : jamais de `!` pour forcer un optionnel, ni de `try!`, ni de `as!`.
- **N-SW-03** : aucun texte en dur dans une vue. Tout passe par le catalogue de chaînes
  (`Localizable.xcstrings`).
- **N-SW-04** : aucune règle du réseau dans l'application. Elle appelle le cœur Rust.
- **N-SW-05** : l'état observable utilise `@Observable`. Les tests utilisent Swift Testing.
- Le formatage suit `swift-format`.

---

## Chapitre V : Kotlin (`apps/android/`)

### Partie obligatoire [Proposé]

- **N-KT-01** : un écran Compose par fichier, du même nom que le fichier.
- **N-KT-02** : jamais de `!!`.
- **N-KT-03** : aucun texte en dur dans un écran. Tout passe par `strings.xml`.
- **N-KT-04** : aucune règle du réseau dans l'application. Elle appelle le cœur Rust.
- Le formatage et l'analyse suivent `ktlint` et `detekt`, sans alerte.

---

## Chapitre VI : la norminette

```bash
python3 ~/.claude/norme/norminette.py              # vérifie tout le dépôt
python3 ~/.claude/norme/norminette.py core         # vérifie un dossier
python3 ~/.claude/norme/norminette.py --fix        # corrige N-ALL-01, 02 et 03
python3 ~/.claude/norme/norminette.py --install-hook
```

Elle vérifie aujourd'hui les règles **N-ALL-01 à 03** sur tous les fichiers texte. Elle ne connaît
pas encore Rust, Swift ni Kotlin : en attendant, `clippy`, `swift-format`, `ktlint` et `detekt`
font ce travail, et le reste se vérifie en revue.

| Code | Règle |
|---|---|
| N-ALL-01 | Espace ou tabulation en fin de ligne |
| N-ALL-02 | Lignes vides consécutives |
| N-ALL-03 | Retour à la ligne final manquant ou multiple |
| N-ALL-04 | Point médian ou tiret long dans un texte destiné à l'utilisateur |
| N-RS-01 | `unsafe` dans le cœur |
| N-RS-02 | `unwrap`, `expect` ou `panic` hors des tests |
| N-RS-03 | Erreur non typée |
| N-RS-04 | Alerte de `rustfmt` ou de `clippy` |
| N-RS-05 | Nombre à virgule dans les règles du réseau |
| N-RS-06 | Itération sur un `HashMap` ou un `HashSet` dans les règles du réseau |
| N-RS-07 | Horloge, hasard ou fichiers lus dans les règles du réseau |
| N-RS-08 | Montant sans type dédié ou opération non vérifiée |
| N-RS-09 | Cryptographie écrite à la main |
| N-RS-10 | Clé secrète non effacée ou affichée |
| N-RS-11 | Algorithme sans identifiant de version |
| N-SW-01 à 05 | Règles Swift |
| N-KT-01 à 04 | Règles Kotlin |
