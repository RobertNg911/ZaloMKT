# Requirements: ZaloMKT

**Defined:** 2026-05-28
**Core Value:** Send ZBS template messages to a phone number list reliably, track which messages were delivered, and manage campaigns without manual per-message work.

## v1 Requirements

Requirements for initial release. Each maps to roadmap phases.

### Authentication & OAuth

- [x] **AUTH-01**: User can log in to the app with local credentials (session-based)
- [x] **AUTH-02**: User can connect Zalo OA via OAuth authorization code flow
- [x] **AUTH-03**: OA access token is stored encrypted (OS-level via Tauri)
- [x] **AUTH-04**: User can manually refresh OA access token
- [x] **AUTH-05**: App displays OA connection status (connected/expired/disconnected)

### Contact Management

- [ ] **CONT-01**: User can import phone numbers from CSV file with preview
- [ ] **CONT-02**: User can import phone numbers from Excel (.xlsx) file with preview
- [ ] **CONT-03**: Phone numbers are auto-normalized (84xxx/0xxx/+84xxx → standard format)
- [ ] **CONT-04**: Duplicate phone numbers within a file are detected and flagged
- [ ] **CONT-05**: Duplicate phone numbers against existing contacts are detected
- [ ] **CONT-06**: User can manage a blacklist of excluded phone numbers
- [ ] **CONT-07**: Blacklist is enforced before every send

### Template Management

- [x] **TMPL-01**: App fetches and displays ZBS template list from Zalo API
- [x] **TMPL-02**: Each template shown with name, tag (transaction/CSKH/promotion), status, params
- [x] **TMPL-03**: User can map CSV columns to template parameters via visual UI
- [x] **TMPL-04**: User can preview template with sample data before sending

### Campaign Management

- [x] **CAMP-01**: User can compose a campaign (name + template + contact list + params)
- [x] **CAMP-02**: App displays quota usage and cost estimate before sending
- [x] **CAMP-03**: User can send campaign immediately to selected contact list
- [x] **CAMP-04**: Campaign status is tracked (draft → sending → completed / partial / failed)
- [x] **CAMP-05**: Campaign history is listed with status, date, sent/failed counts
- [x] **CAMP-06**: Error messages from Zalo API are mapped to human-readable text
- [x] **CAMP-07**: User can schedule a campaign for future date/time (with timezone)
- [x] **CAMP-08**: Scheduling runs in background via system tray, even when app is minimized
- [x] **CAMP-09**: User can save a campaign as draft and resume later
- [x] **CAMP-10**: User can clone an existing campaign as a new draft
- [x] **CAMP-11**: User can resend failed messages from a campaign (preserving original params)

### Dashboard & Monitoring

- [x] **DASH-01**: Dashboard shows total sent, failed, and delivered counts
- [x] **DASH-02**: Campaign list is filterable by status and date range
- [x] **DASH-03**: Delivery rate chart over time (via Recharts)
- [x] **DASH-04**: Remaining daily quota is displayed
- [x] **DASH-05**: Delivery webhooks from Zalo are received and processed
- [x] **DASH-06**: Webhook events update per-message delivery status (sent → delivered)
- [x] **DASH-07**: Delivery report can be exported as CSV
- [x] **DASH-08**: Quality/report rate indicator shown to warn before sending

### System

- [x] **SYS-01**: App minimizes to system tray, continues running background scheduling
- [x] **SYS-02**: OAuth auto-refresh runs hourly to prevent token expiry
- [x] **SYS-03**: App stores all data locally in SQLite database

## v2 Requirements

Deferred to future release. Tracked but not in current roadmap.

### Multi-User & Access Control

- **ACL-01**: Role-based access (admin vs viewer vs sender)
- **ACL-02**: Multiple local user accounts

### Advanced Contact Management

- **CONT-08**: Saved reusable contact lists
- **CONT-09**: Merge/intersect contact lists
- **CONT-10**: Phone number health check before send

### Advanced Operations

- **CAMP-12**: Pre-send dry run (estimate count, cost, quota impact without sending)
- **CAMP-13**: Recurring campaigns (daily/weekly/monthly)

## Out of Scope

Explicitly excluded. Documented to prevent scope creep.

| Feature | Reason |
|---------|--------|
| Multi-OA management | Single OA per app instance; multiple instances for multiple OAs |
| Template creation/editing UI | Templates must be pre-approved via Zalo's interface |
| Auto-retry on send failure | Manual "resend failed" only — prevents double-send and quota overuse |
| Full CRM (profiles, tags, segments) | Scope creep; this is a campaign sending tool, source of truth remains in CRM |
| Chatbot / auto-responder | One-way bulk send tool; separate tool for two-way communication |
| Zalo personal account automation | Against Zalo ToS, high ban risk |
| SMS/Email failover channel | Focus on Zalo reliability |
| A/B testing | 1K/day scale too small for statistical significance |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| AUTH-01 | Phase 1 | Complete |
| AUTH-02 | Phase 1 | Complete |
| AUTH-03 | Phase 1 | Complete |
| AUTH-04 | Phase 1 | Complete |
| AUTH-05 | Phase 1 | Complete |
| CONT-01 | Phase 2 | Pending |
| CONT-02 | Phase 2 | Pending |
| CONT-03 | Phase 2 | Pending |
| CONT-04 | Phase 2 | Pending |
| CONT-05 | Phase 2 | Pending |
| CONT-06 | Phase 2 | Pending |
| CONT-07 | Phase 2 | Pending |
| TMPL-01 | Phase 3 | Complete |
| TMPL-02 | Phase 3 | Complete |
| TMPL-03 | Phase 3 | Complete |
| TMPL-04 | Phase 3 | Complete |
| CAMP-01 | Phase 4 | Complete |
| CAMP-02 | Phase 4 | Complete |
| CAMP-03 | Phase 4 | Complete |
| CAMP-04 | Phase 4 | Complete |
| CAMP-05 | Phase 4 | Complete |
| CAMP-06 | Phase 4 | Complete |
| CAMP-07 | Phase 7 | Complete |
| CAMP-08 | Phase 7 | Complete |
| CAMP-09 | Phase 7 | Complete |
| CAMP-10 | Phase 7 | Complete |
| CAMP-11 | Phase 7 | Complete |
| DASH-01 | Phase 6 | Complete |
| DASH-02 | Phase 6 | Complete |
| DASH-03 | Phase 6 | Complete |
| DASH-04 | Phase 6 | Complete |
| DASH-05 | Phase 5 | Complete |
| DASH-06 | Phase 5 | Complete |
| DASH-07 | Phase 6 | Complete |
| DASH-08 | Phase 6 | Complete |
| SYS-01 | Phase 1 | Complete |
| SYS-02 | Phase 1 | Complete |
| SYS-03 | Phase 1 | Complete |

**Coverage:**
- v1 requirements: 38 total
- Mapped to phases: 38 ✓
- Unmapped: 0

---
*Requirements defined: 2026-05-28*
*Last updated: 2026-05-28 after initial definition*
