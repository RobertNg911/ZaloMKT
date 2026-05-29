---
phase: 2
slug: contact-import
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-05-29
---

# Phase 2 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in (`cargo test`) + TypeScript (`tsc --noEmit`) |
| **Config file** | `src-tauri/Cargo.toml` (Rust deps), `tsconfig.json` (TS) |
| **Quick run command** | `cd src-tauri && cargo test 2>&1 | Select-String -Pattern "FAILED\|error"` |
| **Full suite command** | `cd src-tauri && cargo test 2>&1 | Select-String -Pattern "FAILED" -NotMatch` then `cd .. && npx tsc --noEmit` |
| **Estimated runtime** | ~60 seconds (Rust compile + test) |

---

## Sampling Rate

- **After every task commit:** Run `cargo test` for Rust tests
- **After every plan wave:** Run `cargo test` + `npx tsc --noEmit`
- **Before `/gsd-verify-work`:** Full suite must be green
- **Max feedback latency:** 60 seconds

---

## Per-task Verification Map

| task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 02-01-01 | 01 | 1 | CONT-01, CONT-02, CONT-03 | unit+integration | `cd src-tauri && cargo test import 2>&1 | Select-String -Pattern "FAILED\|error"` | ❌ W0 | ⬜ pending |
| 02-01-02 | 01 | 1 | CONT-04, CONT-05 | unit | `cd src-tauri && cargo test dedup 2>&1 | Select-String -Pattern "FAILED\|error"` | ❌ W0 | ⬜ pending |
| 02-01-03 | 01 | 1 | CONT-06, CONT-07 | unit+integration | `cd src-tauri && cargo test blacklist 2>&1 | Select-String -Pattern "FAILED\|error"` | ❌ W0 | ⬜ pending |
| 02-02-01 | 02 | 2 | CONT-01, CONT-02 | manual (UI) | `cd src-tauri && cargo build 2>&1 | Select-String -Pattern "error" -NotMatch` | ❌ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `src-tauri/src/contacts/import.rs` — stubs for import parsing functions
- [ ] `src-tauri/src/contacts/normalize.rs` — phone normalization functions + tests
- [ ] `src-tauri/src/contacts/handler.rs` — dedup, blacklist check, DB insert logic + tests

*Existing infrastructure covers test harness: `cargo test` is already configured.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Import wizard flow (step-by-step) | CONT-01, CONT-02 | Visual UI interaction — file dialog, preview table, confirm button | Launch app, navigate to Contacts, click Import, select CSV/XLSX, verify preview renders, confirm import |
| Blacklist management UI | CONT-06 | Visual UI interaction — tabs, manual entry, one-click removal | Navigate to Blacklist tab, add number manually, verify it shows, remove it, verify removal |
| Column auto-detection | CONT-01 | Visual feedback — user must verify detected headers map correctly | Upload CSV with Vietnamese headers, verify phone column auto-detected |
| Import summary display | CONT-01 | Visual UI — summary card with counts | After import, verify summary shows correct imported/skipped/duplicate counts |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 60s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
