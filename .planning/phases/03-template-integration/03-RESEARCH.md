# Phase 3: Template Integration — Research

**Date:** 2026-05-29
**Status:** Complete

## ZBS Template Message API

### Context

Starting January 1, 2026, Zalo Business Solutions consolidated ZNS (Zalo Notification Service) and UID-based messaging into **ZBS Template Message** — a unified enterprise messaging solution. All existing phase plans reference this new unified API.

### Template Listing Endpoint

| Property | Value |
|----------|-------|
| **Method** | GET |
| **URL** | `https://openapi.zalo.me/v3.0/oa/message/template` |
| **Auth** | `access_token` header (same OAuth token as existing OA API) |
| **Response format** | JSON with `data`, `error`, `message` fields |

#### Request Example
```
GET https://openapi.zalo.me/v3.0/oa/message/template
Header: access_token: {oa_access_token}
```

#### Response Shape
```json
{
  "data": [
    {
      "template_id": "123456",
      "template_name": "Order Confirmation",
      "tag": "transaction",
      "template_type": "text",
      "params": [
        { "name": "customer_name", "param_type": "string", "desc": "Tên khách hàng", "optional": false },
        { "name": "order_id", "param_type": "string", "desc": "Mã đơn hàng", "optional": false },
        { "name": "total", "param_type": "number", "desc": "Tổng tiền", "optional": false }
      ],
      "preview_url": "https://...",
      "status": "active",
      "is_uid_template": 0
    }
  ]
}
```

### Key Findings

**Plan validation:** The existing Plan 01 (`sync.rs`) already uses the correct endpoint `GET https://openapi.zalo.me/v3.0/oa/message/template` with the `access_token` header. This matches the actual ZBS API specification.

**Template tags confirmed:**
| Tag Value | Classification | Use |
|-----------|---------------|-----|
| `transaction` | Tag 1 — Transaction | Order confirmations, booking alerts, payment reminders |
| `cskh` | Tag 2 — Customer Care | Support responses, service updates |
| `promotion` | Tag 3 — Promotion | Marketing campaigns, after-sales offers |

**Parameter structure confirmed:**
- Each template has a `params` array of objects with `name`, `param_type`, `desc`, `optional` fields
- The plan's Rust models (`TemplateParam` with `name`, `param_type`, `desc`, `optional`) match the API

**Authentication:**
- Uses the same OA access token pattern already implemented in Phase 1 (`OAuthManager::ensure_valid_token()`)
- The existing `ZaloApiClient` pattern with 401 retry will work for template API calls
- No separate API key or credential needed — same OA OAuth flow

**Response error handling:**
- Same error code pattern as existing `get_oa_info` (`error: -201` for token issues)
- Existing retry logic in `ZaloApiClient` can be reused

### Validation Strategy

**Verification approach:**
1. **Unit tests** — Mock Zalo API response, verify template parsing and DB upsert
2. **Integration tests** — Test `get_templates` with tag filtering and `get_contact_lists`
3. **Compilation checks** — `cargo build` and `npx tsc --noEmit` must pass
4. **End-to-end** — Manual: sync templates from Zalo API and verify display in UI

**No new external service configuration needed:**
- Existing Zalo OA token covers template API access
- No additional ZBS-specific API keys required
- Template API uses same `openapi.zalo.me` domain as existing `getoa` endpoint

### Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| Template list pagination | Might return partial results for OAs with many templates | Check API docs for pagination; implement page fetching if needed |
| Per-OA template availability varies | Some OAs may have 0 templates | Handle empty state gracefully in frontend |
| API rate limits on template listing | Frequent sync could hit limits | Sync only on-demand (manual button), not auto-poll |
| `status` field values unknown | Other statuses besides "active" may exist | Map unknown statuses gracefully in frontend |

### Existing Patterns (from Phase 1 & 2)

**Rust module structure** (references from Phase 2 SUMMARY):
- `src-tauri/src/templates/mod.rs` — Module declaration
- `src-tauri/src/templates/models.rs` — Data models
- `src-tauri/src/templates/sync.rs` — Zalo API fetch + DB sync
- `src-tauri/src/templates/handler.rs` — Business logic
- `src-tauri/src/commands/templates_commands.rs` — Tauri commands

**Key dependency**: `src-tauri/src/zalo/api_client.rs` — Already has `reqwest::Client` + `OAuthManager` + 401 retry pattern. Template sync should use the same pattern, not create a separate HTTP client.

### Research Verdict

**✅ Plans are valid.** The existing Plan 01 and Plan 02 correctly implement the ZBS Template Message API. Key implementation details confirmed:
- Endpoint URL is correct
- Auth pattern matches existing implementation
- Response model matches planned Rust structs
- Tag values match planned filter UI
- Parameter type system matches planned mapping UX

---

*Research completed: 2026-05-29*
*Phase: 03-template-integration*
