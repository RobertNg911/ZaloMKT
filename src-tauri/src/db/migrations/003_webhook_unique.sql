-- 003_webhook_unique.sql
-- Add unique index on webhook_events(event_name, msg_id) for idempotent processing
-- Combined with INSERT OR IGNORE, prevents duplicate event processing

-- First, clean up any existing duplicates keeping the earliest rowid
DELETE FROM webhook_events WHERE id NOT IN (
    SELECT MIN(id) FROM webhook_events GROUP BY event_name, msg_id
);

-- Create unique index for idempotency enforcement
CREATE UNIQUE INDEX IF NOT EXISTS idx_webhook_events_unique 
ON webhook_events(event_name, msg_id);
