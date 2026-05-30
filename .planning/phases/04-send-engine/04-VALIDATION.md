---
phase: 4
slug: send-engine
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-05-29
---

# Phase 4 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust: `cargo test` (built-in) / Frontend: `npx tsc --noEmit` |
| **Config file** | `Cargo.toml` (dev-dependencies) / `tsconfig.json` |
| **Quick run command** | `cargo test --package zalomkt --lib campaigns:: -q` |
| **Full suite command** | `cargo test && npx tsc --noEmit` |
| **Estimated runtime** | ~60 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test`
- **After every plan wave:** Run `cargo test && npx tsc --noEmit`
- **Before `/gsd-verify-work`:** Full suite must be green
- **Max feedback latency:** 60 seconds

---

## Per-task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 04-01-01 | 01 | 1 | CAMP-01 | unit | `cargo test compose_campaign_creates_campaign -q` | ❌ W0 | ⬜ pending |
| 04-01-01 | 01 | 1 | CAMP-01 | unit | `cargo test compose_campaign_links_template -q` | ❌ W0 | ⬜ pending |
| 04-01-02 | 01 | 1 | CAMP-02 | unit | `cargo test quota_info_parsed_correctly -q` | ❌ W0 | ⬜ pending |
| 04-01-02 | 01 | 1 | CAMP-02 | unit | `cargo test quota_estimate_matches_contacts -q` | ❌ W0 | ⬜ pending |
| 04-01-03 | 01 | 1 | CAMP-03 | integration | `cargo test send_queue_processes_all_contacts -q` | ❌ W0 | ⬜ pending |
| 04-01-03 | 01 | 1 | CAMP-04 | integration | `cargo test campaign_transitions_to_sending -q` | ❌ W0 | ⬜ pending |
| 04-01-03 | 01 | 1 | CAMP-04 | integration | `cargo test campaign_completed_on_all_success -q` | ❌ W0 | ⬜ pending |
| 04-01-03 | 01 | 1 | CAMP-04 | integration | `cargo test campaign_partial_on_mixed_results -q` | ❌ W0 | ⬜ pending |
| 04-01-03 | 01 | 1 | CAMP-04 | integration | `cargo test campaign_failed_on_all_failure -q` | ❌ W0 | ⬜ pending |
| 04-01-04 | 01 | 1 | CAMP-05 | integration | `cargo test campaign_list_sorted_by_date -q` | ❌ W0 | ⬜ pending |
| 04-01-04 | 01 | 1 | CAMP-05 | integration | `cargo test campaign_list_includes_counts -q` | ❌ W0 | ⬜ pending |
| 04-01-05 | 01 | 1 | CAMP-06 | unit | `cargo test error_144_maps_to_daily_quota -q` | ❌ W0 | ⬜ pending |
| 04-01-05 | 01 | 1 | CAMP-06 | unit | `cargo test error_201_maps_to_invalid_token -q` | ❌ W0 | ⬜ pending |
| 04-02-01 | 02 | 2 | CAMP-01 | compile | `npx tsc --noEmit` | ❌ W0 | ⬜ pending |
| 04-02-02 | 02 | 2 | CAMP-02 | compile | `npx tsc --noEmit` | ❌ W0 | ⬜ pending |
| 04-02-03 | 02 | 2 | CAMP-03, CAMP-04 | compile | `npx tsc --noEmit` | ❌ W0 | ⬜ pending |
| 04-02-03 | 02 | 2 | CAMP-05 | compile | `npx tsc --noEmit` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `src-tauri/src/campaigns/` — module directory with mod.rs, models.rs, queue.rs, handler.rs, error_codes.rs
- [ ] `src-tauri/src/commands/campaigns_commands.rs` — Tauri command handlers
- [ ] `src/types/campaigns.ts` — TypeScript type definitions
- [ ] `src/lib/campaigns.ts` — Frontend API invoke wrappers
- [ ] Test fixtures: sample Zalo API send response JSON for mock tests

*Existing infrastructure covers all phase requirements — no new test framework installs needed.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Campaign compose form | CAMP-01 | Visual form interaction, hard to automate in headless CI | Open app → Campaigns → Click "New Campaign" → Fill form → Verify campaign appears in list |
| Send campaign confirmation dialog | CAMP-02 | Visual quota display check | Compose campaign → Verify quota and cost estimate shown before send |
| Campaign send progress | CAMP-03 | Real-time progress bar, visual UX | Start sending → Verify progress bar updates every 2s → Campaign shows final status |
| Error messages display | CAMP-06 | Visual text rendering in campaign detail | Check campaign detail for human-readable Vietnamese error on failed contacts |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 60s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
