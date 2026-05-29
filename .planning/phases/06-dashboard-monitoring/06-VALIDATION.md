---
phase: 06
slug: dashboard-monitoring
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-05-29
---

# Phase 6 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust `cargo test` (backend) + TypeScript `tsc --noEmit` (frontend) |
| **Config file** | `src-tauri/Cargo.toml` / `tsconfig.json` |
| **Quick run command** | `cargo test -p zalomkt_lib 2>&1 | tail -20` |
| **Full suite command** | `cargo test -p zalomkt_lib && npx tsc --noEmit` |
| **Estimated runtime** | ~120 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test -p zalomkt_lib 2>&1 | tail -20`
- **After every plan wave:** Run `cargo test -p zalomkt_lib && npx tsc --noEmit`
- **Before `/gsd-verify-work`:** Full suite must be green
- **Max feedback latency:** 120 seconds

---

## Per-task Verification Map

| task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 06-01-01 | 01 | 1 | DASH-01, DASH-03, DASH-08 | rust unit | `cargo test dashboard 2>&1 | grep -E "(PASS|FAIL|test result)"` | ✅ | ⬜ pending |
| 06-01-02 | 01 | 1 | DASH-03 | tsc check | `npx tsc --noEmit 2>&1` | ✅ | ⬜ pending |
| 06-02-01 | 02 | 1 | DASH-01, DASH-02, DASH-04, DASH-07, DASH-08 | tsc check | `npx tsc --noEmit 2>&1` | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `src-tauri/src/dashboard/models.rs` — DashboardStats, DeliveryTrendPoint, filter types
- [ ] `src-tauri/src/dashboard/handler.rs` — SQL query functions with tests
- [ ] `src-tauri/src/dashboard/mod.rs` — Module declarations

*If none: "Existing infrastructure covers all phase requirements."*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Stat cards show real aggregate data | DASH-01 | Requires running app with database containing campaign data | Launch app, navigate to Dashboard, verify stat card numbers match actual campaign data |
| Delivery rate chart renders correctly with 7d/30d/All toggles | DASH-03 | Visual chart rendering requires browser/WebView | Click each time range toggle, verify chart updates and renders correct date range |
| Filter bar filters campaign list correctly | DASH-02 | Interactive DOM requires full app context | Select status chips, date range, type campaign name — verify campaign list updates correctly |
| CSV export downloads correct files | DASH-07 | File download requires browser APIs | Click Export > Summary CSV, verify file downloads with correct name and content |
| Quality warning banner appears/disappears | DASH-08 | Depends on yesterday's message data in DB | With low report rate data in DB, verify banner appears; dismiss and verify it goes away |
| Quota progress bar shows correct color | DASH-04 | Visual color rendering | Check green (>50%), amber (20-50%), red (<20%) color states based on quota consumption |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** {pending / approved YYYY-MM-DD}
