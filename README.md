# Sway Blockchain

> Nom provisoire, le nom définitif reste à trouver.

Une blockchain qui tourne sur les téléphones, les ordinateurs et les serveurs de ses utilisateurs, pour certifier l'information, échanger de la valeur et voter, avec des preuves que l'IA ne peut pas imiter.

**Statut :** v0-alpha. Un cœur Rust et une app iOS pour tester la signature post-quantique et la tâche de fond sur un vrai iPhone.

## Les documents

| Document | Contenu |
|---|---|
| [manifest.md](manifest.md) | Pourquoi ce projet, ce qu'il veut et ce qu'il refuse |
| [whitepaper.md](whitepaper.md) | Comment le réseau fonctionne, choix par choix |
| [genesis.md](genesis.md) | Les paramètres du lancement |
| [docs/norme.md](docs/norme.md) | La norme de code |
| [docs/ui.md](docs/ui.md) et [docs/ux.md](docs/ux.md) | L'apparence et le comportement des applications |
| [docs/contributing.md](docs/contributing.md) | Comment contribuer |
| [docs/agents/claude.md](docs/agents/claude.md) | Les consignes pour les agents de code |

## La structure

```
apps/ios/       application SwiftUI
apps/android/   application Kotlin
core/           cœur Rust, partagé par toutes les plateformes
docs/           norme, interface, contribution
```

## Démarrer

```bash
cd core
cargo test
```

Les applications iOS et Android sont à créer : voir [apps/ios](apps/ios/README.md) et
[apps/android](apps/android/README.md).
