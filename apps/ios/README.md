# Application iOS (v0-alpha, réseau de test)

SwiftUI, avec le cœur Rust embarqué. iOS 26 ou plus récent, pour les clés ML-DSA dans la puce de
sécurité.

## Ce que l'app fait

- **Deux clés dans la puce :** la clé du wallet, protégée par Face ID, signe les transferts. La
  clé de vote, sans Face ID, signe les votes, y compris en arrière-plan. Elle n'est lisible
  qu'après le premier déverrouillage de l'iPhone.
- **Une copie de la chaîne :** l'app télécharge chaque bloc, le vérifie avec le cœur Rust et le
  garde dans un fichier local, rejoué au lancement. Si le serveur repart de zéro, la copie aussi.
- **Les votes :** quand l'iPhone est tiré au sort dans le comité d'un bloc récent, il signe le vote
  et l'envoie.
- **Les transferts :** vers un autre appareil inscrit, avec Face ID.
- **La mesure :** le temps de vérification de 500 signatures ML-DSA.
- **Les données :** chaque action, avec l'état de l'appareil au même instant.

## Les données collectées

Chaque événement porte un contexte : état de l'app, batterie, charge, mode économie d'énergie,
état thermique, réseau (Wi-Fi ou cellulaire, coûteux, limité, IPv4, IPv6), mémoire disponible,
temps CPU, défauts de page, changements de contexte, espace disque, données protégées
disponibles, autorisation de l'actualisation en arrière-plan.

| Événement | Contenu |
|---|---|
| `app_launch`, `register` | modèle, version d'iOS et de l'app, mémoire, processeurs, langue, fuseau, puce |
| `sync_start`, `sync_end` | déclencheur, hauteurs locale et serveur, blocs appliqués, votes, durée |
| `blocks_fetched` | latence, octets, nombre de blocs |
| `block_applied` | hauteur, hash, racine d'état, taille, temps de vérification, délai de réception, comité |
| `vote_signed`, `vote_sent` | temps de signature, latence, résultat, finalité, temps de vérification du serveur |
| `vote_skipped` | vote trop tardif (plus de 30 blocs de retard) |
| `tx_signed`, `tx_submitted` | temps avec Face ID, nonce, statut, raison d'un refus |
| `chain_replay`, `chain_reset` | rejeu au lancement, durée, remise à zéro et sa raison |
| `bg_task_*`, `bg_grace_expired` | tâches de fond programmées, lancées, finies ou coupées par iOS |
| `scene_phase`, `network_change`, `battery_*`, `thermal_change`, `power_mode_change`, `memory_warning`, `protected_data_*`, `time_zone_change` | changements d'état du système |
| `telemetry_flush`, `error` | envois de mesures, erreurs de chaque étape |

Les événements s'écrivent d'abord dans un fichier sur l'iPhone, puis partent par lots de 500.
Chacun a un identifiant unique : un renvoi après une coupure ne crée pas de doublon. Rien ne se
perd hors ligne. **Exporter les mesures** partage le dossier local.

## Lancer sur son iPhone

Prérequis : Xcode, Rust (`brew install rustup`, puis `rustup default stable`), XcodeGen
(`brew install xcodegen`).

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
./setup.sh
```

Puis, dans Xcode :

1. Brancher l'iPhone et le choisir comme destination.
2. Cibles **Social** et **Wallet**, onglet **Signing & Capabilities** : choisir son équipe. Si le
   préfixe `app.sway` est refusé, le changer dans `project.yml`, puis relancer `./setup.sh`.
3. Lancer avec ⌘R. Au premier lancement, autoriser le développeur sur l'iPhone :
   **Réglages, Général, VPN et gestion de l'appareil**.
4. Dans **Réseau de test**, saisir l'adresse du serveur, la clé du réseau et un nom, puis
   **Enregistrer et rejoindre**.

## Pour un test de plusieurs jours

- Lancer l'app une fois depuis l'écran d'accueil, pas seulement depuis Xcode.
- Laisser l'**actualisation en arrière-plan** active dans les réglages de l'iPhone.
- iOS décide seul quand l'app tourne en arrière-plan : les trous dans les données sont eux aussi
  une mesure.
- Avec un compte Apple gratuit, l'app expire au bout de 7 jours.

## Les fichiers

| Dossier | Rôle |
|---|---|
| `Shared/Node` | Copie de la chaîne, votes, transferts, tâches de fond |
| `Shared/Network` | Client HTTP et formats de l'API |
| `Shared/Telemetry` | Contexte de l'appareil, journal local, envoi des mesures |
| `Shared/Model` | Clés, trousseau, mesure des signatures |
| `Social/Screens`, `Wallet/Screens` | Écrans |
| `project.yml`, `build-core.sh`, `setup.sh` | Projet, compilation du cœur, mise en route |

`Generated/`, `Sway.xcodeproj` et `Info.plist` sont générés : ne pas les modifier à la main.
