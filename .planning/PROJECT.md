# ZaloMKT

## What This Is

Internal web platform for bulk ZBS Template Message sending via Zalo Official Account. The marketing/CSKH team imports phone number lists from CSV/Excel, composes ZBS templates (transaction, customer care, promotion), schedules campaigns, and tracks delivery results through a dashboard — all without touching Zalo's admin interface directly.

## Core Value

Send ZBS template messages to a phone number list reliably, track which messages were delivered, and manage campaigns without manual per-message work.

## Requirements

### Validated

(None yet — ship to validate)

### Active

- [ ] Import phone numbers from CSV/Excel files with validation
- [ ] Manage ZBS templates (view, select, preview registered templates)
- [ ] Compose and send ZBS Template Messages via phone number (SDT)
- [ ] Schedule campaigns for future delivery with timezone control
- [ ] Track campaign quota usage against OA daily limits
- [ ] Dashboard with delivery rate, sent/failed/delivered counts
- [ ] Campaign list with status (draft, scheduled, sending, completed, failed)
- [ ] Zalo OA connection management (OAuth token, auto-refresh)
- [ ] Contact list management (deduplication, blacklist, history)
- [ ] Webhook receiver for delivery event tracking (user_received_message)

### Out of Scope

- Multi-OA management — single OA for internal use
- Auto-reply / chatbot — pure outbound campaign tool
- Zalo personal account automation — uses official OA API only
- Real-time chat — this is a bulk send tool
- Mobile app — web-only

## Context

Zalo Business Solutions recently (Jan 2026) consolidated ZNS and UID into ZBS Template Message, which is the single standard for business messaging on Zalo. Messages can be sent via phone number (SDT lookup) or UID (follower ID). For marketing/CSKH use cases, ZBS templates must be pre-registered and approved by Zalo.

The platform wraps the Zalo OA API v3.0 / ZBS API, handling OAuth token lifecycle, rate limits, delivery webhooks, and quota management.

## Constraints

- **Tech Stack**: Web application — TBD during research (likely Node.js/TypeScript or Python)
- **API**: Zalo OA API v3.0 + ZBS Template Message API
- **Scale**: <1,000 messages/day, single OA, internal users only
- **Auth**: Internal login (no public signup)
- **Security**: OA access tokens must be stored securely

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Internal tool, not SaaS | Small scale, single team, no multi-tenancy needed | — Pending |
| Web-based UI | Internal team needs visual campaign management | — Pending |
| ZBS Template Message only | Official API, compliant, no ban risk | — Pending |

---
*Last updated: 2026-05-28 after initialization*
