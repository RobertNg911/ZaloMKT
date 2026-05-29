-- Track sync timing for templates and other sync operations
CREATE TABLE IF NOT EXISTS sync_metadata (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT DEFAULT (datetime('now'))
);

INSERT OR IGNORE INTO sync_metadata (key, value) VALUES ('templates_last_synced_at', '1970-01-01T00:00:00Z');
