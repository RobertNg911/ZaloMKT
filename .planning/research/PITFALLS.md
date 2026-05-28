# Pitfalls Research

**Domain:** Zalo OA API Integration / ZBS Bulk Messaging
**Researched:** 2026-05-28
**Confidence:** HIGH (verified via official Zalo docs + DeepWiki parsed docs + ZBS quality docs)

## Critical Pitfalls

### Pitfall 1: Token Expiry Mid-Campaign — Silent Failures

**What goes wrong:**
A bulk send campaign starts with a valid access token, but the token expires mid-way (after 25 hours). The first batch succeeds, remaining batches fail with error code `-201` (Invalid access token). Messages are silently dropped or logged as "failed" without distinguishing token expiry from other failures. The operator sees "partial success" and assumes remaining messages were delivered.

**Why it happens:**
- Zalo OA access tokens have a **25-hour lifetime** (not the typical 1-hour)
- Developers assume the initial token will last through a full campaign
- No pre-flight token validation before each batch API call
- The 25-hour window seems "long enough" so teams skip proactive refresh logic
- Token refreshes are done reactively (on error) rather than proactively

**How to avoid:**
- Check token expiry **before every batch send** (not just on app startup)
- Implement proactive refresh at a buffer of **2 hours before expiry** (i.e., refresh at 23 hours)
- Store `expires_at` alongside the token and check it programmatically
- Build a token middleware that auto-refreshes and manages concurrency (queue failed calls during refresh to avoid race conditions)
- Use a scheduler (cron or setInterval) that checks token health every 30 minutes

**Warning signs:**
- First batch of campaign succeeds, subsequent batches all fail with `-201`
- `access_token` stored without `expires_at` timestamp
- Token refresh only happens on `-201` error response
- Single token reused across multiple concurrent sends without locking

**Phase to address:**
Phase 2 (OA Connection Management) — token lifecycle must be built before any message sending

---

### Pitfall 2: Refresh Token Expiration — Permanent Auth Loss

**What goes wrong:**
The refresh token itself expires (after **3 months**) but there's no monitoring or alerting. One day, both the access token and refresh token expire simultaneously. The application can no longer obtain new access tokens. The user must manually re-authorize the OA through the OAuth flow. All scheduled campaigns fail; the platform appears "broken" with no clear error message.

**Why it happens:**
- Refresh token lifetime is **3 months** from issuance
- Developers assume refresh tokens are "permanent"
- No dashboard indicator showing remaining refresh token lifetime
- No email/notification alert when refresh token is approaching expiry
- Recovery requires manual human intervention (re-OAuth flow)

**How to avoid:**
- Store the refresh token's issued-at timestamp and compute expiry
- Add a dashboard indicator showing "OA connected — token expires in X days"
- Send internal notification (email/telegram) at T-30 days, T-14 days, T-7 days
- Implement a "reconnect OA" flow in the UI that requires minimal clicks
- In the OAuth flow, when the user re-authorizes, detect that this is a "reconnect" and preserve campaign schedule continuity

**Warning signs:**
- Refresh token stored without tracking when it was obtained
- No alerting mechanism for token age
- "OA disconnected" messages appear without explanation
- User must redo full OAuth flow from scratch

**Phase to address:**
Phase 2 (OA Connection Management) + Phase 7 (Dashboard & Monitoring)

---

### Pitfall 3: Daily Quota Exhaustion Mid-Campaign

**What goes wrong:**
A campaign scheduled to send 15,000 messages hits Zalo's **20,000/day default quota**, but a concurrent promotional blast from another team (or a different tool using the same OA) consumes 8,000 quota first. The remaining 7,000 messages get through, then the last 8,000 fail. The UI shows "sent" for the campaign but 53% of messages were actually rejected with quota errors. No one notices because the failures are logged as generic API errors.

**Why it happens:**
- Zalo OA quota resets **daily** (not per-campaign)
- Multiple campaigns or external tools share the same OA quota pool
- The default quota is 20,000/day for new OAs, which sounds generous until split across channels
- The platform doesn't query remaining quota before sending each batch
- No real-time quota consumption dashboard

**How to avoid:**
- Query remaining daily quota via Zalo API **before every batch** (use the "Get ZNS quota info" API)
- Show remaining quota prominently in campaign compose UI
- Implement automatic campaign pause + resume when quota exhausts (next day)
- For this tool (single OA, <1,000/day target), pre-validate that no campaign exceeds remaining quota before starting
- Check `remaining_monthly_promotion_quota` and `remaining_daily_quota` from the OA info endpoint

**Warning signs:**
- Campaign shows "partially sent" with no clear reason
- Error codes `-613` to `-615` range (quota exceeded) appearing in logs
- Sending succeeds early in the day but fails in the afternoon
- Multiple team members' tools share one OA without coordination

**Phase to address:**
Phase 4 (Send Engine) — must include pre-flight quota check before send

---

### Pitfall 4: Quality Score Death Spiral

**What goes wrong:**
A campaign sends promotional (Tag 3) messages to a stale phone list. Recipients report messages as spam (negative feedback). The daily report rate exceeds **2% of the daily quota**, triggering Zalo's **auto-penalty mechanism**: quota drops one tier. The next day, the team tries to send more messages but the lower quota means the same absolute number of reports triggers another penalty. The quota cascades down: 20,000 → 10,000 → 1,000 over a few days. Individual templates get disabled. Worst case: Zalo **suspends the OA's ZBS service**.

**Why it happens:**
- Negative report rate evaluation is **daily** and **hourly** (penalty check every hour)
- Penalty triggers when **daily reports > 2% of current daily quota** — this is absolute, not a rate
- A small number of reports on a reduced quota is proportionately larger
- Individual templates with high report rates are auto-disabled independently
- "Consistently poor" quality leads to service suspension with no clear recovery path

**How to avoid:**
- Implement pre-send phone list hygiene: remove numbers that have reported previously
- Campaign dashboard should display the OA's current quality score and report rate
- Build a **quality alert** system: if yesterday's report rate exceeded 0.1%, warn before next campaign
- For <1,000/day scale: QA phone lists manually before import. Remove numbers that look stale
- Promote Tag 3 (promotion) messages with caution — users receive max 30/month from any single OA
- After any quota change, respect the **7-day cooldown** before expecting further changes
- Track template-level report rates via Zalo API; stop using templates that approach disabling threshold

**Warning signs:**
- Daily quota suddenly drops without explanation
- Known error codes: templates are "disabled" or quota level decreased
- Report rate monitoring dashboard (via ZBS account) shows "Average" or "Poor"
- Individual template IDs show high report rates in Zalo console

**Phase to address:**
Phase 5 (Quality Monitoring & Alerts) — build this before scaling beyond pilot

---

### Pitfall 5: Webhook MAC Verification Bypassed or Wrong

**What goes wrong:**
The webhook endpoint accepts all incoming POST requests without verifying the `X-ZEvent-Signature` header. An attacker spoofs a `user_received_message` event, causing the dashboard to show false delivery confirmations. Legitimate messages that actually failed delivery are hidden by the fake "delivered" counts. The marketing team believes messages are reaching customers when they aren't.

Or the opposite: MAC verification is attempted but implemented incorrectly (wrong concatenation order, treating `data` as parsed JSON instead of raw string), causing all legitimate webhooks to fail verification and be rejected. The system shows 0% delivery rate forever.

**Why it happens:**
- Zalo webhook MAC format is non-standard: `mac = sha256(appId + data + timeStamp + OAsecretKey)` — where `+` is string concatenation
- Developers often assume standard HMAC with a single key, but Zalo concatenates 4 fields as one plain string
- The `data` field must be the **raw JSON string** (byte-for-byte identical), not a pretty-printed re-serialization
- `timeStamp` is in **milliseconds** (e.g., `154397978274`), not seconds — easy to get wrong
- Webhook configuration is treated as "fire and forget" during initial setup

**How to avoid:**
- Implement MAC verification as **mandatory from day one** — make it a middleware that rejects unauthenticated requests
- Use the exact concatenation: `appId` (string) + `data` (raw request body as string) + `timeStamp` (milliseconds epoch string) + `OAsecretKey`
- Read `data` directly from `req.body` as raw text, never parse and re-stringify JSON
- Add HMAC-SHA256 verification code unit tests using known values from Zalo docs
- Log signature verification failures with enough context to debug
- Also validate: HTTPS required, `Content-Type: application/json`, timestamp within 5 minutes of server time

**Warning signs:**
- Webhook endpoint logs no verification errors (probably not checking)
- Webhook handler parses JSON body before signature check
- `X-ZEvent-Signature` header logged in plaintext (security risk)
- Replay attack possible — timestamps not validated

**Phase to address:**
Phase 3 (Webhook Receiver) — build MAC verification as the first layer

---

### Pitfall 6: Vietnamese Phone Number Format Mismatch

**What goes wrong:**
A CSV import contains phone numbers in mixed formats: `0912345678`, `84912345678`, `+84912345678`, `0912 345 678`. The platform sends them as-is. Zalo's API expects a specific format (likely `84xxxxxxxxx` without leading `+` or `0`). Numbers in the wrong format silently fail — Zalo returns success but the user never receives the message because the phone-to-user-ID resolution failed. The dashboard shows "sent" counts but delivery rate is 0%.

**Why it happens:**
- Zalo API's `phone` parameter format requirements are poorly documented or ambiguous
- Vietnamese phone numbers have multiple valid representations
- Import pipelines don't normalize numbers before sending
- Zalo may return generic success for invalid phone numbers (Zalo mutes errors for bad phone numbers to prevent number harvesting)
- The difference between Vietnamese mobile prefixes (03, 05, 07, 08, 09) and landlines (02x) is not validated

**How to avoid:**
- Build a phone number normalizer that: strips all non-digits, removes leading `0`, removes leading `84` or `+84` prefix, ensures final format matches Zalo's expected format
- **Pre-validate phone numbers** during CSV import, not at send time
- Use `libphonenumber` (Google's library) for Vietnamese number validation
- Vietnamese mobile numbers are 10 digits (including leading 0): `0xxxxxxxxx` → normalize to `84xxxxxxxxx` for Zalo
- Add a "test send" feature that sends a single message to validate format before full campaign
- During import, flag ambiguous or invalid phone numbers and let the user correct them

**Warning signs:**
- High "sent" count but near-zero "delivered" rate in dashboard
- Phone numbers stored in multiple formats in the database
- CSV import accepts numbers without validation
- Same phone number appears in multiple valid formats in the same import

**Phase to address:**
Phase 1 (CSV Import) — normalize and validate numbers at import boundary

---

### Pitfall 7: Duplicate Sending — Same Message to Same User

**What goes wrong:**
A CSV file has duplicate phone numbers (or the same user appears multiple times across campaigns). The platform sends the same ZBS template message to the same user multiple times. The user gets spammed, reports the OA for spam, which triggers the **quality penalty** system. Duplicate sends artificially inflate both the report rate and quota consumption, accelerating the quality death spiral.

**Why it happens:**
- CSV import doesn't check for duplicates within the file or against recent sends
- Phone numbers may map to the same Zalo user ID (one user, multiple phone numbers)
- No idempotency check before calling Zalo's send API
- Zalo's API does not deduplicate by content — it sends every API call
- Campaign retry logic resends the same batch without checking what was already sent

**How to avoid:**
- Deduplicate phone numbers **during CSV import** (within file + against contact history)
- Track `request_id` (Zalo's idempotency parameter) per message to prevent API-level duplicates
- Build a "recent recipients" cache (24h rolling window) that blocks re-sending to the same phone number
- During campaign review, show the count of unique recipients vs. total rows
- Implement campaign-level dedup: if user was sent this template in the last 7 days, warn the operator

**Warning signs:**
- Sent count exceeds unique recipients count by significant margin
- Same phone number appears multiple times in import preview
- Report rate jumps after a campaign to a "clean" list
- One user reports receiving the same message 3+ times

**Phase to address:**
Phase 1 (CSV Import — dedup) + Phase 4 (Send Engine — send-time dedup check)

---

### Pitfall 8: CSV Encoding and Vietnamese Character Corruption

**What goes wrong:**
Marketing team exports a phone list from Excel as CSV using "Save as CSV (MS-DOS)" or "CSV UTF-8". The file contains Vietnamese characters (tên khách hàng with diacritics), BOM markers, or comma-in-quotes issues. The import parser fails silently — some rows are skipped, phone numbers are truncated, or template data fields contain corrupted characters. Messages are sent with garbled template content.

**Why it happens:**
- Excel saves CSV in multiple encodings: Windows-1252, UTF-8 with BOM, UTF-16LE
- Vietnamese characters (ă, â, đ, ê, ô, ơ, ư) break in non-UTF-8 encodings
- Phone numbers stored with leading apostrophe (`'0912345678`) from Excel's text format
- CSV with BOM causes the first column header to include invisible `\ufeff` character
- Commas in addresses or names aren't quoted, splitting columns incorrectly

**How to avoid:**
- Use a dedicated CSV parsing library (e.g., `papaparse` for Node.js, `csv` for Python) with encoding detection
- **Force UTF-8 without BOM** as the only accepted encoding
- Show a preview of the first 20 rows **including raw hex** for the first few characters to detect BOM
- Strip Excel-style formatting (leading `'`, number formatting)
- Validate that every row has exactly the expected column count
- Reject files with encoding mismatches and show a clear error message with fix instructions
- Use ZBS template data parameter substitution carefully — ensure Vietnamese characters are UTF-8 encoded in API calls

**Warning signs:**
- Preview shows garbled characters or missing Vietnamese diacritics
- First column header has extra characters (BOM `ï»¿`)
- Some rows fail validation with no obvious cause
- Numbers show scientific notation (e.g., `8.4E+11`)
- Template preview shows `???` or mojibake for Vietnamese text

**Phase to address:**
Phase 1 (CSV Import) — encoding validation must be the first step in import

---

### Pitfall 9: Timezone Confusion in Scheduling

**What goes wrong:**
An operator in Hanoi schedules a campaign for "8:00 AM" — meaning 8:00 AM Vietnam time (UTC+7). The system stores the time in UTC (1:00 AM UTC), but the scheduling logic interprets it as UTC+7 server time. The campaign fires at 3:00 PM local time instead of 8:00 AM. Messages arrive in the afternoon, violating Zalo's best practices and potentially the user's quiet hours, increasing report risk.

Or: the webhook timestamp (in epoch milliseconds) is parsed as seconds, causing all delivery events to appear with timestamps in the year 1970.

**Why it happens:**
- Zalo's system timezone is implicitly UTC+7 (Vietnam)
- Webhook timestamps are **epoch milliseconds** (e.g., `154397978274`) but many libraries default to seconds
- The platform runs on a server in UTC (common for cloud deployment)
- No explicit timezone is stored with scheduled campaigns — the "intent" is lost
- Daylight saving doesn't apply in Vietnam, but timezone bugs are still common

**How to avoid:**
- **Always store scheduling time in UTC** but display in Vietnam timezone (UTC+7)
- Store the **intended timezone** alongside scheduled time (e.g., `"2026-06-01T01:00:00+07:00"`)
- When displaying scheduled time, show **both** the intended timezone and UTC
- Parse epoch timestamps as milliseconds: `new Date(timestamp)` (JS default is ms), `datetime.fromtimestamp(ts/1000, tz=utc)` (Python default is seconds)
- Add a 5-minute minimum delay from scheduling time to send time to prevent "accidental immediate send"
- Validate schedule times against Vietnam business hours (e.g., 8:00-21:00) and warn for late-night sends

**Warning signs:**
- Campaign fires at unexpected times
- Webhook event timestamps show year 1970 or dates far in the past/future
- Delivery dashboard shows "delivered before sent"
- No timezone selector in campaign scheduling UI

**Phase to address:**
Phase 4 (Scheduling Engine) — timezone handling must be explicit

---

### Pitfall 10: Rate Limiting — Concurrent Send Throttling

**What goes wrong:**
The platform sends 1,000 messages in rapid succession using concurrent HTTP requests. Zalo's API rate limiter kicks in. Some requests succeed, some fail with rate limit errors, and some produce unpredictable results because of race conditions. The campaign status shows "completed" but the true send count is ambiguous. Retry logic exacerbates the problem by resending at the same rate.

**Why it happens:**
- Zalo OA API has rate limits (typically expressed as requests/second, though the exact limit is not publicly documented)
- Bulk send implementations use `Promise.all()` or thread pools without throttling
- No rate limit awareness in the send engine
- Retry logic sends immediately without exponential backoff
- The common Zalo error code -613 is a generic "quota exceeded" but can also mean rate limit

**How to avoid:**
- Implement a **token bucket rate limiter** on the client side (e.g., max 10 requests/second, adjustable)
- Use a queue-based send engine: enqueue messages, send them sequentially or with controlled concurrency
- Implement **exponential backoff** for retries: 1s, 2s, 4s, 8s, max 60s
- Respect `Retry-After` headers if Zalo provides them
- For <1,000 messages/day: sequential sending with a 200ms delay between requests is more than sufficient
- Log rate limit errors distinctly from other error types for monitoring

**Warning signs:**
- Error patterns: first requests succeed, then all fail around the same point
- Error codes in the -6xx range appearing in bursts
- Send times suggest concurrent requests rather than sequential processing
- Retry logic fires immediately with no delay

**Phase to address:**
Phase 4 (Send Engine) — rate limiting and queuing are core requirements

---

### Pitfall 11: Missing Template Data Validation

**What goes wrong:**
An operator composes a campaign using ZBS template "order_confirmation" which expects parameters: `{{customer_name}}`, `{{order_id}}`, `{{amount}}`. They upload a CSV with columns `NAME`, `ORDER_NUM`, `PRICE` but the template mapping is wrong. Messages are sent with template data that doesn't match the template schema. Zalo rejects the messages with error code `-204` (Invalid message) but doesn't specify which parameter is wrong. The operator can't diagnose the issue.

**Why it happens:**
- ZBS Template parameters are defined at template registration time but the API doesn't validate parameter structure at campaign creation
- Error code `-204` is generic — doesn't indicate which parameter is wrong
- No parameter validation is done client-side before sending
- Template ID is a number but can be confused across different OA environments (dev vs. prod)
- Template parameter structure varies per template and changes when templates are updated

**How to avoid:**
- Build a **template preview** that renders sample data into the template and shows the result before sending
- Maintain a local cache of template schema (parameter names, types, required vs optional)
- Validate that all required template parameters have corresponding CSV columns
- Show clear error messages for parameter mismatches, not just the Zalo API `-204` error
- Detect template version changes (Zalo may update templates) and alert the operator
- Implement "dry run" mode: send 1 test message to the operator's own phone before full campaign

**Warning signs:**
- Error code `-204` (Invalid message) appearing consistently
- Template worked last week but fails today (template was updated)
- CSV column names don't match template parameter names
- Template preview shows `{{param}}` literals instead of substituted values

**Phase to address:**
Phase 1 (Template Management) + Phase 4 (Compose & Preview)

---

### Pitfall 12: Webhook Delivery Event Loss

**What goes wrong:**
Zalo sends a `user_received_message` webhook event for each delivered message. The webhook receiver processes the event, updates the delivery status in the database, but if the database write fails or the webhook response isn't `200 OK`, Zalo may retry or (worse) drop the event. The dashboard shows the message as "sent" but never "delivered". Users lose confidence in the platform because delivery tracking is unreliable.

**Why it happens:**
- Zalo webhooks require a **200 OK response within 5 seconds** — any other status or timeout is treated as failure
- If the webhook handler does DB writes synchronously, a slow query can exceed the 5-second window
- No event idempotency — if Zalo retries, the same event may be processed twice
- No webhook event persistence layer — events are processed in-flight and not stored
- Zalo does not provide a replay API for missed webhook events

**How to avoid:**
- Use an **event queue** for webhook processing: acknowledge Zalo first (return 200), then process asynchronously
- Store incoming webhook events raw in a `webhook_events` table (with dedup key using event + msg_id)
- Ensure idempotency: same event_id should not double-count delivery
- Implement a **webhook health monitoring** system: track expected delivery events vs. received events per campaign
- For <1,000/day: the webhook volume is low, but the architecture should still handle queue-based processing
- Add a "reconcile" button: manually check delivery status via Zalo API for messages missing webhook confirmation

**Warning signs:**
- Delivery rate is consistently much lower than expected for a campaign
- "Sent but not delivered" messages persist indefinitely
- Webhook endpoint response time exceeds 5 seconds under load
- Duplicate delivery records in the database (retry not deduped)

**Phase to address:**
Phase 3 (Webhook Receiver) — queue-based processing with idempotency

---

### Pitfall 13: OA App Permission Scopes

**What goes wrong:**
During OA setup, the developer authorizes the app with "send message" permission but forgets to request "webhook read" or "user info read" permission. The platform can send messages but can't receive delivery events via webhook or resolve user info for phone numbers. Debugging is difficult because errors are generic: `-202` (Permission denied).

**Why it happens:**
- Zalo OA permissions are granular and must be requested explicitly during OAuth flow
- Permission scopes are granted per-app per-OA — covering them all up-front is safe
- The OAuth scope parameter is easy to miss or under-specify
- Zalo doesn't provide clear error messages for missing permissions — just `-202`
- Adding permissions later requires re-authorization (interrupting service)

**How to avoid:**
- During the OAuth scope request, request **all permissions the platform may ever need** up front (send message, user info, webhook events, group management, etc.)
- Document the minimum permission scope set required and include it in the setup checklist
- Build a "permission check" diagnostic function that tests each API endpoint and reports permission status
- When `-202` is encountered, provide a clear message: "Missing permission X — please re-authorize via Settings > OA Connection"

**Warning signs:**
- Error `-202` (Permission denied) appears for known OA
- Webhook events don't arrive despite correct webhook URL configuration
- User info queries fail for valid user IDs
- New features fail after initial OA setup

**Phase to address:**
Phase 2 (OA Connection) — clear permission scope checklist

---

## Technical Debt Patterns

Shortcuts that seem reasonable but create long-term problems.

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Storing access token in plaintext DB column | Fast setup, simple code | Token leak = full OA compromise. Refreshing requires manual re-auth. | **Never** — encrypt at rest or use secrets manager |
| Webhook MAC verification = disabled "for now" | Quick prototype, no crypto code | False delivery data erodes trust. Rebuilding trust harder than adding MAC check. | Only during local dev with a test webhook flag, **never in staging/prod** |
| Sending messages with `Promise.all()` | High throughput, simple code | Race conditions, rate limit floods, partial failures. Debugging is nightmare. | For <50 messages where you don't care about tracking, **never for production campaigns** |
| Hardcoded Vietnam timezone (UTC+7) | "We're only in Vietnam" | Breaks when server migrates, cloud auto-scales across regions, or logs need interpretation. | **Never** — store UTC always, display in local TZ |
| CSV import accepts any format "because it's internal" | Fast data entry | Data corruption, silent failures, unreachable users. Support team spends hours tracking issues. | Only for a manual single-number input, **never for bulk import** |
| Access token refreshed only on app restart | Simple, one-time check | Any deployment, scaling event, or server restart breaks sending mid-campaign. | **Never** — token lifecycle must be continuous |
| Error codes mapped to generic "error sending" | Easy to implement | Operator can't diagnose or fix issues. Support team becomes bottleneck. | Phase 1 only. By Phase 4, map all known errors. |

---

## Integration Gotchas

Common mistakes when connecting to external services.

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| Zalo OAuth v4 Token Endpoint | Sending `app_secret` in the body instead of using PKCE | Zalo requires PKCE with `code_challenge` and `code_verifier`. Never expose `secret_key` client-side. |
| Zalo OA Send Message API | Passing `user_id` when you have only `phone` (SDT) | For phone-based sending, use the ZNS endpoint with `phone` parameter, not the OA message endpoint with `user_id`. These are different APIs with different endpoints. |
| Get OA Info API | Assuming daily quota never changes | Query it **before every campaign** — quota changes daily based on quality score, can drop any day |
| Webhook Setup | Pointing to HTTP URL instead of HTTPS | Zalo rejects HTTP webhooks. Must be HTTPS with valid TLS certificate. |
| Template API | Assuming template ID is the same across environments | Template IDs differ between dev/test OA and production OA. Maintain separate configs per environment. |
| Zalo OA API base URL | Using v2.0 endpoint for everything | Different features live at different versions: v2.0, v3.0, and business.openapi. Check endpoint docs. |
| Getting OA access token | Using Social API token endpoint instead of OA token flow | OA access tokens use a different flow (app_id + secret_key directly) vs. Social API (OAuth with user). Use the correct endpoint. |
| ZBS Template Message (new) | Calling old ZNS/UID API endpoints | Zalo consolidated ZNS + UID into **ZBS Template Message** (Jan 2026). Use the new unified API, not the deprecated separate endpoints. |

---

## Performance Traps

Patterns that work at small scale but fail as usage grows.

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| Sequential HTTP sends with no batching | Send takes hours for 1,000 messages | Use controlled concurrency (5-10 parallel requests) with a rate limiter | >500 messages in a single campaign |
| In-memory campaign queue | Restart loses queued messages | Persist campaign state to DB (draft → queued → sending → completed) | After first server crash or deploy during send |
| Sync webhook processing (DB write in request handler) | Webhook responses time out, Zalo retries, dupes appear | Queue webhook events (in-memory or DB queue), ack Zalo immediately with 200 | >50 concurrent webhook events (unlikely at <1k/day) |
| Loading all contacts into memory | Memory spikes with large imports | Stream-parse CSV files, batch insert contacts in chunks of 500 | >50,000 contacts in a single import |
| No pagination on phone list queries | UI hangs or times out | Always limit + offset on list endpoints, paginate in UI | >1,000 contacts in the system |
| Single-threaded send on long campaigns | Takes hours, can't cancel mid-send | Implement send/cancel per message (mark as cancelled in DB, skip cancelled at send time) | Campaigns running longer than 5 minutes |

---

## Security Mistakes

Domain-specific security issues beyond general web security.

| Mistake | Risk | Prevention |
|---------|------|------------|
| Logging `access_token` or `secret_key` in send logs | Anyone with log access can impersonate the OA | Filter secrets from logs. Log only masked tokens: `tok_***23ab`. |
| Storing `secret_key` in source code or `.env` committed to git | Full OA compromise if repo is leaked | Use environment variables in production, `.env.local` in dev (gitignored), never commit. |
| Not validating webhook origin IP | Spoofed delivery events inflate metrics | While MAC verification is primary, also maintain an allowlist of Zalo webhook IPs (check Zalo docs for current ranges). |
| Reusing the same `app_id`/`secret_key` for dev and prod | Dev testing affects production quota, dev issues disrupt prod | Create separate Zalo apps for dev and production. Each has its own OA, quota, and credentials. |
| Exposing `access_token` in client-side JavaScript | XSS or browser dev tools can steal the token, send spam from your OA | All API calls must go through the backend. Never pass access_token to the frontend. Use a backend proxy. |
| Webhook endpoint accepts any Content-Type | JSON parsing errors or processing non-JSON payloads | Validate `Content-Type: application/json` header before processing. Reject others with 415. |
| Encrypted template data mishandled | For encrypted ZBS messages: using wrong RSA padding scheme | Zalo uses `RSA/ECB/OAEPWITHSHA-256ANDMGF1PADDING`. Use exactly this scheme with Base64 encoding. |

---

## UX Pitfalls

Common user experience mistakes in this domain.

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| "Sent" shown as final status without webhook confirmation | User thinks messages were delivered when they weren't | Show three statuses: "Queued" → "Sent to Zalo" → "Delivered to user". Only show "Delivered" on webhook event. |
| Campaign creation with no preview | Operator can't verify template renders correctly | Show live preview of the template with sample data from the first CSV row. |
| No cancellation after send starts | Accidentally sending to wrong list = support nightmare | Allow campaign cancellation between batches. Messages not yet sent should be cancellable. |
| Quota information hidden until send fails | "Why did my campaign stop at 500 messages?" | Show remaining quota prominently in the campaign compose form before clicking Send. |
| Timezone not shown in scheduling | Campaign fires at wrong time | Show "Your timezone: Asia/Ho_Chi_Minh (UTC+7)" explicitly in the scheduling UI. |
| CSV error messages are cryptic | "Row 42 failed" — user has no idea why | Show exact row, column, value, and the validation rule that failed. |
| Duplicate detection silent | User sends to same list twice | Show "X duplicate numbers removed" during import. Show "Y recipients already received this template recently" during campaign review. |
| No "test send" button | User must run full campaign to see if it works | Add "Send test to myself" button that sends 1 message using the first contact to the operator's own phone. |

---

## "Looks Done But Isn't" Checklist

Things that appear complete but are missing critical pieces.

- [ ] **CSV Import:** Import reads all rows as "success" but silently skips rows with encoding errors or invalid phone numbers. Verify by comparing row count vs. imported contact count. Must report exact count of skipped rows with reasons.
- [ ] **Campaign Send:** Campaign shows "100% sent" but only 70% actually hit Zalo's API (quota was exhausted mid-campaign). Verify by comparing campaign message count vs. Zalo API success responses.
- [ ] **Delivery Tracking:** Dashboard shows delivery stats but only counts webhook events received so far — not considering that webhooks may arrive hours later. Verify by adding a "pending" state with time-based fallback (delivery assumed failed after 48h without webhook).
- [ ] **Token Refresh:** Refresh handler exists but only runs on app startup. Server restart during a campaign = campaign fails. Verify by adding a periodic scheduler (every 30 min) AND on-demand refresh before sending.
- [ ] **Duplicate Detection:** System deduplicates phone numbers within a CSV file but not across campaigns going out simultaneously. Verify by adding cross-campaign dedup when campaigns overlap.
- [ ] **Quality Monitoring:** Dashboard shows quality score but no alert when it drops. Verify by adding alert thresholds: warn when quality drops to "Average", critical alert at "Poor".
- [ ] **Error Handling:** Error response from Zalo is logged but campaign status remains "sending" forever. Verify by implementing max retry count + fail-to-completed transition with clear error code display.
- [ ] **Template Preview:** Template preview shows the static template but not with real CSV data substituted. Verify by actually sampling data from the first row and rendering with it.

---

## Recovery Strategies

When pitfalls occur despite prevention, how to recover.

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| Access token expired mid-campaign | LOW | 1. Refresh token manually (trigger refresh button) 2. Resume campaign from the point of failure 3. Audit remaining quota before resuming |
| Refresh token expired (3-month) | MEDIUM | 1. User re-authorizes OA through OAuth flow in settings 2. Log shows which campaigns need attention 3. Campaigns > 3 months old need re-approval from operators |
| Daily quota exhausted accidentally | MEDIUM | 1. Identify what consumed the quota 2. If legitimate: wait for next day reset. If not: check for unauthorized senders using the same OA. 3. Resume remaining campaign next day |
| Quality score dropped / penalty triggered | HIGH | 1. Immediately pause all campaigns 2. Review report rate per template 3. Clean phone lists (remove reporters and stale numbers) 4. Wait 7 days for quality improvement (no sending except critical transactional) 5. Use the "Zalo check quality" API to monitor recovery |
| Sent wrong template to 100+ users | HIGH | 1. Send correction message (if needed) 2. Document the affected users 3. Review template approval safeguards 4. No bulk send undo possible — Zalo doesn't support message recall |
| Webhook broken (missed events) | MEDIUM | 1. Fix webhook endpoint (check signature, response time) 2. Reconcile: query Zalo API for delivery status of recent messages 3. Patch delivery records manually 4. Note: Zalo doesn't replay missed webhooks — you must use the query API |
| Corrupted CSV imported | LOW | 1. Delete imported contacts (soft delete) 2. Fix CSV encoding 3. Re-import 4. Campaigns referencing the bad import data must be rebuilt |
| Rate limited mid-campaign | LOW | 1. Send engine detects 429/rate-limit 2. Backoff and retry with exponential delay 3. If persistent: reduce concurrency, slow down send rate 4. Resume automatically |
| Template disabled due to poor quality | HIGH | 1. Create new template version with improved content (less spammy) 2. Submit for Zalo approval 3. Wait for approval (1-3 business days) 4. Update campaign to use new template ID |

---

## Pitfall-to-Phase Mapping

How roadmap phases should address these pitfalls.

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| Token expiry mid-campaign (P1) | Phase 2 (OA Connection) + Phase 4 (Send Engine) | Unit test: mock token expiry at 23h, verify proactive refresh before send |
| Refresh token expiration (P2) | Phase 2 (OA Connection) | Integration test: verify expiry alert fires at T-30 days |
| Daily quota exhaustion (P3) | Phase 4 (Send Engine) + Phase 7 (Dashboard) | E2E test: mock quota at zero, verify campaign pauses with clear message |
| Quality score death spiral (P4) | Phase 5 (Quality Monitoring) | Integration test: mock report rate >0.1%, verify alert triggers |
| Webhook MAC verification (P5) | Phase 3 (Webhook Receiver) | Unit test: verify signature computation matches Zalo docs, verify replay protection |
| Phone number format (P6) | Phase 1 (CSV Import) | Unit test: normalize 0912345678, 84912345678, +84912345678 → `84` format |
| Duplicate sending (P7) | Phase 1 (CSV Import) + Phase 4 (Send Engine) | E2E test: import duplicates, verify only one message sent per unique phone |
| CSV encoding (P8) | Phase 1 (CSV Import) | Unit test: import UTF-8 with BOM, verify BOM stripped and Vietnamese chars preserved |
| Timezone confusion (P9) | Phase 4 (Scheduling Engine) | Unit test: schedule at UTC+7 08:00, verify cron fires at UTC 01:00 |
| Rate limiting (P10) | Phase 4 (Send Engine) | Unit test: verify queue processes at max 10 req/s, backoff on 429 |
| Template data validation (P11) | Phase 1 (Template Management) | Integration test: verify template parameters match CSV columns before send |
| Webhook event loss (P12) | Phase 3 (Webhook Receiver) | Integration test: simulate network failure, verify events persisted and not lost |
| Permission scopes (P13) | Phase 2 (OA Connection) | E2E test: after OAuth setup, probe each API endpoint and verify permission status |

---

## Sources

- **Zalo Official API Docs** (via DeepWiki parsed docs): Authentication token types and lifetimes — `access_token` 25h, `refresh_token` 3 months, `authorization_code` 10 minutes. OAuth2 with PKCE required. [DeepWiki Auth](https://deepwiki.com/doanhidm1/zalo-docs/2-authentication-and-authorization) (MEDIUM confidence — parsed mirror of official docs, last indexed Aug 2025)
- **Zalo Webhook Security**: `X-ZEvent-Signature` = `sha256(appId + data + timeStamp + OAsecretKey)`. Timestamps in milliseconds. HTTPS required, 5s response window. [DeepWiki Webhook Security](https://deepwiki.com/doanhidm1/zalo-docs/7.2-webhook-security-and-verification) (MEDIUM confidence — parsed mirror)
- **ZBS Quality Score & Quota System**: Official ZBS article — 3 quality tiers, penalty at >2% daily quota in reports, safe threshold <0.1% daily report rate, 7-day cooldown on quota changes, auto template disabling at poor quality. [Zalo Solutions Blog](https://zalo.solutions/blog/co-che-danh-gia-chat-luong-va-quyen-loi-gui-zns/qsuhj60o4oteiy7rnrf0ohpe) (HIGH confidence — official Zalo Business Solutions)
- **Quota Monitoring Guide**: daily quota checked via ZBS portal or API, quality evaluated daily. [Zalo Solutions Blog](https://zalo.solutions/blog/cach-kiem-tra-chat-luong-va-han-muc-gui-tin-hang-ngay-daily-quota-cua-oa-/frked1uy4ag4ykuwye9yuk05) (HIGH confidence)
- **Error Codes (-201 to -250)**: Comprehensive error code table from CareSoft integration docs for Zalo OA API. [CareSoft Docs](https://doc.caresoft.vn/danh-sach-tinh-nang/zalo/bang-ma-khi-gui-tin-nhan-theo-zalo-id) (HIGH confidence — community integration docs)
- **Zalo OAuth Endpoints**: Logto OAuth provider explorer — `oauth.zaloapp.com/v4` endpoints. [Logto](https://logto.io/oauth-providers-explorer/zalo) (HIGH confidence)
- **Infobip Zalo Integration Guide**: Technical specifications, ZBS unified template model, sending modes. [Infobip Docs](https://www.infobip.com/docs/zalo) (MEDIUM confidence — third-party aggregator)
- **n8n Zalo OA Token Management**: Community workflow for auto-refresh with scheduling. [n8n Workflow](https://n8n.io/workflows/8675-automated-zalo-oa-token-management-with-oauth-and-webhook-integration) (LOW confidence — community resource)
- **eTelecom Send ZNS API**: Phone number parameter format, sending modes (development vs production), fee structure. [eTelecom Docs](https://docs.etelecom.vn/api-etelecom-english/api-integration/zalo-cloud/zalo-cloud-api/send-zns) (MEDIUM confidence — third-party aggregator)

---

*Pitfalls research for: Zalo OA API / ZBS Bulk Messaging*
*Researched: 2026-05-28*
