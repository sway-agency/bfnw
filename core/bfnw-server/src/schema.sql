PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;

CREATE TABLE IF NOT EXISTS kv (key TEXT PRIMARY KEY, value BLOB NOT NULL);

CREATE TABLE IF NOT EXISTS devices (
    device_id TEXT PRIMARY KEY,
    name TEXT,
    wallet_key BLOB NOT NULL,
    validator_key BLOB NOT NULL,
    model TEXT,
    os_version TEXT,
    app_version TEXT,
    registered_at_ms INTEGER,
    last_seen_ms INTEGER,
    metadata TEXT
);

CREATE TABLE IF NOT EXISTS blocks (
    height INTEGER PRIMARY KEY,
    hash BLOB NOT NULL,
    previous BLOB NOT NULL,
    bytes BLOB NOT NULL,
    size_bytes INTEGER,
    tx_count INTEGER,
    mint_count INTEGER,
    proposed_at_ms INTEGER,
    build_us INTEGER,
    state_root BLOB,
    committee TEXT,
    quorum INTEGER,
    votes INTEGER NOT NULL DEFAULT 0,
    finalized_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS transactions (
    hash BLOB PRIMARY KEY,
    sender TEXT,
    recipient TEXT,
    amount INTEGER,
    nonce INTEGER,
    size_bytes INTEGER,
    submitted_by TEXT,
    received_at_ms INTEGER,
    check_us INTEGER,
    status TEXT,
    reject_reason TEXT,
    block_height INTEGER,
    included_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS votes (
    id INTEGER PRIMARY KEY,
    height INTEGER,
    validator TEXT,
    received_at_ms INTEGER,
    latency_ms INTEGER,
    outcome TEXT,
    verify_us INTEGER,
    finalized_block INTEGER
);
CREATE INDEX IF NOT EXISTS votes_by_height ON votes (height, validator);

CREATE TABLE IF NOT EXISTS telemetry (
    event_id TEXT PRIMARY KEY,
    device_id TEXT,
    kind TEXT,
    device_ts_ms INTEGER,
    received_at_ms INTEGER,
    payload TEXT
);
CREATE INDEX IF NOT EXISTS telemetry_by_kind ON telemetry (kind, device_id, device_ts_ms);

CREATE TABLE IF NOT EXISTS requests (
    id INTEGER PRIMARY KEY,
    ts_ms INTEGER,
    method TEXT,
    path TEXT,
    query TEXT,
    status INTEGER,
    latency_us INTEGER,
    request_bytes INTEGER,
    response_bytes INTEGER,
    device_id TEXT,
    user_agent TEXT,
    remote TEXT
);

CREATE TABLE IF NOT EXISTS server_metrics (ts_ms INTEGER, payload TEXT);
CREATE TABLE IF NOT EXISTS server_events (ts_ms INTEGER, kind TEXT, payload TEXT);
