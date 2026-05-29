# Phase 5 Plan 01: Webhook Delivery Tracking - User Setup

**Status:** Incomplete ⚠️

## External Service Configuration

### 1. Zalo OA Dashboard - Callback URL

The webhook server runs on your local machine. Zalo needs a publicly accessible URL to send webhook events. You need a tunnel or public VPS.

| Item | Value |
|------|-------|
| Local server URL | `http://localhost:9200/webhook` |
| Public URL | `https://{your-tunnel-url}/webhook` |
| Tunnel tool | ngrok, cloudflared, or similar |

**Steps:**

1. Install ngrok: `winget install ngrok` or download from https://ngrok.com
2. Start tunnel: `ngrok http 9200`
3. Copy the public ngrok URL (e.g., `https://abc123.ngrok.io`)
4. Go to Zalo OA Dashboard → Cấu hình → Callback URL
5. Set URL to `https://{ngrok-url}/webhook`

### 2. Environment Variables

| Variable | Source | Default | Notes |
|----------|--------|---------|-------|
| `ZALO_WEBHOOK_PORT` | Choose an available port | `9200` | Only set if 9200 conflicts with another service |
| `ZALO_SECRET_KEY` | Zalo OA Dashboard | (already set for OAuth) | Used for MAC signature verification; if already in `.env`, no action needed |

### 3. Verification

After configuration, send a test webhook from Zalo OA Dashboard:

1. Start the app (webhook server auto-starts with 2s delay)
2. Check logs for: `Webhook server listening on 127.0.0.1:9200 path /webhook`
3. From Zalo OA Dashboard, trigger a test webhook event
4. Verify events appear in the webhook_events table
5. Check that delivery events update message status and campaign delivered_count

## Tunnel Alternatives

| Tool | Install | Command |
|------|---------|---------|
| ngrok | `winget install ngrok` or https://ngrok.com | `ngrok http 9200` |
| cloudflared | `winget install cloudflare.cloudflared` | `cloudflared tunnel --url localhost:9200` |
| bore | `cargo install bore-cli` | `bore local 9200 --to bore.pub` |
