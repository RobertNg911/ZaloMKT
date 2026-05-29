---
phase: 3
slug: template-integration
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-05-29
---

# Phase 3 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust: `cargo test` (built-in) / Frontend: `npx tsc --noEmit` |
| **Config file** | `Cargo.toml` (dev-dependencies) / `tsconfig.json` |
| **Quick run command** | `cargo test --package zalomkt_lib --lib templates::` |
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
| 03-01-01 | 01 | 1 | TMPL-01 | unit | `cargo test --package zalomkt_lib --lib templates::` | ❌ W0 | ⬜ pending |
| 03-01-02 | 01 | 1 | TMPL-02 | compile | `cargo build` | ✅ | ⬜ pending |
| 03-02-01 | 02 | 2 | TMPL-01, TMPL-02 | compile | `npx tsc --noEmit` | ✅ | ⬜ pending |
| 03-02-02 | 02 | 2 | TMPL-03, TMPL-04 | compile | `npx tsc --noEmit` | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `src-tauri/src/templates/tests/` — test stub directory for template module
- [ ] Test fixtures: sample Zalo API response JSON files for mock tests
- [ ] Rust test framework already in Cargo.toml (no new deps needed)

*If none: "Existing infrastructure covers all phase requirements."*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Template sync from live Zalo API | TMPL-01 | Requires active OA token and internet | Open app → Navigate to Templates → Click "Sync Templates" → Verify templates appear in table |
| Drag-and-drop parameter mapping | TMPL-03 | Visual interaction, hard to automate in headless CI | Select template → Select contact list → Drag column onto param slot → Verify visual feedback |
| Live preview rendering | TMPL-04 | Visual rendering, hard to assert correctness programmatically | Map all params → Verify preview panel shows rendered text with sample data values |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 60s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
