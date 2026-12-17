# Contribuer

Merci de vouloir aider. Ce projet construit une infrastructure de confiance : chaque contribution
doit pouvoir être relue, comprise et vérifiée par quelqu'un d'autre.

## Avant de commencer

1. Lire le [manifeste](../manifest.md) : il dit ce que nous construisons et ce que nous refusons.
2. Lire la [norme](norme.md) avant d'écrire du code.
3. Lire [ui.md](ui.md) et [ux.md](ux.md) avant de toucher à un écran.

## Installer

| Partie | Outils |
|---|---|
| `core/` | Rust stable (`rustup`), `rustfmt`, `clippy` |
| `apps/ios/` | Xcode, iOS 26 ou plus récent |
| `apps/android/` | Android Studio, Android 17 ou plus récent pour les clés post-quantiques |

```bash
cd core
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 ~/.claude/norme/norminette.py
```

## Proposer un changement

1. Créer une branche depuis `main`.
2. Écrire d'abord le test qui échoue, puis le code qui le fait passer.
3. Vérifier la norme, les tests et les linters.
4. Ouvrir une pull request qui dit **pourquoi**, **ce qui change** et **comment c'est prouvé**.

## Les commits

Format [Conventional Commits](https://www.conventionalcommits.org), en anglais, sur une seule ligne,
sans mention d'outil d'IA :

```
type(scope): description
```

| Type | Usage |
|---|---|
| `feat` | Nouvelle fonctionnalité |
| `fix` | Correction de bug |
| `refactor` | Changement de structure sans changement de comportement |
| `test` | Ajout ou modification de tests |
| `docs` | Documentation uniquement |
| `chore` | Maintenance, dépendances, configuration |

Scopes : `core`, `ios`, `android`, `docs`, `manifest`, `whitepaper`, `genesis`.

```
feat(core): verify a post-quantum signature
fix(ios): keep the send button visible above the keyboard
docs(whitepaper): describe the device roles
```

## Les changements sensibles

Une pull request qui touche aux règles du réseau, à la cryptographie, au wallet ou à la
récupération demande **deux relectures indépendantes**, et un test qui montre le comportement attendu.

## Ce qu'on ne fusionnera jamais

Ces fonctions contrediraient le manifeste, quelle que soit la raison avancée :

- une clé ou un compte capable de déplacer, geler ou confisquer les fonds d'un autre ;
- une récupération de wallet décidée par un humain ou par un vote ;
- un transfert automatique après une période d'inactivité ;
- la collecte de la localisation, ou l'envoi de données biométriques hors du téléphone ;
- une récompense pour le parrainage ou pour le vote ;
- une note attribuée aux personnes.

## Signaler une faille

Ne publiez jamais une faille de sécurité dans une issue publique. **[À trancher]** L'adresse de
contact sera publiée ici.

## Le comportement attendu

La liberté de chacun s'arrête là où commence celle des autres. Le harcèlement, le racisme, les
LGBT+phobies et toute autre forme de haine ne sont pas tolérés. Être en désaccord est un droit : on
critique des idées et du code, jamais des personnes.
