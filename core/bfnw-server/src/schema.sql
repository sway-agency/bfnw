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
    attestations INTEGER NOT NULL DEFAULT 0,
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

CREATE TABLE IF NOT EXISTS attestations (
    id INTEGER PRIMARY KEY,
    height INTEGER,
    validator TEXT,
    received_at_ms INTEGER,
    latency_ms INTEGER,
    outcome TEXT,
    verify_us INTEGER,
    finalized_block INTEGER
);
CREATE INDEX IF NOT EXISTS attestations_by_height ON attestations (height, validator);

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

CREATE TABLE IF NOT EXISTS media (
    hash BLOB PRIMARY KEY,
    mime TEXT NOT NULL,
    bytes BLOB NOT NULL,
    size_bytes INTEGER,
    fingerprint INTEGER,
    uploaded_by TEXT,
    uploaded_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS posts (
    id BLOB PRIMARY KEY,
    bytes BLOB NOT NULL,
    author TEXT NOT NULL,
    kind INTEGER NOT NULL,
    media BLOB,
    cover BLOB,
    text TEXT NOT NULL,
    text_hash BLOB NOT NULL,
    origin INTEGER NOT NULL,
    parent BLOB,
    root BLOB NOT NULL,
    created_ms INTEGER,
    received_at_ms INTEGER,
    expires_ms INTEGER,
    check_us INTEGER,
    block_height INTEGER,
    included_at_ms INTEGER,
    sealed INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS posts_by_media ON posts (media);
CREATE INDEX IF NOT EXISTS posts_by_cover ON posts (cover);
CREATE INDEX IF NOT EXISTS posts_by_text ON posts (text_hash);
CREATE INDEX IF NOT EXISTS posts_by_root ON posts (root);
CREATE INDEX IF NOT EXISTS posts_by_author ON posts (author);

CREATE TABLE IF NOT EXISTS verifications (
    id INTEGER PRIMARY KEY,
    ts_ms INTEGER,
    content_hash BLOB,
    mime TEXT,
    size_bytes INTEGER,
    exact_matches INTEGER,
    similar_matches INTEGER
);

CREATE TABLE IF NOT EXISTS follows (
    follower TEXT NOT NULL,
    followee TEXT NOT NULL,
    active INTEGER NOT NULL,
    updated_ms INTEGER NOT NULL,
    PRIMARY KEY (follower, followee)
);
CREATE INDEX IF NOT EXISTS follows_by_followee ON follows (followee, active);

CREATE TABLE IF NOT EXISTS likes (
    post BLOB NOT NULL,
    account TEXT NOT NULL,
    active INTEGER NOT NULL,
    updated_ms INTEGER NOT NULL,
    PRIMARY KEY (post, account)
);

CREATE TABLE IF NOT EXISTS social_accounts (
    account TEXT PRIMARY KEY,
    social_key BLOB NOT NULL,
    username TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    bio TEXT NOT NULL DEFAULT '',
    avatar BLOB,
    private INTEGER NOT NULL DEFAULT 0,
    token_hash BLOB NOT NULL,
    updated_ms INTEGER NOT NULL,
    created_ms INTEGER NOT NULL,
    seal_key BLOB,
    face_commitment BLOB,
    profile_signature BLOB,
    details_envelope BLOB,
    details_epoch INTEGER
);
CREATE INDEX IF NOT EXISTS social_accounts_by_token ON social_accounts (token_hash);

CREATE TABLE IF NOT EXISTS post_hints (
    post BLOB NOT NULL,
    hash BLOB NOT NULL,
    PRIMARY KEY (post, hash)
);
CREATE INDEX IF NOT EXISTS post_hints_by_hash ON post_hints (hash);

CREATE TABLE IF NOT EXISTS sealed_envelopes (
    post BLOB PRIMARY KEY,
    circle TEXT NOT NULL,
    commitment BLOB NOT NULL,
    epoch INTEGER NOT NULL,
    bytes BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS sealed_envelopes_by_circle ON sealed_envelopes (circle);

CREATE TABLE IF NOT EXISTS sealed_media (
    owner TEXT NOT NULL,
    hash BLOB NOT NULL,
    mime TEXT NOT NULL,
    epoch INTEGER NOT NULL,
    bytes BLOB NOT NULL,
    uploaded_at_ms INTEGER,
    PRIMARY KEY (owner, hash)
);

CREATE TABLE IF NOT EXISTS circle_keys (
    owner TEXT NOT NULL,
    member TEXT NOT NULL,
    epoch INTEGER NOT NULL,
    wrapped BLOB NOT NULL,
    PRIMARY KEY (owner, member)
);
