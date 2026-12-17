# Serveur du mini-réseau (v0-alpha)

Un nœud de test pour 2 ou 3 iPhones. Il reçoit les transactions, produit un bloc à intervalle fixe,
tire un comité au sort parmi les téléphones et lui-même, compte les votes et note **tout** dans
SQLite.

> Pour ce test, le serveur est le seul à produire des blocs. Les téléphones vérifient chaque bloc,
> gardent leur propre copie de la chaîne et votent. Ce n'est pas encore décentralisé : c'est voulu,
> pour mesurer d'abord le comportement réel des téléphones.

## Déployer avec Docker

Depuis le dossier `core/` :

```bash
docker build -f bfnw-server/Dockerfile -t bfnw-server .
docker run -d --name bfnw -p 8080:8080 -v bfnw-data:/data \
  -e BFNW_NETWORK_KEY=une-cle-longue-et-secrete \
  --restart unless-stopped bfnw-server
```

L'app alpha accepte HTTP pour aller vite, mais la clé du réseau circule alors en clair. Pour un
test de plusieurs jours, placer le serveur derrière Caddy, Traefik ou un tunnel Cloudflare, puis
saisir l'adresse `https://…` dans l'app.

## Lancer en local

```bash
cd core
BFNW_NETWORK_KEY=test cargo run --release -p bfnw-server
```

## Réglages

| Variable | Défaut | Rôle |
|---|---|---|
| `BFNW_BIND` | `0.0.0.0:8080` | Adresse d'écoute |
| `BFNW_DB` | `bfnw.db` | Fichier SQLite |
| `BFNW_NETWORK_KEY` | aucune | Clé exigée dans l'en-tête `x-network-key` |
| `BFNW_BLOCK_INTERVAL_MS` | `10000` | Un bloc toutes les 10 secondes |
| `BFNW_COMMITTEE_SIZE` | `3` | Taille du comité tiré au sort |
| `BFNW_FAUCET_UNITS` | `1000` | Unités offertes à chaque nouvel appareil |
| `BFNW_METRICS_INTERVAL_MS` | `30000` | Fréquence des mesures du serveur |

## Récupérer les données

```bash
curl -H "x-network-key: …" https://ton-serveur/v0/status
curl -H "x-network-key: …" https://ton-serveur/v0/export -o bfnw.db
sqlite3 bfnw.db
```

| Table | Contenu |
|---|---|
| `blocks` | Chaque bloc : taille, transactions, temps de construction, comité, quorum, votes, finalité |
| `votes` | Chaque vote : délai, résultat, temps de vérification |
| `transactions` | Chaque transaction : reçue, vérifiée, acceptée ou refusée, incluse |
| `telemetry` | Chaque événement des téléphones, avec tout leur contexte en JSON |
| `requests` | Chaque requête HTTP : chemin, statut, latence, tailles, appareil, adresse |
| `devices` | Les appareils inscrits |
| `server_metrics` | L'état du serveur toutes les 30 secondes |
| `server_events` | Démarrages et erreurs du serveur |

Exemples :

```sql
SELECT AVG(finalized_at_ms - proposed_at_ms) FROM blocks WHERE finalized_at_ms IS NOT NULL;
SELECT kind, COUNT(*) FROM telemetry GROUP BY kind;
SELECT json_extract(payload, '$.context.battery_level'), device_ts_ms FROM telemetry
  WHERE kind = 'sync_end' ORDER BY device_ts_ms;
```
