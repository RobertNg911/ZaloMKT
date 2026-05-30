-- 004_scheduling_ops.sql
-- Add support for draft partial save (storing partial state as JSON in description)

-- The campaigns table already has scheduled_at, timezone, description columns from 001_initial.sql.
-- No schema changes needed — all required columns already exist.
-- This migration file serves as documentation and ensures the migration runner has a 004 entry.

-- Note: scheduled_at and timezone were added in initial schema.
-- description column stores:
--   - For composed campaigns: param_mapping JSON (existing behavior)
--   - For draft saves: partial form state JSON
SELECT 1;  -- No-op migration — schema already supports scheduling
