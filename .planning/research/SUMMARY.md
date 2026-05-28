# Project Research Summary

**Project:** ZaloMKT — Zalo OA Bulk Messaging Platform
**Domain:** Internal web platform for ZBS Template Message sending via Zalo Official Account
**Researched:** 2026-05-28
**Confidence:** HIGH

## Executive Summary

ZaloMKT is a single-tenant internal web tool for one marketing/CSKH team to send ZBS Template Messages via a single Zalo Official Account at <1K messages/day scale. The research confirms this is a well-understood domain with mature patterns. The recommended approach is a monolith with clear internal boundaries: a Fastify/TypeScript backend with SQLite (via better-sqlite3 + Drizzle ORM), a React 19 + Vite + shadcn/ui SPA frontend, and a cleanly isolated Zalo integration layer that encapsulates OAuth token lifecycle, rate limiting, and webhook handling. The tool replaces manual interaction with Zalo's admin interface by providing CSV/Excel import, template parameter mapping, queue-based bulk sending, delivery tracking via webhook, and campaign management — all behind an internal login.

The key risk is **Zalo API integration complexity dressed in simple APIs** — specifically OAuth token lifecycle (25h access token expiry with single-use refresh tokens), webhook MAC verification (non-standard concatenation-based HMAC), and Vietnamese phone number formatting. These are well-documented pitfalls with known mitigation patterns. The research identifies 13 critical-to-minor pitfalls, all with clear prevention strategies mapped to specific build phases. No fatal unknowns exist.

The recommended build order prioritizes the core send-validate-report loop: Foundation (DB + auth + OAuth) → Contact Import (CSV + validation) → Template Integration (fetch + map) → Send Engine (queue-based bulk send) → Webhook & Delivery Tracking → Dashboard & Monitoring → Scheduling & Operations. This order respects feature dependencies documented in FEATURES.md and aligns with the architectural component dependencies in ARCHITECTURE.md. Approximately 6-7 phases deliver a production-ready v1, with v2+ features deferred to a final polish phase.

## Key Findings

### Recommended Stack

The stack favors **simplicity and maintainability** over raw performance or scalability, appropriate for a single-server internal tool at <1K msg/day. Full rationale in [STACK.md](./STACK.md).

**Core technologies:**
- **Node.js 22 LTS + TypeScript 5.7+** (strict mode): Runtime — latest LTS provides stability through 2027; TypeScript non-negotiable for catching Zalo API payload integration errors
- **Fastify 5.x**: HTTP framework — 2-3x Express throughput, native TypeScript, schema validation via JSON Schema, mature plugin ecosystem (`@fastify/cors`, `@fastify/rate-limit`, `@fastify/swagger`). Express v5 is maintenance-mode; Hono's edge-runtime strengths are irrelevant here.
- **SQLite 3.x + better-sqlite3 11.x**: Database — zero-config, single-file backup, handles <1K msg/day trivially. Avoid PostgreSQL overhead (server process, Docker, connection pooling) at this scale.
- **Drizzle ORM 0.40+**: Data access — TypeScript-native schemas (no .prisma DSL), zero code generation, ~57KB vs Prisma's ~1.6MB. Best SQLite driver support among modern ORMs.
- **React 19 + Vite 6 + shadcn/ui + Tailwind CSS 4**: Frontend — shadcn/ui's copy-paste model means you own the code (no dependency lock-in), built on Radix UI primitives for accessibility. Vite is industry standard for React SPAs.
- **TanStack Query 5 + React Router 7**: Client state & routing — TanStack Query eliminates manual `useEffect` + `useState` data fetching boilerplate. React Router is sufficient for internal tool routing.
- **node-cron 4.x**: Scheduling — checks every minute for due campaigns. No Redis needed (BullMQ/Bull overkill at this scale).
- **pino 9.x**: Logging — Fastify's default logger; structured JSON output.
- **zod 3.x**: Validation — CSV column headers, phone numbers, template data before Zalo API calls.
- **pnpm + Biome + tsx + drizzle-kit**: Dev tooling — Biome replaces ESLint + Prettier as a single Rust-based tool (10x faster); tsx enables fast TypeScript execution without tsc compilation.

**What NOT to use:** Express.js (maintenance mode), Moment.js (deprecated), Redux Toolkit (overkill), JWT for internal auth (use sessions), Docker in dev (unnecessary with SQLite).

### Expected Features

Full details in [FEATURES.md](./FEATURES.md). Features are organized into three tiers by dependency analysis and user value.

**Must have (P1 — v1 launch):**
- CSV/Excel phone number import with format validation and dedup
- Phone number validation & normalization (Vietnamese formatting)
- ZBS template list viewer (fetched from Zalo API)
- Template parameter mapping (CSV columns to template_data fields)
- Immediate send to imported list (no scheduling)
- Campaign record with status tracking (draft→sending→completed→partial→failed)
- Basic dashboard (total sent/failed counts)
- Campaign history list with filterable statuses
- Quota display (remaining daily sends before launch)
- Error feedback on send failures (mapped Zalo error codes to human messages)
- OAuth token management (manual connect, token storage, manual refresh)
- Blacklist management (exclude specific numbers from all campaigns)

**Should have (P2 — add after v1 proves core loop):**
- Campaign scheduling with timezone control
- Draft campaigns (save and resume)
- Webhook receiver for delivery event tracking (`user_received_message`)
- Per-message delivery status tracking
- Resend failed messages (original parameter values preserved)
- Delivery report CSV export
- Campaign cloning (duplicate for recurring sends)
- OAuth auto-refresh (scheduled campaigns shouldn't fail from expired tokens)

**Defer (P3 — v2+):**
- Role-based access (admin vs viewer vs sender)
- Saved contact lists (reusable)
- Advanced dashboard (trends, delivery rate over time)
- Multiple ZBS App support
- SMS failover channel
- External API for programmatic campaign triggers

### Architecture Approach

Full details in [ARCHITECTURE.md](./ARCHITECTURE.md). The architecture follows a **layered monolith** pattern — a single deployment with clear internal boundaries. This is the standard pattern for bulk messaging tools at this scale and has well-documented implementations in comparable open-source projects.

**Major components:**
1. **Web Frontend (React SPA):** Campaign CRUD UI, contact import wizard, template selector with parameter mapping, dashboard with Recharts — talks to backend via REST/JSON
2. **Fastify API Gateway:** Route handlers with validation middleware — campaign, contact, template, auth, dashboard, and webhook routes
3. **Service Layer:** Business logic — Campaign Service (state machine), Message Orchestrator (queue-based sending), Contact Service (import, validate, dedup, blacklist), Quota Service
4. **Zalo Integration Layer (isolation facade):** OAuth Manager (token lifecycle, proactive refresh), ZBS API Client (rate-limited HTTP with retry + backoff), Webhook Verifier (MAC signature), Rate Limiter (token bucket)
5. **Scheduler:** node-cron running every minute — evaluates pending campaigns, triggers send execution via Message Orchestrator
6. **Data Layer:** SQLite via Drizzle ORM — tables for `oa_credentials`, `templates`, `campaigns`, `contacts`, `campaign_contacts`, `messages` (per-API-call records), `webhook_events`, `users`, `scheduler_log`

**Key patterns:**
- **Facade for Zalo** — all Zalo API complexity (auth, retry, rate limiting) encapsulated behind clean interfaces; rest of app never touches Zalo endpoints directly
- **Campaign State Machine** — strict transitions (draft→scheduled→sending→completed|partial|failed) prevents inconsistent states
- **Idempotent Webhook Processing** — MAC verification mandatory; raw event stored with dedup key; same event processed at most once
- **Batch-Then-Process Sending** — create per-message records first (crash recovery), then process via queue with concurrency control (5-10 parallel requests, respecting Zalo's ~10 req/s limit)
- **Proactive Token Refresh** — cron hourly + pre-send check; refresh when token expires within 30 minutes (not reactively on 401)

### Critical Pitfalls

Top 5 from [PITFALLS.md](./PITFALLS.md) — all HIGH confidence, all with known prevention strategies:

1. **Token Expiry Mid-Campaign (Critical):** 25h access tokens expire silently during long campaigns. Prevention: proactive refresh at 23h, pre-send check, token middleware with auto-refresh and concurrency locking.
2. **Refresh Token Expiration (Critical):** 3-month refresh tokens expire without monitoring — permanent auth loss requiring manual re-OAuth. Prevention: store issued-at timestamp, dashboard indicator, alerts at T-30/14/7 days.
3. **Daily Quota Exhaustion Mid-Campaign (Critical):** Zalo's daily quota (default 20K) shared across all tools using same OA; campaign fails silently after quota hits zero. Prevention: query remaining quota before every batch, auto-pause + resume next day, pre-flight check in compose UI.
4. **Webhook MAC Verification Wrong (High):** Non-standard signature format (`sha256(appId + data + timeStamp + OAsecretKey)`) — easy to implement incorrectly, causing all webhooks to be rejected or all events accepted without verification. Prevention: mandatory MAC middleware from day one, unit tests with known values, raw body processing (never re-stringify JSON).
5. **Quality Score Death Spiral (High):** Tag 3 promotional messages to stale lists trigger spam reports; >2% report rate drops quota tier; reduced quota amplifies future penalty rates. Prevention: phone list hygiene, quality score dashboard, pre-send warning if yesterday's report rate >0.1%, promote transactional (Tag 1/2) over promotional (Tag 3).

## Implications for Roadmap

Based on combined research from all four files — dependency chains from FEATURES.md, component ordering from ARCHITECTURE.md, and pitfall prevention timing from PITFALLS.md — the following phase structure is recommended:

### Phase 1: Foundation — DB Scaffold + Internal Auth + OAuth Connection
**Rationale:** Everything depends on the database. OAuth must precede any Zalo API call. Internal auth is a hard gate for all subsequent features.
**Delivers:** SQLite schema with all tables via Drizzle migrations; user login/logout (session-based); Zalo OA OAuth connection flow (app registration, token storage, manual refresh interface)
**Addresses FEATURES:** P1 — Zalo OA OAuth connection
**Avoids PITFALLS:** Pitfall 1 (token expiry), Pitfall 2 (refresh token expiry), Pitfall 13 (permission scopes)
**Stack used:** Fastify, Drizzle ORM, SQLite, better-sqlite3, session-based auth, zod
**Research flag:** **Needs research during Phase 1** — Zalo OAuth PKCE flow exact implementation; token encryption approach (AES-256-GCM with key from env)

### Phase 2: Contact Import — CSV/Excel Upload + Phone Validation + Dedup + Blacklist
**Rationale:** Data input must be ready before sending. Phone number normalization is a pre-send dependency shared by all campaign flows. No Zalo API calls needed — purely local DB operations.
**Delivers:** CSV/Excel file upload with preview; Vietnamese phone number normalization (`0xxx`/`+84xxx`/`84xxx` → standard format); duplicate detection within file + against DB; blacklist enforcement; contact list CRUD
**Addresses FEATURES:** P1 — CSV/Excel phone import, phone validation & dedup, blacklist management
**Avoids PITFALLS:** Pitfall 6 (phone format mismatch), Pitfall 7 (duplicate sending — import-level), Pitfall 8 (CSV encoding corruption)
**Stack used:** `@fastify/multipart`, `csv-parse`, `ExcelJS`, zod (validation), React + shadcn/ui (upload UI + preview table)
**Research flag:** **Skip research** — well-documented CSV/Excel patterns; standard UI patterns for file upload with preview

### Phase 3: Template Integration — Fetch Template List + Parameter Mapping + Preview
**Rationale:** Templates must be available before campaign compose. This phase requires OAuth from Phase 1 to call Zalo API. The template parameter schema drives the mapping UI design.
**Delivers:** Template list fetched from Zalo API (with tag, params, status display); template parameter mapping UI (CSV column → template param with drag/select); live template preview with sample data from first CSV row
**Addresses FEATURES:** P1 — template list viewer, template parameter mapping
**Avoids PITFALLS:** Pitfall 11 (template data validation — validate params before send)
**Stack used:** ZBS API Client (from Zalo layer), React + shadcn/ui form components, zod (template schema validation)
**Research flag:** **Needs light research** — Zalo API template list endpoint shape; template parameter schema format

### Phase 4: Send Engine — Campaign Compose + Queue-Based Sending + Status Tracking
**Rationale:** This is the core loop that delivers the tool's entire value. It depends on Phase 3 (templates) and Phase 2 (contacts). Must be built carefully to avoid rate limiting, quota exhaustion, and silent failures.
**Delivers:** Campaign compose form (name + template + contact list selection); pre-send quota check + cost estimate display; Message Orchestrator with `p-queue` (5 concurrent, 8 req/s cap); per-message status records (queued→sent→failed); campaign state machine transitions; Zalo error code mapping to human messages
**Addresses FEATURES:** P1 — single send, campaign record, quota display, error feedback, campaign history
**Avoids PITFALLS:** Pitfall 3 (quota exhaustion — pre-flight check + mid-batch check), Pitfall 7 (send-time dedup), Pitfall 10 (rate limiting — queued concurrency), Pitfall 11 (parameter validation before send)
**Stack used:** Message Orchestrator service, `p-queue` (concurrency control), ZBS API Client, Campaign Service, React campaign compose form
**Research flag:** **Needs research during Phase 4** — Zalo error code mapping (compile known codes from -201 to -250 range); rate limit discovery testing (actual Zalo API throughput)

### Phase 5: Webhook Receiver + Delivery Tracking
**Rationale:** Without webhook processing, the dashboard shows only "sent" counts, not "delivered." This phase must come before meaningful dashboard metrics. Requires HTTPS with stable URL (potentially a requirement for previous phases too if deploying externally).
**Delivers:** HTTPS webhook endpoint (`POST /api/webhooks/zalo/delivery`); MAC signature verification middleware; idempotent event processing (dedup by `msg_id` + `event_name`); message status update (sent→delivered with timestamp); raw event storage in `webhook_events` table for audit
**Addresses FEATURES:** P2 — delivery webhook receiver, per-message delivery status
**Avoids PITFALLS:** Pitfall 5 (MAC verification bypass), Pitfall 12 (webhook event loss — queue-based processing + idempotency)
**Stack used:** Fastify webhook route, MAC verification function, `webhook_events` table Drizzle queries
**Research flag:** **Needs research during Phase 5** — Zalo MAC verification algorithm exact spec (string concatenation order, timestamp format); webhook payload shape per event type; test webhook configuration in Zalo developer console

### Phase 6: Dashboard & Monitoring — Charts + Quota + Quality
**Rationale:** Requires accumulated data from Phases 4 (sent/failed counts) and 5 (delivered counts) to provide meaningful metrics. Separate from send engine to avoid coupling dashboard queries with send performance.
**Delivers:** Campaign list with status filters; sent/failed/delivered counts per campaign; delivery rate over time chart (Recharts); remaining quota display with consumption tracking; delivery report CSV export; campaign-level quality indicators
**Addresses FEATURES:** P1 (basic dashboard), P2 (delivery report export), P3 (advanced dashboard)
**Avoids PITFALLS:** Pitfall 4 (quality score death spiral — display report rate, warn before sending)
**Stack used:** Recharts, TanStack Query (dashboard polling), Campaign Service (aggregation queries)
**Research flag:** **Skip research** — standard dashboard patterns; Recharts documentation is comprehensive

### Phase 7: Scheduling & Campaign Operations — Time-Based Send + Draft + Clone + Resend
**Rationale:** Scheduling depends on the send engine from Phase 4. Draft, clone, and resend are campaign lifecycle features that extend Phase 4's capabilities. Timezone handling in scheduling is a known complexity.
**Delivers:** Campaign scheduling with timezone selector (default Asia/Ho_Chi_Minh); cron-based scheduler (every 1 min check for due campaigns); draft campaign save/resume; campaign cloning; resend failed messages (child campaign with failed-only recipients); OAuth auto-refresh (cron hourly)
**Addresses FEATURES:** P2 — campaign scheduling, draft campaigns, campaign cloning, resend failed, OAuth auto-refresh
**Avoids PITFALLS:** Pitfall 9 (timezone confusion — store UTC, display in TZ, explicit timezone in UI), Pitfall 1 (OAuth auto-refresh)
**Stack used:** `node-cron` (scheduler), `date-fns` (timezone handling), Campaign Service (state transitions), OAuth Manager (auto-refresh)
**Research flag:** **Skip research** — node-cron and date-fns are well-documented; scheduling patterns are standard

### Phase 8: v2+ Features — Multi-User + Advanced Contact Management
**Rationale:** These features are explicitly deferred per FEATURES.md. Add only after v1 proves the core loop and users validate the tool.
**Delivers:** Role-based access (admin/viewer/sender); saved reusable contact lists; advanced dashboard trends; potential multi-OA support (if needed)
**Addresses FEATURES:** P3 items
**Research flag:** **Needs research before implementation** — role-based access patterns for internal tools; multi-OA OAuth isolation design

### Phase Ordering Rationale

- **Phase 1 first** because DB and OAuth are hard dependencies for every Zalo API call and all data persistence. Without these, nothing else works.
- **Phase 2 before Phase 3/4** because contact import is the data input pipeline — templates and campaigns need contact data. Also, phone normalization (Phase 2) prevents the most common silent failure (Pitfall 6).
- **Phase 3 before Phase 4** because template schema must be known to compose a campaign. The parameter mapping UI (Phase 3) is the core of the campaign compose experience.
- **Phase 4 is the centerpiece** — the send engine. All prior phases feed data into it; all subsequent phases consume data from it. Build this with maximum care for reliability (queue-based, rate-limited, idempotent).
- **Phase 5 before Phase 6** because the dashboard needs delivery data from webhooks. Without Phase 5, the dashboard can only show sent counts (which is acceptable for a v0 but not v1).
- **Phase 6 before Phase 7** because the dashboard monitors what scheduling produces. Scheduling without monitoring is blind.
- **Phase 7 after sending is proven** because scheduling adds complexity (timezone, cron, persistence) on top of a working send engine.
- **Phase 8 is deferred** because the research explicitly recommends shipping the core loop first (FEATURES.md MVP definition, PITFALLS.md recovery strategies).

### Research Flags

Phases likely needing deeper research during planning:
- **Phase 1 (OAuth):** Zalo OAuth PKCE flow details, token storage encryption approach — MEDIUM risk, well-documented but implementation-specific
- **Phase 4 (Send Engine):** Zalo error code mapping, actual rate limit discovery testing — HIGH risk if wrong (silent failures), needs empirical testing against Zalo API
- **Phase 5 (Webhook):** MAC verification algorithm exact spec, webhook configuration in Zalo console — MEDIUM risk, non-standard format easy to get wrong

Phases with standard patterns (skip research-phase):
- **Phase 2 (Contact Import):** CSV/Excel parsing, phone validation — well-documented, established patterns
- **Phase 3 (Template Integration):** REST API fetch + form UI — standard patterns
- **Phase 6 (Dashboard):** Chart rendering, aggregation queries — standard dashboard patterns
- **Phase 7 (Scheduling):** Cron + timezone handling — well-documented libraries

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | Multiple independent sources agree on technology choices. Fastify vs Express/Hono comparisons from 2026 benchmarks. shadcn/ui dominance confirmed by multiple guides. SQLite vs PostgreSQL guidance from SchemaLens. Drizzle vs Prisma from multiple comparisons. |
| Features | HIGH | Feature prioritization derived from clear user value + implementation cost analysis. ZBS-specific details (template tags, quota tiers, limits) from official Zalo documentation (Zalo Solutions blog, Infobip guide, official PDF). Anti-features explicitly scoped out per PROJECT.md constraints. |
| Architecture | HIGH | Layered monolith with facade pattern is standard for this domain. Comparable WhatsApp campaign sender (PeretzNiro) confirms pattern validity. Zalo integration specifics from official API docs, n8n community node (bautran1911), and TypeScript SDK (warriorteam/redai-zalo-sdk). |
| Pitfalls | HIGH | Pitfalls derived from official Zalo documentation (deepwiki parsed docs, ZBS quality blog, CareSoft error codes), open-source implementations, and domain-experience sources. All 13 pitfalls have mapped prevention phases and verification strategies. |

**Overall confidence:** HIGH

### Gaps to Address

- **Rate limit values:** Zalo's exact per-second rate limits are not publicly documented. The research assumes ~10 req/s based on community consensus and Infobip docs. **Mitigation:** Implement configurable rate limiting (default 10 req/s) with ability to adjust during Phase 4 testing. Add monitoring to detect rate limit errors and auto-adjust.
- **MAC verification exact format:** Zalo webhook MAC spec (`appId + data + timeStamp + OAsecretKey`) comes from DeepWiki parsed docs (MEDIUM confidence). **Mitigation:** Build verification with unit tests using known values from Zalo docs; validate against actual webhook during Phase 5 with a test Zalo app.
- **Vietnamese phone number target format:** Zalo's accepted `phone` parameter format for ZBS API isn't explicitly documented. Community sources suggest `84xxxxxxxxx` (without `+`). **Mitigation:** Normalize to `84xxxxxxxxx` format; add a test-send feature in Phase 2 that verifies format against a known valid phone before bulk sending.
- **Error code completeness:** Zalo error code table is documented by CareSoft (MEDIUM confidence) and partially by official docs. **Mitigation:** Start with the known common codes (-201 to -250 range, -613 to -615 quota range, 1102 quota exceeded); log all unknown codes with full response body for mapping during testing.

## Sources

### Primary (HIGH confidence)
- **ZBS Template Message API v1 PDF** — Official Zalo developer PDF (stc-cms-developers.zdn.vn)
- **Zalo OA API documentation** — developers.zalo.me/docs/api/official-account-api (official)
- **Infobip Zalo message types guide** — infobip.com/docs/zalo/message-types (CPaaS provider with working integration)
- **Zalo Solutions quality score & quota blog** — zalo.solutions/blog (official Zalo Business Solutions)
- **Node.js 22 LTS** — nodejs.org (official releases)
- **better-sqlite3 npm** — npmjs.com/package/better-sqlite3 (package registry, prebuild binaries)
- **Drizzle ORM docs** — orm.drizzle.team (official documentation)
- **@tanstack/react-query v5** — npmjs.com/package/@tanstack/react-query (current: v5.100.14)

### Secondary (MEDIUM confidence)
- **DeepWiki Zalo Auth/Webhook docs** — deepwiki.com/doanhidm1/zalo-docs (parsed mirror of official docs, last indexed Aug 2025)
- **CareSoft Zalo error codes** — doc.caresoft.vn (community integration docs, corroborated against Zalo API behavior)
- **eTelecom Zalo API docs** — docs.etelecom.vn (partner docs corroborating API details)
- **warriorteam/redai-zalo-sdk** — npm registry (TypeScript SDK with OAuth, rate limiting, webhook types)
- **bautran1911/n8n-nodes-zalo-oa** — GitHub (open-source token management patterns verified against Zalo)
- **Logto OAuth provider explorer** — logto.io (Zalo OAuth v4 endpoints, endpoints verified against official)
- **CSV parsing research** — filefeed.io comparison (csv-parse recommended, v6 current)
- **Quota quality check guide** — zalo.solutions/blog (official blog, medium confidence as blog source)

### Tertiary (LOW confidence)
- **OMN1 ZBS overview** — omn1solution.com (partner blog, aligns with official docs but not authoritative)
- **n8n Zalo OA token workflow** — n8n.io (community resource, low authority)
- **SchemaLens SQLite vs PostgreSQL guide** — schemalens.tech (third-party blog, well-researched but not official)

---

*Research completed: 2026-05-28*
*Ready for roadmap: yes*
