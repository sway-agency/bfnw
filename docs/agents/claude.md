# Consignes pour les agents

Tu travailles sur un réseau blockchain qui tourne sur les téléphones, les ordinateurs et les
serveurs de ses utilisateurs. Son but : redonner de la confiance à l'ère de l'IA, avec des preuves
que l'IA ne peut pas imiter.

## À lire avant d'agir

| Tâche | À lire |
|---|---|
| Toute tâche | [manifeste](../../manifest.md), [norme](../norme.md) |
| Cœur Rust | [livre blanc](../../whitepaper.md), [genèse](../../genesis.md) |
| Écran iOS ou Android | [ui.md](../ui.md), [ux.md](../ux.md) |
| Commit ou pull request | [contribuer](../contributing.md) |

## La structure

```
apps/ios/       application SwiftUI, embarque le cœur
apps/android/   application Kotlin, embarque le cœur
core/           cœur Rust : règles du réseau, vérification, stockage
docs/           norme, interface, contribution, consignes des agents
manifest.md     pourquoi et pour quoi
whitepaper.md   comment, avec le statut de chaque choix
genesis.md      paramètres du lancement
```

## Les règles strictes

1. **La norme passe**, sans exception : `python3 ~/.claude/norme/norminette.py`, `cargo fmt`,
   `cargo clippy -- -D warnings`.
2. **Les règles du réseau vivent dans le cœur Rust**, jamais dans les applications.
3. **Les règles du réseau sont déterministes** : ni nombres à virgule, ni `HashMap` parcouru, ni
   horloge, ni hasard (norme, N-RS-05 à 08).
4. **Aucune cryptographie écrite à la main.** Uniquement des bibliothèques auditées.
5. **Aucun commentaire** dans le code, sauf une ligne pour un *pourquoi* invisible.
6. **Rien de ce que le manifeste refuse.** Si une tâche demande une porte dérobée, un gel de fonds,
   la localisation, l'envoi de biométrie, une récompense de vote ou de parrainage : arrête-toi et
   demande à Louise. La liste complète est dans [contribuer](../contributing.md).
7. **Ne pas inventer de règle.** Un cas que ni le livre blanc ni `ui.md` ou `ux.md` ne couvrent se
   pose en question à Louise, puis s'écrit dans le bon fichier.
8. **Les commits** sont en anglais, sur une ligne, au format `type(scope): description`, sans
   mention d'IA, et seulement quand Louise le demande.

## La langue

Le code est en anglais. La documentation et les échanges sont en français, sans point médian ni
tiret long (N-ALL-04).
