# Feature Research

**Domain:** Zalo OA Bulk Messaging Platform (ZBS Template Message)
**Researched:** 2026-05-28
**Confidence:** HIGH

## Feature Landscape

### Table Stakes (Users Expect These)

Features users assume exist. Missing these = tool feels broken or useless for CSKH/marketing teams.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| CSV/Excel phone number import | Core input method — no one types phone numbers manually | LOW | Must handle Vietnamese phone number formats (84xxx, 0xxx), strip formatting, validate |
| Phone number validation & dedup | Users expect "no duplicate sends" and invalid numbers flagged before sending | LOW | Validate: starts with 84/0, correct length (10-11 digits), remove duplicates across contact lists |
| ZBS template selection (view templates list from Zalo) | Users need to pick which approved template to send | MEDIUM | Requires Zalo API call to fetch template list; need to map Zalo template_id to human-readable names |
| Template parameter form (fill template_data fields) | Most ZBS templates have dynamic fields (customer_name, order_code, etc.) | MEDIUM | Must parse template schema from Zalo API, render dynamic form based on registered params |
| Send ZBS Template Message via phone number (SDT) | Core action — the entire tool exists for this | HIGH | Calls Zalo ZBS API `/send` endpoint; handles phone hashing, RSA encryption for production |
| Campaign scheduling (future date/time) | Marketing team plans sends; needs scheduled delivery | MEDIUM | Calls API immediately but with server-side scheduling; Zalo's API may not support future send time natively — must implement queue |
| Campaign status tracking (draft → sending → completed → failed) | Users need to know "did my campaign go through?" | MEDIUM | Track: draft (saving), pending (queued), sending (in progress), completed (all sent), partial (some failed), failed (all failed) |
| Campaign-level sent/failed/delivered counts | Minimum viable dashboard — how many messages went through | MEDIUM | Zalo API provides message_id per send; delivery status comes from webhook (user_received_message) |
| Quota display (daily remaining sends) | Users must know if they have capacity before launching | LOW | Zalo API provides quota info endpoint; display remaining daily quota before send confirmation |
| System error/API error display | When Zalo API rejects, users need to know why | LOW | Map Zalo error codes to human messages; e.g., "Template not approved" not "error -123" |
| Blacklist management | Users want to exclude certain phone numbers from all campaigns | LOW | Simple internal list; check against this before every send |
| Campaign history / sent campaign list | Users need to refer back to what was sent | MEDIUM | Store campaign metadata locally; Zalo API does not provide campaign-level history retrospectively |

### Differentiators (Competitive Advantage)

Features that improve on Zalo's built-in campaign tool ("Gửi theo chiến dịch" in ZBS Account) and make the internal tool worth building instead of using Zalo's interface directly.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| Pre-send cost summary & quota check | Show "This campaign costs X VND and uses Y/Z quota" before user confirms send | LOW | Get quota + pricing from Zalo API; display confirmation screen with breakdown |
| Contact list management with dedup | Let users save, name, reuse, and merge contact lists (not just one-time CSV upload) | MEDIUM | Local database of lists with deduplication across lists; "List A + List B minus overlaps" |
| Draft campaigns (save and return) | Users don't always finish setup in one sitting | LOW | Persist campaign state; allow exit and resume without losing parameter mappings |
| Visual template parameter mapping UI | Map CSV columns to template fields with a visual interface rather than manual naming | MEDIUM | Show CSV preview with column names; drag/drop or select dropdown to map to template params |
| One-click resend for failed messages | Allow users to retry only the subset that failed (with original parameter values preserved) | MEDIUM | Store failed sends with their template_data; "Resend" creates child campaign with only failed recipients |
| Phone number health check before send | Flag likely invalid numbers (wrong format, not a Zalo user) before triggering the send | MEDIUM | Zalo may not provide "is this a Zalo user" check for bulk; risk: paid sends to non-Zalo numbers still cost money |
| Campaign cloning (duplicate existing campaign) | Users often run recurring campaigns (weekly promotion, monthly statement) | LOW | Copy campaign config (template, params, schedule pattern) but start with empty/fresh list |
| Download delivery report as CSV | Export per-recipient delivery status for external analysis or CRM reconciliation | LOW | Join send records with webhook delivery events; provide export with phone, status, sent_at, delivered_at |
| Real-time delivery progress bar | Visual feedback during long campaigns ("234/1000 sent") | HIGH | Relies on webhook events arriving in real-time; Zalo webhooks may have delay — set expectations |
| Multiple user permissions (admin vs viewer vs sender) | Internal CSKH teams need: who can create campaigns vs just view reports | MEDIUM | Internal auth with role-based access; admin can manage templates and OAuth; sender can only compose and send |
| OAuth auto-refresh for OA access token | Zalo tokens expire; transparent rotation without user intervention is critical for scheduled campaigns | HIGH | Must implement token refresh logic; store refresh token securely; schedule sends must fail gracefully if token can't refresh |

### Anti-Features (Commonly Requested, Often Problematic)

Features that seem good but create problems at this scope (single OA, <1K/day, internal tool).

| Feature | Why Requested | Why Problematic | Alternative |
|---------|---------------|-----------------|-------------|
| **Multi-OA management** | Teams often manage multiple brands/departments | Out of scope per PROJECT.md; adds significant complexity (per-OA OAuth, quota management, template isolation) | Build for single OA; document migration path if multi-OA is needed later |
| **Auto-retry on API failure** | "Campaign failed, why do I need to resend manually?" | Dangerous: could double-send and exceed quota; Zalo charges per send regardless of failure reason | Manual "resend failed" with clear preview of what will be sent again |
| **Template creation/editing UI** | "Can I create the template from here instead of Zalo?" | Templates must be pre-approved by Zalo; editing UI would be misleading — users can't use templates until approved | Link out to Zalo's template manager; read-only template selection with status badge (approved/pending/rejected) |
| **Full CRM (customer profiles, tags, segments)** | "Would be nice to manage all customer data here" | Scope creep; this is a campaign sending tool, not a CRM; adds database complexity, privacy concerns | Integrate via CSV import (source of truth remains in CRM); export delivery reports back to CRM |
| **A/B testing (send two template variants)** | "Let's test which message converts better" | Requires statistical analysis, random splitting, delayed comparison; 1K/day scale is too small for meaningful A/B tests | Manual: create two campaigns, compare results from dashboard |
| **SMS/Email failover channel** | "If Zalo fails, send via SMS" | Zalo charges for the ZBS send; SMS failover adds separate API integration, carrier costs, compliance complexity | Focus on Zalo reliability; if needed, document as future enhancement |
| **Real-time auto-responder / chatbot** | "Can it auto-reply to customer responses?" | This is a one-way bulk send tool; auto-reply requires two-way chat, conversation state management, intent detection | Out of scope; use separate chatbot tool for two-way communication |
| **Zalo personal account automation** | "Can we send to people not following our OA?" | Against Zalo ToS, high ban risk; ZBS Template Message already reaches non-followers via phone number | Already built-in — ZBS via SDT reaches any Zalo user by phone number (no follow required) |
| **Real-time campaign progress notifications** | "Tell me when campaign finishes" | Adds push notification infrastructure, over-engineering for internal tool | Simple: dashboard status + optional email notification when campaign completes |

## Feature Dependencies

```
[CSV Import]
    └──requires──> [Phone Validation & Dedup]

[Template Selection]
    └──requires──> [Zalo API: Get Template List]

[Compose & Send]
    ├──requires──> [Template Selection]
    ├──requires──> [CSV Import]
    ├──requires──> [Parameter Mapping]
    └──requires──> [OAuth Token Management]

[Campaign Scheduling]
    └──requires──> [Compose & Send]

[Dashboard]
    └──requires──> [Campaign History] ──requires──> [Webhook Receiver]

[Quota Display]
    └──requires──> [Zalo API: Get Quota Info]

[Resend Failed]
    └──requires──> [Campaign History] ──requires──> [Per-message Status Tracking]

[Campaign Cloning]
    └──requires──> [Draft Campaigns]

[Delivery Report Export]
    └──requires──> [Per-message Status Tracking]
                        └──requires──> [Webhook Receiver]

[OAuth Auto-Refresh]
    └──requires──> [Zalo API: Token Refresh]
```

### Dependency Notes

- **Compose & Send requires multiple upstream features**: This is the most complex feature — it depends on CSV ingestion, template data, parameter mapping, and OAuth being ready first.
- **Dashboard depends on webhook receiver**: Without processing `user_received_message` webhook events, the dashboard only shows sent count (not delivered). Make webhook receiver an early priority.
- **Per-message status tracking is foundational**: It enables resend, export, and detailed dashboard. Store message-level send result + delivery webhook status from the start, even if the initial dashboard is simple.
- **OAuth management must precede any send**: Without working token refresh, scheduled campaigns will fail silently. This is infrastructure that must be built first.

## MVP Definition

### Launch With (v1)

Minimum viable — what a CSKH team needs to replace manual Zalo interface usage:

- [x] **Zalo OA OAuth connection** — login, token storage, manual refresh (auto-refresh can come later)
- [x] **CSV/Excel phone number import** — with basic format validation and dedup
- [x] **Template list viewer** — fetch and display ZBS templates from Zalo API
- [x] **Template parameter mapping** — match CSV columns to template_data fields
- [x] **Single send** — immediate send to imported list (no scheduling)
- [x] **Campaign record** — save campaign to database with sent/failed counts
- [x] **Basic dashboard** — total sent, failed, delivered counts
- [x] **Campaign history list** — see past campaigns with status
- [x] **Quota display** — show remaining daily sends before launch
- [x] **Error feedback on send failures** — clear messages for quota exceeded, invalid phone, template errors

### Add After Validation (v1.x)

Features to add once core send-and-report cycle is proven:

- [ ] **Campaign scheduling** — set future date/time (immediate trigger: users asking "can I set this for tomorrow morning?")
- [ ] **Draft campaigns** — save and return later (trigger: users losing work on complex campaigns)
- [ ] **Delivery webhook receiver** — real-time delivery tracking (trigger: users wanting to know "did they get it?")
- [ ] **Per-message delivery status** — detailed view per recipient (trigger: users chasing specific failed sends)
- [ ] **Resend failed messages** — retry only failed subset (trigger: users manually re-importing failed numbers)
- [ ] **Delivery report export (CSV)** — for CRM reconciliation (trigger: users copying statuses manually)
- [ ] **Campaign cloning** — duplicate for recurring sends (trigger: users re-creating same campaign weekly)
- [ ] **OAuth auto-refresh** — scheduled campaigns shouldn't fail due to expired tokens (trigger: first scheduled campaign that failed)

### Future Consideration (v2+)

Features to defer until the tool is stable and validated:

- [ ] **Role-based access** (admin/viewer) — trigger: multiple team members with different access needs
- [ ] **Saved contact lists** (reusable lists) — trigger: users importing the same list repeatedly
- [ ] **Advanced dashboard** (trends, delivery rate over time, CSV column charts) — trigger: users wanting trend analysis
- [ ] **Multiple ZBS App support** — trigger: OA using multiple ZBS apps for different purposes
- [ ] **SMS failover** — trigger: clear demand for fallback channel
- [ ] **API for external integration** — trigger: another system needs to trigger campaigns programmatically

## Feature Prioritization Matrix

| Feature | User Value | Implementation Cost | Priority |
|---------|------------|---------------------|----------|
| CSV/Excel phone import | HIGH | LOW | **P1** |
| Template listing & selection | HIGH | MEDIUM | **P1** |
| Template parameter mapping | HIGH | MEDIUM | **P1** |
| Immediate send to list | HIGH | HIGH | **P1** |
| Campaign record with status | HIGH | MEDIUM | **P1** |
| Basic sent/failed count | HIGH | LOW | **P1** |
| Quota display before send | HIGH | LOW | **P1** |
| Error feedback on failures | HIGH | LOW | **P1** |
| OAuth token management | HIGH | MEDIUM | **P1** |
| Phone validation & dedup | HIGH | LOW | **P1** |
| Blacklist check | MEDIUM | LOW | **P1** |
| Campaign scheduling | MEDIUM | MEDIUM | **P2** |
| Draft campaigns | MEDIUM | LOW | **P2** |
| Webhook delivery receiver | HIGH | MEDIUM | **P2** |
| Per-message status tracking | HIGH | MEDIUM | **P2** |
| Resend failed messages | MEDIUM | MEDIUM | **P2** |
| Delivery report CSV export | MEDIUM | LOW | **P2** |
| Campaign cloning | LOW | LOW | **P2** |
| OAuth auto-refresh | HIGH | HIGH | **P2** |
| Real-time delivery progress | MEDIUM | HIGH | **P3** |
| Role-based access | LOW | MEDIUM | **P3** |
| Saved contact lists | MEDIUM | MEDIUM | **P3** |
| Advanced dashboard/trends | LOW | HIGH | **P3** |

**Priority key:**
- P1: Must have for launch — campaign send does not work without these
- P2: Should have — add after v1 proves the core loop
- P3: Nice to have — future consideration after product-market validation

## Competitor Feature Analysis

| Feature | Zalo's Built-in Campaign Tool | Infobip Broadcast | Our Approach |
|---------|-------------------------------|-------------------|--------------|
| **CSV upload** | Yes, with template parameter mapping | Yes, upload from file | CSV + Excel with live validation preview |
| **Template selection** | Yes, from ZBS templates | Yes, from Infobip template catalog | Read-only list from Zalo API (can't create templates) |
| **Scheduling** | Yes, set delivery time | Yes, scheduling + validity period | Schedule with timezone consideration |
| **Campaign list** | Basic (name, status, dates) | Broadcast history with status | Status timeline (draft→scheduled→sending→done) |
| **Delivery tracking** | Report download after "Hoàn tất" | Real-time via webhook | Webhook + poll hybrid (immediate + eventual consistency) |
| **Quota management** | Shown in ZBS Account dashboard | N/A (Infobip manages) | Display remaining daily quota + cost estimate before send |
| **Failover** | None (Zalo only) | SMS failover | Not in v1; ZBS send reliability is sufficient for our scale |
| **URL tracking** | No native CTA tracking | Yes, via Infobip shortening | Not in v1; depends on template having CTA with tracking |
| **Multi-tenant** | Single account | Multi-customer platform | No — purely internal single-OA tool |

## ZBS-Specific Feature Details

### Template Tag Behavior

**Critical for campaign setup:** Template tag determines routing, Business Box behavior, and delivery expectations.

| Tag | Type | Use Cases | Inbox | Cost (VND) |
|-----|------|-----------|-------|------------|
| Tag 1 | Transaction | Order confirmation, payment notification, shipping update | Main inbox (always) | ~200-300 |
| Tag 2 | Customer Care | Service update, appointment reminder, info confirmation | Main inbox (always) | ~200-300 |
| Tag 3 | Promotion | Marketing campaign, discount offer, after-sale | Business Box if no meaningful interaction | ~200-300 |

**Impact on features:**
- The UI **must show the template's tag** so users know if their promotional message might land in Business Box
- Transaction (Tag 1) messages should be visually distinguished — they have highest delivery priority
- When building campaign creation flow, consider showing a warning for Tag 3 promotions: "These may land in Business Box for users who haven't interacted with your OA"

### Quota Tiers

Zalo assigns daily quotas per OA based on sending quality:

| Tier | Daily Quota | Notes |
|------|-------------|-------|
| Tier 1 | 1,000 | Low quality |
| Tier 2 | 10,000 | |
| Tier 3 | 20,000 | Default |
| Tier 4 | 50,000 | |
| Tier 5 | Unlimited | High quality |

Our tool's scale (<1K/day) fits comfortably in Tier 1, but the **quota display feature must poll Zalo API** since quota can change daily based on delivery quality scores.

### Promotion (Tag 3) Per-User Limits

- Max **1 promotion message** per OA per user per day
- Max **30 promotion messages** per OA per user per month

**Feature implication:** The campaign creation UI should count how many Tag 3 messages each phone in the list has already received this day/month (requires tracking send history locally). For v1, display a warning but don't hard-block — the onus is on the operator.

### Webhook Events

Zalo provides webhooks for real-time event processing. The project needs these:

| Event | Why Needed | Priority |
|-------|------------|----------|
| `user_received_message` | Track delivery confirmation (core dashboard metric) | **HIGH** |
| `quota_change` | Detect quota updates without polling | MEDIUM |
| `template_status_change` | Know when templates are approved/rejected | LOW (users check Zalo UI) |
| `message_quality_change` | Alert if sending quality drops (affects future quota) | LOW |

The webhook receiver is listed as P2 because the MVP can work with just send-side status (sent/failed from API response). Delivery rate tracking becomes meaningful with webhook data.

### API Limitations Impacting Features

1. **Rate limits:** Zalo ZBS API has unspecified rate limits. For <1K/day, this is unlikely to be an issue, but the send module should implement throttling (e.g., 10 msg/s with configurable delay).

2. **No bulk send endpoint:** Each message is sent individually via API call. At <1K/day, this means at most ~1,000 API calls. The system should handle this with a queue/worker pattern rather than blocking the UI.

3. **Price per message:** ~200-300 VND/message depending on template type. The pre-send confirmation should show estimated cost. Note: UID sends are cheaper than phone sends.

4. **Development mode:** Zalo offers development mode for testing (sends only to OA admin). The tool should support this for testing campaigns before production sends.

## Sources

- [Infobip: Zalo ZBS Template Message types](https://www.infobip.com/docs/zalo/message-types) — HIGH confidence, official documentation
- [Zalo OA: ZBS Template Message guide](https://oa.zalo.me/home/documents/guides/zbs-template-message) — HIGH confidence, official Zalo documentation
- [ZBS Template Message API PDF](https://stc-cms-developers.zdn.vn/2025/12/ZBS_Template_Mesage_API_v1.pdf) — HIGH confidence, Zalo developer PDF
- [Zalo Business Solutions: Campaign tool guide](https://zalo.solutions/business-message/guidelines/huong-dan-su-dung-tinh-nang-gui-theo-chien-dich-khong-can-thong-qua-api) — HIGH confidence, official campaign tool guide
- [ZBS Pricing page](https://zalo.solutions/business-message/pricing) — HIGH confidence
- [Zalo OA: Quota quality check guide](https://zalo.solutions/blog/cach-kiem-tra-chat-luong-va-han-muc-gui-tin-hang-ngay-daily-quota-cua-oa-) — MEDIUM confidence (blog, but official Zalo source)
- [eTelecom: Get OA information](https://docs.etelecom.vn/api-etelecom-english/api-integration/zalo-cloud/zalo-cloud-api/get-oa-information) — MEDIUM confidence (partner docs, corroborates API details)
- [OMN1: ZBS Template Message overview](https://omn1solution.com/en/news/zbs-template-message-the-latest-update-to-zalo-business-solution-s-enterprise-messaging-solution) — LOW confidence (partner blog, but aligns with official docs)

---
*Feature research for: ZaloMKT - Zalo OA Bulk Messaging Platform*
*Researched: 2026-05-28*
