-- 001_initial.sql
-- Initial database schema for ZaloMKT
-- Creates all 9 tables with indexes and constraints

-- OAuth credentials for the single OA
CREATE TABLE IF NOT EXISTS oa_credentials (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    app_id          TEXT NOT NULL,
    access_token    TEXT NOT NULL,
    refresh_token   TEXT NOT NULL,
    expires_at      INTEGER NOT NULL,
    oa_id           TEXT,
    oa_name         TEXT,
    created_at      TEXT DEFAULT (datetime('now')),
    updated_at      TEXT DEFAULT (datetime('now'))
);

-- ZBS templates (synced from Zalo or entered manually)
CREATE TABLE IF NOT EXISTS templates (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    zalo_template_id TEXT NOT NULL,
    name            TEXT NOT NULL,
    tag             TEXT,
    template_type   TEXT,
    params          TEXT,
    preview_url     TEXT,
    status          TEXT DEFAULT 'active',
    is_uid_template INTEGER DEFAULT 0,
    created_at      TEXT DEFAULT (datetime('now')),
    UNIQUE(zalo_template_id)
);

-- Campaigns
CREATE TABLE IF NOT EXISTS campaigns (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    name            TEXT NOT NULL,
    description     TEXT,
    status          TEXT NOT NULL DEFAULT 'draft',
    template_id     INTEGER REFERENCES templates(id),
    scheduled_at    TEXT,
    timezone        TEXT DEFAULT 'Asia/Ho_Chi_Minh',
    started_at      TEXT,
    completed_at    TEXT,
    total_contacts  INTEGER DEFAULT 0,
    sent_count      INTEGER DEFAULT 0,
    delivered_count INTEGER DEFAULT 0,
    failed_count    INTEGER DEFAULT 0,
    quota_used      INTEGER DEFAULT 0,
    created_by      INTEGER REFERENCES users(id),
    created_at      TEXT DEFAULT (datetime('now')),
    updated_at      TEXT DEFAULT (datetime('now'))
);

-- Contacts (phone numbers + metadata)
CREATE TABLE IF NOT EXISTS contacts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    phone           TEXT NOT NULL,
    name            TEXT,
    custom_fields   TEXT,
    is_blacklisted  INTEGER DEFAULT 0,
    blacklist_reason TEXT,
    created_at      TEXT DEFAULT (datetime('now')),
    updated_at      TEXT DEFAULT (datetime('now')),
    UNIQUE(phone)
);

-- Junction: campaign ↔ contact + per-contact message status
CREATE TABLE IF NOT EXISTS campaign_contacts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id     INTEGER REFERENCES campaigns(id) NOT NULL,
    contact_id      INTEGER REFERENCES contacts(id) NOT NULL,
    template_data   TEXT,
    status          TEXT DEFAULT 'pending',
    error           TEXT,
    attempt_count   INTEGER DEFAULT 0,
    UNIQUE(campaign_id, contact_id)
);

-- Individual message records (one per API call)
CREATE TABLE IF NOT EXISTS messages (
    id              TEXT PRIMARY KEY,
    campaign_id     INTEGER REFERENCES campaigns(id),
    contact_id      INTEGER REFERENCES contacts(id),
    phone           TEXT NOT NULL,
    template_id     INTEGER REFERENCES templates(id),
    template_data   TEXT,
    msg_id          TEXT,
    status          TEXT NOT NULL DEFAULT 'queued',
    error_code      TEXT,
    error_message   TEXT,
    attempt_count   INTEGER DEFAULT 0,
    sent_at         TEXT,
    delivered_at    TEXT,
    quota_remaining INTEGER,
    tracking_id     TEXT,
    created_at      TEXT DEFAULT (datetime('now')),
    updated_at      TEXT DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_messages_status ON messages(status);
CREATE INDEX IF NOT EXISTS idx_messages_campaign ON messages(campaign_id);
CREATE INDEX IF NOT EXISTS idx_messages_msg_id ON messages(msg_id);

-- Raw webhook events (for debugging/audit)
CREATE TABLE IF NOT EXISTS webhook_events (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    event_name      TEXT NOT NULL,
    payload         TEXT NOT NULL,
    msg_id          TEXT,
    received_at     TEXT DEFAULT (datetime('now')),
    processed       INTEGER DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_webhook_msg_id ON webhook_events(msg_id);

-- Internal users
CREATE TABLE IF NOT EXISTS users (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    username        TEXT NOT NULL UNIQUE,
    password_hash   TEXT NOT NULL,
    role            TEXT DEFAULT 'admin',
    created_at      TEXT DEFAULT (datetime('now'))
);

-- Scheduler log (keep track of scheduled campaign executions)
CREATE TABLE IF NOT EXISTS scheduler_log (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id     INTEGER REFERENCES campaigns(id),
    action          TEXT,
    details         TEXT,
    created_at      TEXT DEFAULT (datetime('now'))
);
