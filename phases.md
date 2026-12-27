# KoshOS — phases.md (Gate 5 draft v0.1)

Status: **Phase 0 approved by the owner on 2026-12-27 ("Approve Phase 0 with the defaults"). Later phases remain PROPOSED.** Revision 2 (same day) re-baselines for the owner's Gate 5 answers: one-counter pilot, owner-device sync through the cloud (Supabase), no fixed date. Dependency-based roadmap built from `PRD.md`, `TRD.md` and `design.md`. It replaces V1's 18-week idea, which the master prompt itself declares unapproved. Phase numbers here supersede the V1 labels (Phase 0–5) and the "Phase 4" references in earlier drafts (corrected in this revision). Execution procedure, risk register and review-board findings are in `implementation_plan.md`; this file holds sequencing, effort, acceptance and traceability.

## 1. How the estimates were made (read before trusting any number)

- Unit: **person-week (pw)** = one week of one engineer fluent in Rust, TypeScript and React. Three values per phase: **L** (things go well), **M** (likely), **H** (typical setbacks). They are my judgement from the scope in `PRD.md`/`TRD.md` (`INFERRED`); **no team velocity, no prototype and no pilot data exist yet.** The Phase 0 spikes will replace guesses with measurements, and this file must be re-estimated at the end of Phase 0.
- Included: implementation, automated tests, documentation, review, bug fixing within the phase. AI-assisted coding is **not** assumed to reduce effort until measured.
- Excluded: external lead times (§6), the store's calendar time for parallel running, mobile P1 beyond Phase 7, and P2 items.
- Owner answers (Gate 5): team is **the owner directing plus Claude**, **no fixed pilot date** (plan by gates, not dates), cloud on Supabase (TRD D-15). The store network is still unknown (U-03). Because real throughput of this setup is unmeasured, it is scheduled as **1 engineer** until Phase 0 measures actual velocity; §3 still shows other team sizes for comparison.

## 2. Phases and dependencies

```
P0 Foundations ──► P1 Core domain & local store ──► P2 Counter POS slice ──┐
      │                         │                                           ├─► P4 Cloud sync & owner devices ─► P5 Pilot readiness ─► [Gate P: pilot go-live]
      └── S-02/S-03/S-05/S-06 ──┘                    P3 Back-office ops ────┘                                                   │
 Parallel from P0: design mock-ups, accountant/CA validation, hardware procurement              P6 P1 operations ◄───────────────┤
                                                                                                P7 Cloud, Web, Mobile ◄──────────┘ ─► P8 Commercial release
```
P3 can start once P1 delivers lots, ledger and posting, and runs in parallel with P2 on a second engineer. P4 needs P2's event emission and P3's document types. P6 and P7 need pilot learning; P7 can start earlier if a second team exists.

| Phase | Name | Effort L / M / H (pw) | Gate to leave |
|---|---|---|---|
| P0 | Foundations and de-risking | 7 / 11 / 17 | Spikes S-01, S-02, S-03 pass; re-estimate; owner approves P1 |
| P1 | Core domain and local store | 8 / 12 / 18 | Vectors and fault-injection green; accountant has the posting matrix |
| P2 | Counter POS slice | 12 / 18 / 26 | Cashier trial on pilot hardware; performance baseline |
| P3 | Back-office operations | 12 / 18 / 26 | Accountant reviews books output; CA reviews invoice layout |
| P4 | Cloud sync and owner devices (counter ↔ Supabase ↔ owner devices) | 12 / 18 / 26 | Replay/idempotency tests, tenant isolation suite, variance workflow pass |
| P5 | Pilot readiness and parallel run | 8 / 12 / 18 (+ store calendar time) | Gate P checklist signed |
| | **Total to pilot go-live** | **59 / 89 / 131** | |
| P6 | P1 operations, incl. store hub and multi-counter | 26 / 39 / 58 | |
| P7 | Full Web Admin, Flutter owner app, hardening | 10 / 16 / 26 | |
| P8 | Commercial release | 6 / 10 / 16 | |

## 3. Calendar scenarios to pilot go-live (P0–P5)

Calendar weeks = pw ÷ (engineers × 0.8 productive fraction × team efficiency). Efficiency factors (1 engineer 1.0, 2 → 0.9, 3 → 0.85, 4 → 0.8, 6 → 0.75) are assumptions for coordination overhead, not data.

| Engineers | Optimistic (L) weeks | Likely (M) weeks | Pessimistic (H) weeks |
|---|---|---|---|
| 1 | 74 | 111 | 164 |
| 2 | 41 | 62 | 91 |
| 3 | 29 | 44 | 64 |
| 4 | 23 | 35 | 51 |
| 6 | 16 | 25 | 36 |

Reading: V1's 18 weeks is reachable only with about six engineers and optimistic effort, and it still excludes external lead times. With one engineer (the stated setup) the likely case is about 108 weeks (roughly two years); how much AI-assisted implementation shortens this is unmeasured, and Phase 0 should measure it. The cheapest way to move the date is cutting scope (§7), not adding people late.

## 4. Phase definitions

### P0 — Foundations and de-risking
- **Goal:** prove the risky technical bets before committing the design.
- **Scope:** repository and CI; `contracts/` and `vectors/` skeleton; `kosh-core` native+WASM build (S-01); Tauri v2 on Windows with encrypted SQLite, key wrap, installer and signed-update check (S-02); desktop E2E harness (S-03); ESC/POS and scale simulators; design-token pipeline; first mock-ups of SCR-05, 07, 09, 24, 32, 04; baseline measurements on the pilot-class PC (S-07) and, if devices are available, S-05/S-06. Start accountant and CA engagement with the posting matrix and rounding rules.
- **Dependencies:** a Windows machine or Windows CI runner; the pilot-class PC; owner decisions O-01..O-07 confirmed; ideally U-03, U-04, U-14 answered.
- **Deliverables:** spike reports with numbers; decision updates to D-01, D-13, D-07; revised estimates; CI running on Linux and Windows; mock-ups.
- **Skills (planned, instructions not yet read):** `frontend-design`, `design-taste-frontend` for mock-ups; `architecture-diagram` for diagrams; `run` to launch apps; third-party `ui-ux-pro-max` only after the owner approves installing it and its skill files are read.
- **Risks:** WASM/FFI build pain (S-01); Windows signing certificate lead time; no Windows environment; hardware not available.
- **Testing:** spike acceptance tests only; no product code is shipped.
- **Acceptance:** S-01 identical results on all vectors natively and in WASM; S-02 encrypted DB opens after reboot, installer works, update with a bad signature is refused; S-03 scripted checkout runs unattended on Windows.
- **Exit:** re-estimated `phases.md`; owner approval of P1; or a documented fallback (e.g. D-01 option c) if a spike fails.

### P1 — Core domain and local store
- **Goal:** a correct, tested rules engine and database with no UI.
- **Scope:** `kosh-core` (money, units, rounding, tax, lots/FEFO/FIFO, posting, series); `kosh-store` (SQLite schema and migrations, SQLCipher, backup/restore, integrity checks, append-only and balance constraints, audit chain); sale/return/cancel/receipt/adjustment transactions; chart-of-accounts seed; fault-injection harness.
- **Dependencies:** P0 exit.
- **Deliverables:** crate APIs, golden vectors for tax, rounding, units, costing, posting; schema; backup tool; fault-injection results.
- **Skills:** `code-review`, `security-review` on crypto and key handling; `simplify`; third-party `superpowers` (TDD, debugging) after approval.
- **Risks:** rounding/tax rules wrong until the CA reviews; costing edge cases; schema churn later.
- **Testing:** unit and vector tests, SQLite constraint tests, ≥1,000 kill-during-commit runs with zero partial sales, journal-balance property tests.
- **Acceptance:** every PRD item mapped to Phase 1 in §8 passes; trial balance balances over randomised sale/return/adjust sequences; vectors identical native vs WASM.
- **Exit:** posting matrix and rounding policy delivered to the accountant/CA; P2 start approved.

### P2 — Counter POS slice
- **Goal:** a cashier can bill a real day's mix of transactions on one counter, offline.
- **Scope:** Tauri app shell and status strip; login and PIN; POS screen, tender, hold/recall, returns, void, discounts and approvals, shifts and cash drawer; receipt and print queue; scanner, scale and printer integration; hardware diagnostics; roles and approvals; audit; shortcut map; accessibility baseline.
- **Dependencies:** P1; real devices or simulators; U-04/U-05.
- **Deliverables:** installable Windows build for one counter; hardware setup screen; tested-device list v1.
- **Skills:** `frontend-design`, `design-taste-frontend`, `emil-design-eng` (restraint, not decoration); `run`; `code-review`; Playwright for UI flows.
- **Risks:** webview latency vs 50 ms target; printer/scale variance; cashier acceptance of the shortcut map.
- **Testing:** E2E for W1–W4, W9; performance protocol of `TRD.md` §12 on the pilot PC; hardware tests; usability test with ≥5 cashiers.
- **Acceptance:** POS-001/002/024 measured and reported against targets (pass or documented miss with remediation); no partial sale in fault injection; keyboard-only checkout possible.
- **Exit:** performance report and usability findings reviewed by the owner.

### P3 — Back-office operations
- **Goal:** stock, purchasing, credit and the books work end to end.
- **Scope:** product master and units UI; locations; receiving with batch/expiry/free quantity; supplier invoices and payments; adjustments, counts, expiry report; customers and Khata; ledgers, day book, trial balance; day close; core reports; consent fields; accountant-ready outputs; invoice/receipt layout for CA review.
- **Dependencies:** P1; shares UI shell from P2 (can start on a second engineer after P1).
- **Deliverables:** Backoffice screens SCR-10–21, 24, 26–28, 34, 37 (P0 parts); valuation and ageing reports.
- **Skills:** `frontend-design` for dense grids; `xlsx`/`docx` skills for sample exports and accountant packs; `code-review`.
- **Risks:** grid usability; costing policy not signed off; scope growth in reports.
- **Testing:** integration and DB tests for postings and lots; E2E for W5, W6, W8; reconciliation tests (stock valuation = Σ lots; trial balance).
- **Acceptance:** accountant reviews posting output on sample data; stock valuation reconciles to the ledger; Khata balance equals ledger entries always.
- **Exit:** accountant sign-off on the posting matrix (or recorded changes); CA comments on the layout.

### P4 — Cloud sync and owner devices
- **Goal:** the counter and every owner device converge through the cloud, safely, with the counter still trading offline.
- **Scope:** Supabase project (only after the owner approves plan, region and spend); S-04 spike first; sync gateway (event ingest with device-sequence idempotency, `kosh-core` re-validation, quarantine); tenant isolation with RLS and composite keys; device pairing and revocation; downstream pull of master data and read models; owner edits flowing to the counter; variance cases for conflicts between counter sales and owner-device adjustments/counts; Sync centre; clock-skew rules; minimal owner browser view (sales, stock, dues, approvals) usable on a phone; cloud backup upload.
- **Dependencies:** P2 events, P3 documents; D-15 confirmed; Supabase account approval; internet characteristics of the store (still unknown).
- **Deliverables:** gateway service, Supabase schema and RLS policies, replay simulator, tenant-isolation test suite, owner browser view, staged W7 drill (counter vs owner-device).
- **Skills:** `security-review`; `code-review`; `supabase:supabase-postgres-best-practices` as Postgres guidance only; third-party `superpowers` debugging workflows after approval.
- **Risks:** Supabase cost/region/limits (R16); pooler constraints; offline-edit conflicts; owner-device security (lost phone).
- **Testing:** replay ×100, out-of-order, gaps, interrupted sync, device revoked while offline, cross-tenant read/write/jobs/export, long offline soak, W7 drill.
- **Acceptance:** SYN-002/003/004/006/008/010, STF-005, SEC-001 pass; zero duplicated financial effects in replay; all cross-tenant tests negative.
- **Exit:** owner reviews the drill record.

### P5 — Pilot readiness and parallel run
- **Goal:** the store can adopt KoshOS safely.
- **Scope:** migration tooling and reconciliation (needs U-07); onboarding wizard; backup/restore drill on a clean machine; hardware calibration on the store's devices; signed installer and update flow; training material and sessions; Hindi/UI language work as decided (U-09); accessibility pass; performance tuning; support runbook; CA/accountant validation of invoice, rounding and postings; two-week parallel run beside the old system.
- **Dependencies:** P4; store access; code-signing certificate; accountant and CA time.
- **Deliverables:** pilot release candidate; reconciliation report; runbooks; tested-device list v2; `project_state.md` evidence log.
- **Skills:** `code-review`, `security-review` release pass; `docx`/`pdf` for training and runbooks.
- **Risks:** data quality in the old system; store staff availability; unresolved CA comments; hardware surprises.
- **Testing:** UAT scripts, parallel-run daily reconciliation, restore drill, full regression, load soak at expected peak, installer upgrade/rollback.
- **Acceptance (Gate P):** PRD §8 success measures 1–8 recorded with evidence; no open S1 defects; owner and accountant sign-off; rollback plan rehearsed.
- **Exit:** owner decision to go live; post-go-live support schedule agreed.

### P6 — P1 operations
- **Goal:** the procurement, promotion and reporting depth that competes with established products.
- **Scope:** store hub, LAN sync and multi-counter operation (TRD §7.7, POS-022, SYN-007); purchase orders, partial/multiple receipts, three-way match, landed cost, purchase returns and debit notes, purchase schemes; promotion engine; loyalty with offline budgets; reminders (WhatsApp/SMS via authorised provider, consent); P&L and balance sheet; blind/cycle counts; label printing; period locks; expenses; accountant exports; composition mode; owner dashboard; licensing/activation; onboarding training mode.
- **Dependencies:** pilot feedback; U-13, U-08, U-11.
- **Skills:** as P3; `design-taste-frontend` and `animate` for owner views; `dataviz` for charts.
- **Risks:** scope sprawl; provider contracts; accounting standard review.
- **Acceptance:** each PRD P1 row's verification passes; accountant reviews P&L/BS; promotion golden vectors green.

### P7 — Cloud, Web Admin and mobile
- **Goal:** multi-tenant cloud, remote visibility and owner mobile experience.
- **Scope:** full Web Admin, Flutter owner app (Android/iOS), reports read models at scale, notifications, security hardening, tenant export/retention, webhook signing (core cloud, gateway, RLS and pairing are already in P4).
- **Dependencies:** P4 protocol; D-05/D-06/D-15 decisions; Supabase plan, region and spend approved by the owner (no project exists yet).
- **Skills:** `supabase:supabase-postgres-best-practices` as general Postgres guidance (no Supabase service use without approval); `security-review`; `code-review`; `frontend-design`.
- **Risks:** pooled-connection tenant leakage; mobile store review; hosting cost.
- **Testing:** tenant isolation suite across API, jobs, exports, webhooks; load tests; mobile device matrix; penetration test by a third party (X).
- **Acceptance:** SEC-001 and SEC-006 pass; cross-tenant tests all negative; mobile and web meet design §7.

### P8 — Commercial release
- **Goal:** sellable, supportable product.
- **Scope:** pricing and packaging from a unit-economics model; onboarding at scale; support tooling and diagnostics bundle; documentation and training; licence enforcement; operational monitoring; optional P2 adapters (e-invoice, e-way bill) only if demand and CA confirmation exist.
- **Acceptance:** at least one non-pilot store onboarded by someone other than the developers with a recorded effort; margin per customer positive under the model.

## 5. P1/P2 allocation (items not individually mapped below)

| Group | Phase |
|---|---|
| PO, partial receipts, 3-way match, landed cost, purchase returns, schemes, payables ageing, supplier invoice import | P6 |
| Promotions, wholesale tiers, variants, repack, label printing, touch POS, digital receipt | P6 |
| Loyalty, reminders, statements, customer groups, consent UI (export/erase) | P6 |
| P&L, balance sheet, period locks, expenses, accountant exports, dashboard, slow/dead stock, GMROI | P6 |
| Composition mode, GSTR export data | P6 |
| Full Web Admin, Flutter app, webhooks, tenant export | P7 |
| E-invoice/IRN, e-way bill, GSTR-2B reconciliation, inter-store transfers, pole display, AI insights, payment links | P8 or later, only if confirmed needed |

## 6. External lead times (calendar items outside the engineering estimate)

Windows code-signing certificate (procurement and validation); accountant and CA review cycles; pilot hardware procurement and delivery; store availability for training and a two-week parallel run; WhatsApp/SMS provider onboarding (P6); Apple/Google developer accounts and store review (P7); third-party penetration test (P7); hosting contracts. Start the first three in P0.

## 7. Scope-cut levers if the date matters more than breadth

| Lever | Effect | Cost |
|---|---|---|
| Browser owner view only, Flutter later | Already assumed | Phone use via browser, no push notifications |
| Capture batch/expiry only, no FEFO block at POS (O-02 lighter) | Saves part of P3 | Weaker expiry control |
| Defer Hindi/Devanagari receipts | Saves part of P5 | Depends on U-09 |
| Simple daily report only, no custom reports | Saves part of P3 | Less owner insight |
| Skip customer-credit enforcement at POS | Saves part of P3 | Khata is core to the store, not recommended |
| Do not cut | Atomic sale, ledger, COGS snapshot, audit, backup/restore, security basics | |

## 8. Traceability matrix (Requirement → PRD → TRD → Design → Phase → Verification)

Generated from `PRD.md` rows; mapping reviewed manually. "PRD §" is the section of `PRD.md`. A dash means no design screen applies. Rows marked **gap** are not yet designed (`TRD.md` §17). P1 and P2 requirements are allocated by group in §5, not row by row.

| Req | Priority | PRD § | TRD | Design | Phase | Verification |
|---|---|---|---|---|---|---|
| POS-001 | P0 | 5.1 | §8.2, §12 | SCR-05 | P2 | P |
| POS-002 | P0 | 5.1 | §8.2, §12 | SCR-05 | P2 | P |
| POS-003 | P0 | 5.1 | §4.1 | SCR-11 | P1 | U/D |
| POS-004 | P0 | 5.1 | §3.1 | SCR-05 | P2 | U/E2E |
| POS-005 | P0 | 5.1 | §8.6 | SCR-05, SCR-31 | P2 | U/H |
| POS-006 | P0 | 5.1 | §5 | SCR-06 | P2 | E2E |
| POS-007 | P0 | 5.1 | §5 | SCR-07 | P2 | U/E2E |
| POS-008 | P0 | 5.1 | §10 | SCR-36 | P2 | I/E2E |
| POS-009 | P0 | 5.1 | §10 | SCR-36 | P2 | I |
| POS-010 | P0 | 5.1 | §3.2 | SCR-05 | P1 | U/X |
| POS-011 | P0 | 5.1 | §8.6 | SCR-08 | P2 | H/E2E |
| POS-013 | P0 / P1 (no-invoice) | 5.1 | §5 | SCR-09 | P2 | I/E2E |
| POS-014 | P0 | 5.1 | §5, §6 | SCR-09 | P2 | I/D |
| POS-015 | P0 | 5.1 | §5 | SCR-05, SCR-36 | P2 | I/E2E |
| POS-019 | P0 | 5.1 | §8 | SCR-02, SCR-23 | P2 | I |
| POS-020 | P0 | 5.1 | §5, §6 | SCR-23 | P2 | I/E2E |
| POS-021 | P0 | 5.1 | §8.6 | SCR-05 | P2 | H |
| POS-023 | P0 | 5.1 | §8.2 | SCR-05 | P2 | E2E/M |
| POS-024 | P0 | 5.1 | §12 | SCR-05, SCR-07 | P2 | P |
| INV-001 | P0 | 5.2 | §4.1 | SCR-10, SCR-11 | P3 | U/D |
| INV-002 | P0 | 5.2 | §3.1 | SCR-11 | P1 | U |
| INV-003 | P0 | 5.2 | §4.2 | SCR-12 | P1 | D |
| INV-004 | P0 (depth: O-02) | 5.2 | §3.5 | SCR-13, SCR-17 | P3 | I |
| INV-005 | P0 | 5.2 | §3.5 | SCR-05, SCR-13 | P3 | I/E2E |
| INV-006 | P0 | 5.2 | §3.5 | SCR-13 | P3 | I |
| INV-007 | P0 | 5.2 | §5, §6 | SCR-12 | P3 | I |
| INV-008 | P0 | 5.2 | §5 | SCR-14 | P3 | I/E2E |
| INV-010 | P0 | 5.2 | §7.5 | SCR-12, SCR-35 | P1 | D/I |
| INV-011 | P0 list / P1 suggestions | 5.2 | §4.1, §17 gap | SCR-12, SCR-28 | P3 | I |
| INV-012 | P0 / P1 | 5.2 | §4.1 | SCR-15 | P3 | I |
| INV-014 | P0 | 5.2 | §3.5 | SCR-28 | P3 | I/X |
| PUR-001 | P0 | 5.3 | §4.1 | SCR-19 | P3 | U |
| PUR-002 | P0 | 5.3 | §5 | SCR-17 | P3 | I |
| PUR-003 | P0 | 5.3 | §5, §6 | SCR-19 | P3 | I |
| PUR-004 | P0 | 5.3 | §6 | SCR-19 | P3 | I |
| PUR-005 | P0 | 5.3 | §3.5 | SCR-17 | P3 | U/X |
| PUR-011 | P0 | 5.3 | §17 gap | SCR-01, SCR-10 | P5 | I |
| CUS-001 | P0 | 5.4 | §4.1, §7.4 | SCR-05, SCR-21 | P3 | U |
| CUS-002 | P0 | 5.4 | §7.5 | SCR-07, SCR-21 | P3 | I/E2E |
| CUS-003 | P0 | 5.4 | §4.2 | SCR-20 | P3 | D/I |
| CUS-004 | P0 | 5.4 | §4 | SCR-21, SCR-28 | P3 | I |
| CUS-008 | P0 data / P1 UI | 5.4 | §4.1, §10 | SCR-21 | P3 | I/X |
| FIN-001 | P0 | 5.5 | §6 | SCR-26 | P1 | X |
| FIN-002 | P0 | 5.5 | §4.2, §5 | SCR-26 | P1 | D/I |
| FIN-003 | P0 | 5.5 | §4.2 | SCR-26 | P1 | D |
| FIN-004 | P0 | 5.5 | §6 | SCR-26 | P1 | X |
| FIN-005 | P0 | 5.5 | §3.5 | - | P1 | D/I |
| FIN-006 | P0 | 5.5 | §4 | SCR-26 | P3 | I |
| FIN-008 | P0 | 5.5 | §5 | SCR-24 | P3 | I/E2E |
| FIN-012 | P0 | 5.5 | D-03, §3.5 | SCR-34 | P1 | U/X |
| GST-001 | P0/P1 | 5.6 | §3.2, §11 | SCR-27 | P1 | X |
| GST-002 | P0 | 5.6 | §3.2 | SCR-27 | P1 | U/X |
| GST-003 | P0 | 5.6 | §3.4 | SCR-34 | P1 | U/X |
| GST-004 | P0 | 5.6 | §11 | SCR-08 | P2 | X |
| GST-005 | P0 | 5.6 | §3.2 | SCR-27 | P1 | U/X |
| GST-006 | P0 (credit), P1 (debit) | 5.6 | §3.2 | SCR-09 | P2 | I/X |
| STF-001 | P0 | 5.7 | §4.1 | SCR-29, SCR-30 | P2 | I |
| STF-002 | P0 (period reopen P1) | 5.7 | §10 | SCR-36 | P2 | I/E2E |
| STF-003 | P0 | 5.7 | §4.1 | SCR-30 | P2 | I |
| STF-004 | P0 | 5.7 | §4.2, §10 | SCR-37 | P1 | D |
| STF-005 | P0 | 5.7 | §7.7 | SCR-03, SCR-29 | P4 | I |
| STF-006 | P0 | 5.7 | §10 | SCR-02 | P2 | I |
| STF-007 | P0 | 5.7 | §4.1 | SCR-30 | P3 | I |
| SEC-001 | P0 (cloud is in the pilot) | 5.7 | §4.3, D-15 | - | P4 | D/I |
| SEC-002 | P0 | 5.7 | D-13, §8.4 | SCR-33 | P1 | I/M |
| SEC-003 | P0 before pilot | 5.7 | §8.7 | - | P5 | I/X |
| SEC-004 | P0 | 5.7 | D-12, §8.6 | SCR-31 | P2 | I |
| SEC-005 | P0 | 5.7 | §8.5 | SCR-33 | P5 | I/M |
| SYN-001 | P0 | 5.8 | §7.7 | SCR-05, SCR-32 | P2 | E2E |
| SYN-002 | P0 | 5.8 | §5 | - | P1 | D/I |
| SYN-003 | P0 | 5.8 | §5, §7.2 | SCR-32 | P4 | I |
| SYN-004 | P0 | 5.8 | §7.6 | SCR-35 | P4 | I/E2E |
| SYN-005 | P0 | 5.8 | §13 | - | P1 | I (fault injection) |
| SYN-006 | P0 | 5.8 | §7 | SCR-32 | P4 | E2E |
| SYN-008 | P0 | 5.8 | §7.8 | SCR-32 | P4 | I |
| SYN-010 | P0 | 5.8 | §7.4, D-15 | SCR-32, SCR-04 | P4 | I/E2E |
| RPT-001 | P0 | 5.9 | §4 | SCR-28 | P3 | I |
| RPT-002 | P0 | 5.9 | §3.5 | SCR-28 | P3 | I/M |
| RPT-003 | P0 | 5.9 | §3.5 | SCR-28 | P3 | I |
| RPT-004 | P0 | 5.9 | §4 | SCR-28 | P3 | I |
| RPT-006 | P1 (simple daily summary P0) | 5.9 | §4 | SCR-04 | P6 | E2E/M |
| HW-001 | P0 / P1 | 5.10 | §8.6 | SCR-31 | P2 | H |
| HW-002 | P0 / P1 | 5.10 | §8.6 | SCR-31 | P2 | H |
| HW-003 | P0 | 5.10 | §8.6 | SCR-31 | P2 | H |
| HW-004 | P0 | 5.10 | §8.6 | SCR-31 | P2 | H |
| HW-005 | P0 | 5.10 | §8.6 | SCR-31 | P2 | H/E2E |
| HW-006 | P0 | 5.10 | §8.6 | SCR-31 | P5 | M |
| ONB-001 | P0 | 5.11 | config | SCR-01 | P5 | E2E |
| ONB-002 | P0 | 5.11 | §17 gap | SCR-01 | P5 | I/X |
| NFR-001 | P0 | 6 | §12 | design §7 | P5 | P |
| NFR-002 | P0 | 6 | §12 | - | P5 | P |
| NFR-003 | P0 | 6 | D-11, §3.1 | - | P1 | U/M |
| NFR-004 | P0 | 6 | §17 gap | - | P5 | P |
| NFR-005 | P0 | 6 | - | design §2.1, §7 | P2 | M/E2E |
| NFR-006 | P0 | 6 | §7 | design §3, §5 | P2 | M |
| NFR-007 | P0 | 6 | §10 | - | P2 | M |
| NFR-008 | P0 ready / P1 content | 6 | - | design §2.2 | P2 | M/E2E |
| NFR-009 | P0 | 6 | - | design §5 | P2 | M |
