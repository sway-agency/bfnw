# Application iOS (v0-alpha)

SwiftUI, avec le cœur Rust embarqué. iOS 26 ou plus récent, pour les clés ML-DSA dans la puce de
sécurité.

## Ce que l'alpha permet de tester

- **La clé de l'appareil :** une clé de signature post-quantique ML-DSA-65 créée dans la puce de
  sécurité de l'iPhone, protégée par Face ID.
- **Un transfert réel :** la puce signe, le cœur Rust vérifie la signature et met à jour un
  registre local de démonstration.
- **La mesure :** le temps de vérification de 500 signatures ML-DSA sur le téléphone.
- **La tâche de fond :** iOS lance la même mesure quand l'iPhone est en charge, et le journal note
  quand, combien de temps et avec quelle batterie.

## Lancer sur son iPhone

Prérequis : Xcode, Rust (`brew install rustup`, puis `rustup default stable`), XcodeGen
(`brew install xcodegen`).

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
./setup.sh
```

Puis, dans Xcode :

1. Brancher l'iPhone et le choisir comme destination.
2. Cible **Bfnw**, onglet **Signing & Capabilities** : choisir son équipe. Un compte Apple
   gratuit suffit. Si l'identifiant `app.bfnw.alpha` est refusé, le changer dans
   `project.yml`, puis relancer `./setup.sh`.
3. Lancer avec ⌘R. Au premier lancement, autoriser le développeur sur l'iPhone :
   **Réglages, Général, VPN et gestion de l'appareil**.

## Tester la tâche de fond

1. Toucher **Programmer la tâche de fond**.
2. Laisser l'iPhone en charge, verrouillé, pendant la nuit.
3. Rouvrir l'app et lire le journal.

iOS décide seul du moment. L'app est fermée après un débogage dans Xcode : la lancer une fois
depuis l'écran d'accueil avant la nuit.

## Les fichiers

| Fichier | Rôle |
|---|---|
| `project.yml` | Description du projet, source du `.xcodeproj` généré |
| `build-core.sh` | Compile le cœur Rust et génère les liaisons Swift |
| `setup.sh` | Fait les deux, puis ouvre Xcode |
| `Bfnw/` | Le code de l'app |

`Generated/`, `Bfnw.xcodeproj` et `Info.plist` sont générés : ne pas les modifier à la main.
