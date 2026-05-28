# Architecture Research

**Domain:** Zalo OA Bulk Messaging Platform (ZaloMKT)
**Researched:** 2026-05-28
**Confidence:** HIGH

## Standard Architecture

### System Overview

```
┌─────────────────────────────────────────────────────────────────────────┐
│                          Client Layer                                    │
│  ┌─────────────────────────────────────────────────────────────────┐    │
│  │              Web Frontend (React/Vue + Tailwind)                │    │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────────┐   │    │
│  │  │ Campaign │  │Dashboard │  │Contacts  │  │ Template     │   │    │
│  │  │ Manager  │  │ (Charts) │  │ Import   │  │ Selector     │   │    │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────────┘   │    │
│  └─────────────────────────────────────────────────────────────────┘    │
│                                    ↓ HTTP/REST                          │
├─────────────────────────────────────────────────────────────────────────┤
│                         API Gateway Layer                               │
│  ┌─────────────────────────────────────────────────────────────────┐    │
│  │        Express/Fastify Backend (TypeScript)                     │    │
│  │  ┌───────────┐ ┌──────────┐ ┌───────────┐ ┌────────────────┐  │    │
│  │  │ Auth      │ │Campaign  │ │ Contact   │ │ Scheduler      │  │    │
│  │  │ Middleware │ │ Router   │ │ Router    │ │ (Cron Jobs)    │  │    │
│  │  └───────────┘ └──────────┘ └───────────┘ └────────────────┘  │    │
│  └─────────────────────────────────────────────────────────────────┘    │
│                                    ↓                                    │
├─────────────────────────────────────────────────────────────────────────┤
│                         Service Layer                                   │
│  ┌─────────────────────────────────────────────────────────────────┐    │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │    │
│  │  │ Campaign     │  │ Message      │  │ Contact Service      │  │    │
│  │  │ Service      │  │ Orchestrator │  │ (Import, Validate,   │  │    │
│  │  │              │  │ (Queue-based │  │  Dedup, Blacklist)   │  │    │
│  │  └──────────────┘  │  sending)    │  └──────────────────────┘  │    │
│  │                     └──────────────┘                            │    │
│  └─────────────────────────────────────────────────────────────────┘    │
│                                    ↓                                    │
├─────────────────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────────────────┐    │
│  │                  Zalo Integration Layer                          │    │
│  │  ┌────────────────┐ ┌──────────────┐ ┌────────────────────┐    │    │
│  │  │ OAuth Manager  │ │ ZBS API      │ │ Webhook Receiver   │    │    │
│  │  │ (Token Life-   │ │ Client       │ │ (Delivery Events,  │    │    │
│  │  │  cycle, Auto-  │ │ (Rate Limiter│ │  User Interactions)│    │    │
│  │  │  Refresh)       │ │  + Retry)    │ │                    │    │    │
│  │  └────────────────┘ └──────────────┘ └────────────────────┘    │    │
│  └─────────────────────────────────────────────────────────────────┘    │
│                                    ↓ HTTPS                              │
├─────────────────────────────────────────────────────────────────────────┤
│  ┌──────────────────────────────┐    ┌──────────────────────────────┐   │
│  │     Zalo OA API (v3.0)       │    │  ZBS/ZNS API                │   │
│  │  • openapi.zalo.me           │    │  • business.openapi.zalo.me │   │
│  │  • UID-based sending         │    │  • Phone-based (SDT)        │   │
│  │  • OA management             │    │    ZBS Template sending     │   │
│  └──────────────────────────────┘    └──────────────────────────────┘   │
├─────────────────────────────────────────────────────────────────────────┤
│                           Data Layer                                    │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌───────────┐  │
│  │ PostgreSQL   │  │ SQLite (dev) │  │ Redis (opt.) │  │ File      │  │
│  │ (Production) │  │              │  │ (Queue+Cache)│  │ Storage   │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │ (CSV)     │  │
│                                                        └───────────┘  │
└─────────────────────────────────────────────────────────────────────────┘
```

### Component Responsibilities

| Component | Responsibility | Typical Implementation |
|-----------|---------------|------------------------|
| **Web Frontend** | Campaign CRUD UI, contact import, dashboard, template selection | React 19 / Vue 3 + Tailwind CSS + Chart.js/Recharts |
| **Campaign Router** | REST endpoints for campaign lifecycle | Express/Fastify router, validation middleware |
| **Contact Router** | Contact import (CSV/Excel), validation, dedup | Multer for file upload, papaparse/xlsx parsing |
| **Campaign Service** | Campaign lifecycle logic, state machine (draft→scheduled→sending→completed→failed) | TypeScript service layer, Prisma/Drizzle ORM |
| **Message Orchestrator** | Bulk send coordination: batch creation, queue dispatch, per-message status tracking | Queue-based (in-process or Redis Bull) with parallel send workers |
| **OAuth Manager** | Zalo OA token lifecycle: acquire, refresh (25h), store securely | Cron job (node-cron) for proactive refresh, encrypted DB storage |
| **ZBS API Client** | HTTP client to Zalo APIs with rate limiting (10 req/s) and retry with exponential backoff | axios/undici with retry plugin, rate-limiter-flexible |
| **Webhook Receiver** | Receive POST from Zalo for delivery events, verify MAC signature, update message status | Express route with MAC validation, insert into webhook_events + update messages |
| **Scheduler** | Evaluate pending scheduled campaigns, trigger send at designated time | node-cron / bullmq schedule, checks every minute for due campaigns |
| **Contact Service** | Import validation, deduplication by phone, blacklist enforcement, history tracking | Drizzle/Prisma queries, in-memory dedup set |
| **Auth Middleware** | Internal auth (session/JWT), protects all routes | express-session / passport.js, simple user table |

## Recommended Project Structure

```
zalomkt/
├── src/
│   ├── frontend/                 # Vite + React/Vue SPA
│   │   ├── pages/
│   │   │   ├── CampaignList.tsx
│   │   │   ├── CampaignDetail.tsx
│   │   │   ├── CampaignNew.tsx
│   │   │   ├── ContactsImport.tsx
│   │   │   ├── Templates.tsx
│   │   │   └── Dashboard.tsx
│   │   ├── components/           # Shared UI components
│   │   ├── hooks/                # React hooks (useCampaigns, etc.)
│   │   └── lib/                  # API client, utils
│   │
│   ├── backend/                  # Express/Fastify API
│   │   ├── routes/
│   │   │   ├── campaigns.ts
│   │   │   ├── contacts.ts
│   │   │   ├── templates.ts
│   │   │   ├── auth.ts
│   │   │   ├── dashboard.ts
│   │   │   └── webhook.ts       # Zalo webhook receiver
│   │   ├── services/
│   │   │   ├── campaign.service.ts
│   │   │   ├── message-orchestrator.service.ts
│   │   │   ├── contact.service.ts
│   │   │   └── quota.service.ts
│   │   ├── zalo/                # Zalo Integration Layer
│   │   │   ├── oauth-manager.ts
│   │   │   ├── zbs-api-client.ts
│   │   │   ├── webhook-verifier.ts
│   │   │   ├── rate-limiter.ts
│   │   │   └── retry-strategy.ts
│   │   ├── scheduler/
│   │   │   ├── scheduler.ts     # Cron-based campaign dispatcher
│   │   │   └── jobs.ts          # Job definitions
│   │   ├── middleware/
│   │   │   ├── auth.ts
│   │   │   └── error-handler.ts
│   │   ├── db/
│   │   │   ├── schema/          # Drizzle/Prisma schema files
│   │   │   └── migrations/
│   │   └── app.ts               # Server entry point
│   │
│   └── shared/                   # Types shared between FE/BE
│       ├── types/
│       │   ├── campaign.ts
│       │   ├── message.ts
│       │   ├── contact.ts
│       │   └── zalo.ts          # Zalo API types
│       └── constants/
│           ├── campaign-status.ts
│           └── error-codes.ts
│
├── .env.example                  # ZALO_APP_ID, ZALO_SECRET_KEY, etc.
├── seed.ts                       # Seed initial templates/credentials
└── docker-compose.yml            # PostgreSQL + app containers
```

### Structure Rationale

- **`src/frontend/`:** Isolated SPA directory — can be built independently with Vite, served as static assets from the backend in production. Separating from backend prevents coupling and keeps dev tooling clean (Vite dev server proxies to backend).
- **`src/backend/zalo/`:** The Zalo integration layer is deliberately isolated. Zalo API quirks (token refresh, retry codes, MAC verification) are complex and should not leak into generic service code. This layer exposes a clean interface (`sendMessage(phone, templateId, data)` → `{ msgId, quota }`) that the rest of the app consumes without understanding Zalo internals.
- **`src/backend/services/`:** Business logic layer. Services orchestrate across Zalo layer (for sending) and DB (for persistence). Services do NOT call the Zalo API directly — they go through `zalo/` modules.
- **`src/backend/scheduler/`:** Separated because scheduling logic (cron evaluation, batch dispatch) is cross-cutting: it calls Campaign Service (to get pending campaigns) and Message Orchestrator (to execute sends). Keeping it separate prevents circular dependencies.
- **`src/shared/`:** Shared types prevent drift between frontend and backend. Especially important for campaign status enums and Zalo API response shapes.

## Architectural Patterns

### Pattern 1: Layered Integration with Facade (Zalo Integration Layer)

**What:** The `zalo/` directory exposes a thin facade (`ZaloService` or individual managers) that encapsulates all Zalo-specific complexity. The rest of the application never touches Zalo API endpoints, headers, or token logic directly.

**When to use:** Essential for any third-party API integration where auth, retry, rate limiting, and error handling are non-trivial. Zalo OA API requires this because of the 25h token expiry, specific error codes (-124, 3, -216, -220 for token issues), and rate limits.

**Trade-offs:** Adds an abstraction layer; slightly more code upfront. But when Zalo changes API versions (as they did with ZBS consolidation Jan 2026), you only change code in one place.

**Example:**
```typescript
// zalo/zbs-api-client.ts — External modules only call this
class ZbsApiClient {
  constructor(
    private httpClient: HttpClient,
    private tokenProvider: TokenProvider
  ) {}

  async sendTemplate(params: {
    phone: string;
    templateId: string;
    templateData: Record<string, string>;
    trackingId: string;
  }): Promise<SendResult> {
    const token = await this.tokenProvider.getAccessToken();
    // Rate limiting happens inside httpClient
    return this.httpClient.post(
      'https://business.openapi.zalo.me/message/template',
      {
        phone: params.phone,
        template_id: params.templateId,
        template_data: params.templateData,
        tracking_id: params.trackingId,
      },
      { headers: { access_token: token } }
    );
  }
}
```

### Pattern 2: Campaign State Machine

**What:** A campaign progresses through a strict set of states: `draft` → `scheduled` (or `scheduled`→`sending`) → `sending` → `completed` / `failed` / `partial`. State transitions are explicit and logged.

**When to use:** Campaign management systems always need a state machine. Without it, campaigns can get stuck in inconsistent states (e.g., "sending" forever if the process crashes mid-way).

**Trade-offs:** More code than a simple status ENUM. But prevents bugs where a campaign in "draft" accidentally gets picked up by the scheduler, or a "completed" campaign gets re-sent.

**Example:**
```typescript
// campaign-status.ts
const CAMPAIGN_TRANSITIONS = {
  draft: ['scheduled', 'archived'],
  scheduled: ['sending', 'draft'],   // can un-schedule
  sending: ['completed', 'failed', 'partial'],
  completed: ['archived'],
  partial: ['archived'],
  failed: ['draft', 'archived'],     // retry from failed
} as const;

function transitionCampaign(from: CampaignStatus, to: CampaignStatus): boolean {
  return CAMPAIGN_TRANSITIONS[from]?.includes(to) ?? false;
}
```

### Pattern 3: Webhook → Update + Log (Idempotent)

**What:** The webhook receiver validates the Zalo MAC signature, then processes events by updating the `messages` table (status, delivered_at) and logging the raw event. Processing must be idempotent — same webhook delivered twice should not double-count.

**When to use:** Zalo retries webhooks up to 10 times with exponential backoff. The receiver must handle duplicates gracefully. The MAC signature proves the event came from Zalo.

**Trade-offs:** Requires a `webhook_events` table for raw event storage (for debugging/audit). The 5-second response window means heavy processing (e.g., campaign completion checks) should be queued, not done inline.

**Example:**
```typescript
// routes/webhook.ts
router.post('/api/zalo/webhook', async (req, res) => {
  // 1. Verify MAC signature (always first)
  const signature = req.headers['x-zevent-signature'];
  if (!verifyMacSignature(signature, req.body, process.env.ZALO_SECRET_KEY!)) {
    return res.status(401).send('Invalid signature');
  }

  // 2. Log raw event (idempotent insert by msg_id + event_name)
  await db.insert(webhookEvents).values({
    eventName: req.body.event_name,
    payload: req.body,
    receivedAt: new Date(),
  }).onConflictDoNothing();

  // 3. Update message status if delivery event
  if (req.body.event_name === 'user_received_message') {
    const { msg_id } = req.body.message;
    await db.update(messages)
      .set({ deliveryStatus: 'delivered', deliveredAt: new Date() })
      .where(eq(messages.msgId, msg_id));
  }

  // 4. Respond 200 immediately — Zalo requires this within 5 seconds
  res.status(200).send('ok');
});
```

### Pattern 4: Batch-Then-Process (Message Sending)

**What:** When a campaign is triggered (immediately or via scheduler), the Message Orchestrator:
1. Creates individual `message` records for every contact (with status = `queued`)
2. Processes them through a queue with concurrency control
3. Updates each message record as it's sent to Zalo
4. Checks campaign completion after all messages processed

**When to use:** At <1K messages/day, a simple in-process queue with `p-queue` is sufficient. No need for Redis/Bull. The "create records first" approach ensures no messages are lost if the process crashes mid-way — you can resume from where you left off.

**Trade-offs:** Creates many DB rows upfront (1 per contact per campaign). At 1K/day, this is ~30K rows/month — trivial for PostgreSQL. The advantage is crash recovery and per-message tracking.

**Example:**
```typescript
// services/message-orchestrator.service.ts
async function executeCampaign(campaignId: string): Promise<void> {
  const campaign = await campaignService.getById(campaignId);
  const contacts = await contactService.getByCampaignId(campaignId);

  // 1. Create message records (all queued)
  const messageRecords = contacts.map(c => ({
    campaignId,
    contactId: c.id,
    phone: c.phone,
    templateId: campaign.templateId,
    templateData: buildTemplateData(c, campaign),
    status: 'queued',
  }));
  await db.insert(messages).values(messageRecords);

  // 2. Process with concurrency limit (respect Zalo rate limit: 10 req/s)
  const queue = new PQueue({ concurrency: 5, interval: 1000, intervalCap: 8 });
  const messageIds = messageRecords.map(m => m.id);

  await queue.addAll(
    messageIds.map(id => async () => {
      const msg = await db.select().from(messages).where(eq(messages.id, id)).then(r => r[0]);
      try {
        const result = await zaloClient.sendTemplate({
          phone: msg.phone,
          templateId: msg.templateId,
          templateData: msg.templateData,
          trackingId: id,
        });
        await db.update(messages).set({
          status: 'sent',
          msgId: result.msgId,
          sentAt: new Date(),
          quotaRemaining: result.quota.remainingQuota,
        }).where(eq(messages.id, id));
      } catch (err) {
        await db.update(messages).set({
          status: 'failed',
          error: err.message,
          attemptCount: sql`attempt_count + 1`,
        }).where(eq(messages.id, id));
        if (isRetryableError(err)) {
          // Re-insert to queue with delay
          queue.add(() => sendSingleMessage(id), { delay: 5000 });
        }
      }
    })
  );

  // 3. Update campaign status
  await campaignService.updateCompletionStatus(campaignId);
}
```

### Pattern 5: Token Lifecycle Management with Proactive Refresh

**What:** A dedicated OAuth manager stores Zalo credentials securely (encrypted in DB), monitors expiry, and proactively refreshes the access token before it expires. A cron job runs every hour to check and refresh if needed.

**When to use:** Required because Zalo access tokens expire after 25 hours and the refresh token is single-use. If the token expires, all API calls fail until manually refreshed. At <1K/day scale, there may be hours of inactivity — without proactive refresh, the first campaign of the day would fail.

**Trade-offs:** Requires storing tokens in the database (encrypt at rest). The refresh token rotates every time you use it, so you must persist the new one immediately.

**Example:**
```typescript
// zalo/oauth-manager.ts
class OAuthManager {
  async getAccessToken(): Promise<string> {
    const creds = await this.getCredentials();

    // Refresh if expiring within 30 minutes
    if (creds.expiresAt.getTime() - Date.now() < 30 * 60 * 1000) {
      return this.refreshToken(creds);
    }
    return creds.accessToken;
  }

  private async refreshToken(creds: OaCredentials): Promise<string> {
    const response = await axios.post('https://oauth.zaloapp.com/v4/oa/access_token', {
      app_id: process.env.ZALO_APP_ID,
      grant_type: 'refresh_token',
      refresh_token: creds.refreshToken,
      secret_key: process.env.ZALO_SECRET_KEY,
    });

    // Persist both new tokens atomically
    await this.updateCredentials({
      accessToken: response.data.access_token,
      refreshToken: response.data.refresh_token,  // <-- new refresh token!
      expiresAt: new Date(Date.now() + 25 * 60 * 60 * 1000),
    });

    return response.data.access_token;
  }
}

// Scheduled job: refresh every hour
cron.schedule('0 * * * *', async () => {
  await oauthManager.proactiveRefreshIfNeeded();
});
```

## Data Flow

### Campaign Send Flow

```
User clicks "Send" or time trigger fires
    │
    ▼
[Campaign Service] → Validates campaign state (must be draft/scheduled)
    │                        Validates template data matches template params
    │                        Validates contacts exist and are not blacklisted
    ▼
[Campaign update] → status = 'sending'
    │
    ▼
[Message Orchestrator]
    │  1. Create message records (status=queued) for each contact
    │  2. Process queue with concurrency limit
    │     For each message:
    │       ├── [ZBS API Client] → sendTemplate(phone, templateId, data)
    │       │     ↓ (if 200 with msg_id)
    │       │   ← Update message: status=sent, msg_id, sent_time, quota
    │       │
    │       └── [ZBS API Client] → on error:
    │             ├── Token error (-124, 3) → trigger refresh → retry
    │             ├── Rate limit (429)       → backoff → retry
    │             ├── Insufficient quota     → fail campaign with warning
    │             └── Other                  → mark failed, log error
    │
    ▼
[Webhook Receiver] (async, minutes/hours later)
    │  Zalo sends POST → user_received_message
    │  Verify MAC → update message: status=delivered, deliveredAt
    │
    ▼
[Campaign Service] → After all messages processed:
                      If all delivered → status = 'completed'
                      If partial       → status = 'partial'
                      If all failed    → status = 'failed'
```

### Contact Import Flow

```
User uploads CSV/Excel file
    │
    ▼
[Contact Router] → Parse file (papaparse/xlsx)
    │               Validate headers (must contain 'phone' or 'sdt')
    │               Validate phone format (Vietnamese: 84XXXXXXXXX)
    │
    ▼
[Contact Service] → 1. Validate each row (phone format, required fields)
    │                2. Deduplicate against existing contacts table (by phone)
    │                3. Check blacklist — skip blacklisted numbers
    │                4. Bulk insert new contacts
    │                5. Create campaign_contact links for specified campaign
    │
    ▼
Response: { total: 1500, valid: 1482, duplicates: 15, blacklisted: 3, errors: [] }
```

### Token Refresh Flow

```
[Cron: every hour]
    │
    ▼
[OAuth Manager] → Query credentials from DB
    │
    ├── expiresAt > now + 30min → do nothing (token still fresh)
    │
    └── expiresAt <= now + 30min → refresh:
          POST https://oauth.zaloapp.com/v4/oa/access_token
              { app_id, grant_type: 'refresh_token', refresh_token, secret_key }
              ↓
          Store new access_token + new refresh_token + new expires_at
              (encrypt tokens before storing)
```

## Database Schema Recommendations

### Core Tables

```sql
-- OAuth credentials for the single OA
CREATE TABLE oa_credentials (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,  -- or SERIAL in PG
    app_id        TEXT NOT NULL,                      -- Zalo App ID
    access_token  TEXT NOT NULL,                      -- Encrypted at rest
    refresh_token TEXT NOT NULL,                      -- Encrypted at rest
    expires_at    INTEGER NOT NULL,                   -- Unix timestamp
    oa_id         TEXT,                               -- Zalo OA ID
    created_at    TEXT DEFAULT (datetime('now')),
    updated_at    TEXT DEFAULT (datetime('now'))
);

-- ZBS templates (synced from Zalo or entered manually)
CREATE TABLE templates (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    zalo_template_id TEXT NOT NULL,                   -- Zalo's template ID
    name            TEXT NOT NULL,                    -- Human-readable name
    tag             TEXT,                             -- TRANSACTION / CUSTOMER_CARE / PROMOTION
    template_type   TEXT,                             -- TEXT, IMAGE_TEXT, etc.
    params          TEXT,                             -- JSON array of param names
    preview_url     TEXT,
    status          TEXT DEFAULT 'active',            -- active, inactive, pending
    is_uid_template INTEGER DEFAULT 0,                -- 0 = phone-based, 1 = UID-based
    created_at      TEXT DEFAULT (datetime('now')),
    UNIQUE(zalo_template_id)
);

-- Campaigns
CREATE TABLE campaigns (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    name            TEXT NOT NULL,
    description     TEXT,
    status          TEXT NOT NULL DEFAULT 'draft',    -- draft|scheduled|sending|completed|partial|failed|archived
    template_id     INTEGER REFERENCES templates(id),
    scheduled_at    TEXT,                             -- NULL = send immediately
    timezone        TEXT DEFAULT 'Asia/Ho_Chi_Minh',  -- For scheduled sends
    started_at      TEXT,                             -- When sending began
    completed_at    TEXT,                             -- When all messages processed
    total_contacts  INTEGER DEFAULT 0,
    sent_count      INTEGER DEFAULT 0,
    delivered_count INTEGER DEFAULT 0,
    failed_count    INTEGER DEFAULT 0,
    quota_used      INTEGER DEFAULT 0,
    created_by      TEXT,                             -- Internal user
    created_at      TEXT DEFAULT (datetime('now')),
    updated_at      TEXT DEFAULT (datetime('now'))
);

-- Contacts (phone numbers + metadata)
CREATE TABLE contacts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    phone           TEXT NOT NULL,                    -- Vietnamese format: 849XXXXXXXX
    name            TEXT,
    custom_fields   TEXT,                             -- JSON for extra CSV columns
    is_blacklisted  INTEGER DEFAULT 0,
    blacklist_reason TEXT,
    created_at      TEXT DEFAULT (datetime('now')),
    updated_at      TEXT DEFAULT (datetime('now')),
    UNIQUE(phone)
);

-- Junction: campaign ↔ contact + per-contact message status
CREATE TABLE campaign_contacts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id     INTEGER REFERENCES campaigns(id) NOT NULL,
    contact_id      INTEGER REFERENCES contacts(id) NOT NULL,
    template_data   TEXT,                             -- JSON: resolved template params for this contact
    status          TEXT DEFAULT 'pending',           -- pending|queued|sent|delivered|failed
    error           TEXT,                             -- Error message if failed
    attempt_count   INTEGER DEFAULT 0,
    UNIQUE(campaign_id, contact_id)
);

-- Individual message records (one per API call)
CREATE TABLE messages (
    id              TEXT PRIMARY KEY,                 -- UUID v4
    campaign_id     INTEGER REFERENCES campaigns(id),
    contact_id      INTEGER REFERENCES contacts(id),
    phone           TEXT NOT NULL,
    template_id     INTEGER REFERENCES templates(id),
    template_data   TEXT,                             -- JSON: actual params sent
    msg_id          TEXT,                             -- Zalo's msg_id (populated after send)
    status          TEXT NOT NULL DEFAULT 'queued',   -- queued|sent|delivered|failed
    error_code      TEXT,
    error_message   TEXT,
    attempt_count   INTEGER DEFAULT 0,
    sent_at         TEXT,
    delivered_at    TEXT,
    quota_remaining INTEGER,                          -- From Zalo API response
    tracking_id     TEXT,                             -- Our own tracking ID
    created_at      TEXT DEFAULT (datetime('now')),
    updated_at      TEXT DEFAULT (datetime('now'))
);
CREATE INDEX idx_messages_status ON messages(status);
CREATE INDEX idx_messages_campaign ON messages(campaign_id);
CREATE INDEX idx_messages_msg_id ON messages(msg_id);

-- Raw webhook events (for debugging/audit)
CREATE TABLE webhook_events (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    event_name      TEXT NOT NULL,
    payload         TEXT NOT NULL,                    -- Raw JSON from Zalo
    msg_id          TEXT,                             -- Extracted for indexing
    received_at     TEXT DEFAULT (datetime('now')),
    processed       INTEGER DEFAULT 0
);
CREATE INDEX idx_webhook_msg_id ON webhook_events(msg_id);

-- Internal users
CREATE TABLE users (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    username        TEXT NOT NULL UNIQUE,
    password_hash   TEXT NOT NULL,
    role            TEXT DEFAULT 'admin',
    created_at      TEXT DEFAULT (datetime('now'))
);

-- Scheduler log (keep track of scheduled campaign executions)
CREATE TABLE scheduler_log (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id     INTEGER REFERENCES campaigns(id),
    action          TEXT,                             -- scheduled_triggered|send_started|send_completed
    details         TEXT,
    created_at      TEXT DEFAULT (datetime('now'))
);
```

### Entity Relationship Summary

```
oa_credentials (1) ─────────────  single OA for this app
      │
templates (M) ────────────────  ZBS templates pre-approved by Zalo
      │
campaigns (M) ──── template ───  each campaign uses one template
      │
campaign_contacts (M) ──── junction: campaign + contact
      ├── campaign ───────────  links to campaign
      └── contact ────────────  links to contact
      │
messages (M) ──── per-API-call record
      ├── campaign ───────────  which campaign
      ├── contact ────────────  which recipient
      └── msg_id ─────────────  Zalo's ID for webhook matching
      │
webhook_events (M) ──── raw events
      └── msg_id ─────────────  indexed for lookup
```

## Scaling Considerations

| Scale | Architecture Adjustments |
|-------|--------------------------|
| **0–1K msgs/day (current)** | Monolith is perfect. SQLite (dev) / PostgreSQL (prod). In-process queue (`p-queue`). No Redis. One webhook receiver route. OAuth manager with simple file or DB storage. |
| **1K–50K msgs/day** | Add Redis for Bull/BullMQ queue (persistence across restarts). Add dedicated rate-limiter. Webhook receiver may need its own process to avoid blocking API responses under load. Consider read-replica for dashboard queries. |
| **50K–500K msgs/day** | Split webhook receiver into separate service (to handle Zalo's 5s window at volume). Add message queue workers as separate processes. Implement proper rate limiting per second + per day. Consider multi-OA support. |
| **500K+ msgs/day** | Full microservices split: campaign service, send service, webhook service, analytics service. Kafka/RabbitMQ for event streaming. Read replicas + caching layer. Horizontal scaling on send workers. |

### Scaling Priorities

1. **First bottleneck:** OAuth token expiry. If the token expires, ALL sends fail. Mitigation: proactive token refresh via cron, with a health check endpoint that alerts if refresh fails.
2. **Second bottleneck:** Rate limiting against Zalo API (~10 req/s). At 1K messages at 8 req/s, a campaign takes ~2 minutes. Still fine. If campaigns grow, add proper token-bucket rate limiting with queue delay.

## Anti-Patterns

### Anti-Pattern 1: Sending Messages One-by-One with `await` in a Loop

**What people do:**
```typescript
// BAD: sequential sends, slow as molasses
for (const contact of contacts) {
  await zaloClient.sendTemplate({ ... });
}
```

**Why it's wrong:** At ~300ms per API call (Zalo RTT), 1,000 contacts = 5 minutes of sequential waiting. Breeds timeout issues, poor UX, and the sending process is tied to the HTTP request lifecycle.

**Do this instead:** Use the batch-then-process pattern. The HTTP request that triggers a campaign should return immediately after kicking off the queue. The queue processes messages concurrently within rate limits. The frontend polls for status updates.

### Anti-Pattern 2: Storing Zalo Tokens in Plain Text

**What people do:** Putting `ZALO_ACCESS_TOKEN` in `.env` as a static value, checked into git.

**Why it's wrong:** Access tokens are valid for 25 hours and grant full API access to the OA. If committed to git, they leak. They also expire, so static tokens break every 25 hours and require manual rotation.

**Do this instead:** Store tokens in the database, encrypted at rest (using `crypto.createCipheriv` with an app-level encryption key from env vars). Implement automatic refresh. Never commit tokens or put them in env files permanently — use the OAuth flow to generate them on first run.

### Anti-Pattern 3: Processing Webhooks Inline Without Idempotency

**What people do:** On receiving a webhook, immediately update campaign status or send downstream notifications without checking for duplicates.

**Why it's wrong:** Zalo retries webhooks up to 10 times. If your processing is not idempotent, you'll double-count deliveries, send duplicate notifications, or corrupt campaign status.

**Do this instead:** Use the webhook payload's `msg_id` + `event_name` as a unique constraint. Insert the raw event first (`ON CONFLICT DO NOTHING`). Only process updates if the insert succeeded (meaning this is the first time seeing this event).

### Anti-Pattern 4: Building Your Own Template Engine

**What people do:** Building a UI template builder that lets users compose ZBS templates with arbitrary fields, then wondering why Zalo rejects them.

**Why it's wrong:** ZBS templates must be pre-registered and approved by Zalo. The template structure (params, CTAs, image) is fixed at registration time. You cannot create new templates ad-hoc through the API — you can only fill in the registered params.

**Do this instead:** The platform fetches approved templates from Zalo (or they're entered manually once). The UI lets users select a template and fill in its specific params (e.g., `customer_name`, `order_code`). Never try to create templates on-the-fly via API — that's a Zalo Business Solutions Account function.

### Anti-Pattern 5: Ignoring the Quota in API Responses

**What people do:** Sending messages without tracking the `remainingQuota` from Zalo API responses.

**Why it's wrong:** Each successful API call returns `quota.remainingQuota`. If you ignore it and keep sending past zero, Zalo will reject messages with error code 1102 (insufficient quota). You won't know why until you check error logs.

**Do this instead:** Track the remaining quota in the `oa_credentials` table. When it drops to zero, pause the sending queue, update the campaign status to `partial`, and alert the user. Resume after the daily quota resets, or after the user tops up their ZBS account.

## Integration Points

### External Services

| Service | Integration Pattern | Notes |
|---------|---------------------|-------|
| **Zalo OA OAuth** | REST API — `POST oauth.zaloapp.com/v4/oa/access_token` | Token lives 25h. Refresh token single-use. Store encrypted. |
| **ZBS Template Send (Phone)** | REST API — `POST business.openapi.zalo.me/message/template` | Auth via `access_token` header. Rate limit ~10 req/s. Returns `msg_id`, `quota`. |
| **ZBS Template Send (UID)** | REST API — `POST openapi.zalo.me/v3.0/oa/message/template` | Same pattern, different endpoint (for UID-based). Not needed for SDT-only sending. |
| **Zalo Webhook** | Incoming POST — HTTPS endpoint exposed at `/api/zalo/webhook` | Zalo sends events (`user_received_message`). Must respond 200 in 5s. MAC signature verified with secret key. Up to 10 retries with backoff. |
| **Template Info** | REST API — `GET` to Zalo OA API | Fetches template params, status, preview URL. Useful for seeding the local `templates` table. |
| **Message Status** | REST API — `GET openapi.zalo.me/v3.0/oa/message/status?msg_id=X` | Optional — can poll status for individual messages. Webhook is the preferred async path. |

### Internal Boundaries

| Boundary | Communication | Notes |
|----------|---------------|-------|
| **Frontend ↔ Backend REST** | HTTP/JSON (REST API) | Standard SPA pattern. API routes under `/api/`. JWT or session cookie auth. |
| **Campaign Service ↔ Zalo API Client** | TypeScript method calls (in-process) | Campaign Service calls `ZbsApiClient.sendTemplate()`. Never calls Zalo directly. |
| **Webhook Handler ↔ DB** | SQL (Drizzle/Prisma) | Webhook handler writes to `webhook_events` and updates `messages`. Should be fast queries (<5s). |
| **Scheduler ↔ Campaign Service** | TypeScript method calls (in-process) | Scheduler checks `campaigns` table every minute for due campaigns, then calls Campaign Service to trigger execution. |
| **OAuth Manager ↔ DB** | SQL (Drizzle/Prisma) | Token read/write with encryption. Refresh writes new tokens atomically. |

## Build Order Implications

The component dependencies dictate a clear build order:

```
Phase 1: DB Schema + OAuth (foundation)
  └─ Everything depends on the database. OAuth is needed before any Zalo API calls.

Phase 2: Webhook Receiver (async feedback)
  └─ Needed early for delivery tracking. Without it, you can't know if messages were delivered.
     Must be deployed on HTTPS with a stable URL.

Phase 3: Template Management + Contact Import (data readiness)
  └─ Templates must exist before campaigns. Contacts must exist before sending.
     These are the "data in" operations.

Phase 4: Campaign CRUD + Manual Send (core loop)
  └─ Creates campaigns, validates data, triggers immediate send via Message Orchestrator.
     This is the first end-to-end flow.

Phase 5: Scheduling Engine (time-based automation)
  └─ Depends on campaign send logic (Phase 4). Adds cron evaluation on top.
     Can be separate because scheduled sends call the same send logic.

Phase 6: Dashboard + Analytics (visibility)
  └─ Depends on data accumulated from phases 2-4. Charts are meaningless without data.
     Build last, but design schema with dashboard queries in mind from Phase 1.
```

## Sources

- **Zalo OA API documentation** — https://developers.zalo.me/docs/api/official-account-api-147 (MEDIUM confidence: official, but some pages redirect/no-op)
- **ZBS Template Message API spec** — https://stc-cms-developers.zdn.vn/2025/12/ZBS_Template_Mesage_API_v1.pdf (MEDIUM confidence: official Zalo PDF, captures the consolidated ZBS API)
- **n8n Zalo OA node implementation (bautran1911)** — https://github.com/bautran1911/n8n-nodes-zalo-oa (HIGH confidence: open-source, token management patterns verified against Zalo docs)
- **warriorteam/redai-zalo-sdk** — https://registry.npmjs.org/@warriorteam/redai-zalo-sdk (HIGH confidence: TypeScript SDK with webhook types, OAuth, rate limiting patterns)
- **Infobip Zalo message types guide** — https://www.infobip.com/docs/zalo/message-types (HIGH confidence: CPaaS provider with working Zalo integration, quota tier info confirmed)
- **JAYbranding Zalo OA API integration guide** — https://jaybranding.com/en/tich-hop-zalo-oa-api-zns-tuyet-chieu-cskh-thoi-dai-so/ (MEDIUM confidence: verified against official docs, good token/retail patterns)
- **Abenla Zalo Solutions API guide** — https://oazbs.vn/guidelines/huong-dan-gui-api/ (HIGH confidence: detailed API response format, webhook event structure, error codes)
- **Zalo quality & quota mechanism** — https://zalo.solutions/business-message/guidelines/co-che-danh-gia-chat-luong-va-quyen-loi-gui-zbs-template-message (HIGH confidence: official Zalo Business Solutions, daily quota auto-adjustment explained)
- **WhatsApp Campaign Sender (PeretzNiro)** — https://github.com/PeretzNiro/whatsapp-campaign-sender (MEDIUM confidence: analogous bulk messaging system design, PostgreSQL schema patterns)
- **Zalo webhook delivery event spec** — https://developers-zns.goby.vn/phu-luc/su-kien-nguoi-dung-nhan-tin-nhan-tu-official-account (HIGH confidence: matches official docs, retry mechanism, MAC signature verification)

---
*Architecture research for: ZaloMKT — Zalo OA Bulk Messaging Platform*
*Researched: 2026-05-28*
