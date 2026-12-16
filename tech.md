# Choix techniques

## Décidé

- **Cœur du réseau :** Rust uniquement, pour un code rapide et léger.
- **Application iOS :** SwiftUI, avec le cœur Rust embarqué.
- **Application Android :** Kotlin, avec le cœur Rust embarqué.
- **Ordinateurs et serveurs :** le même cœur Rust, sans interface mobile.

## Répartition

| Partie | Langage | Rôle |
|---|---|---|
| Cœur | Rust | Règles du réseau, vérification, tirage au sort, échanges entre appareils, stockage, exécution des programmes |
| Interface | SwiftUI, Kotlin | Écrans, notifications, tâches de fond |
| Clés et biométrie | Swift, Kotlin | Accès à la puce de sécurité, qui signe à la demande du cœur |

Les règles du réseau sont écrites une seule fois, dans le cœur. L'interface n'en contient aucune.

## À valider

- Lien entre Rust et les applications : UniFFI, qui génère le code Swift et Kotlin.
- Interface Android : Jetpack Compose.
- Programmes hébergés : WebAssembly, avec un interpréteur sur iPhone, car iOS restreint la compilation à la volée.
- Signatures : ML-DSA, dans la puce quand elle le permet, dans le cœur Rust sinon.

## À mesurer en premier

1. Ce qu'un iPhone et un Android peuvent vérifier en tâche de fond, et à quelle fréquence.
2. La batterie et les données consommées par une nuit de participation.
3. La taille et le temps de vérification de 500 signatures post-quantiques.
