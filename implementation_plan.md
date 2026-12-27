# KoshOS — implementation_plan.md (Gate 5 draft v0.1)

Status: **PROPOSED, not approved. No production code exists and none may be written until the owner approves.** Sequencing, effort and acceptance are in `phases.md`; this file is how work will be run, what could go wrong, what the independent review found, and exactly what is being asked for approval.

## 0. Approval record

**2026-12-27: the owner approved Phase 0 "with the defaults"** (O-01…O-07 and TRD D-01…D-15 as proposed). Later phases are not approved. The same message gave: one-counter pilot, owner devices must stay in sync, Windows PC availability "currently" (taken as: a Windows PC exists; version and attachment to this session unconfirmed; none is attached, so Windows work is blocked on the owner running tools or attaching the PC).

## 1. What approval is requested (original request, now answered for Phase 0)

1. **Approve Phase 0 only** (`phases.md` §4 P0; 7 / 11 / 17 person-weeks, the sum of the work packages in §3). Approval of P0 is not approval of P1 or later phases; each phase gets its own approval after its predecessor's exit report.
2. Approve or amend the defaults assumed since Gate 3: PRD §9 (O-01…O-07) and TRD decisions D-01…D-14 (all `PROPOSED`).
3. Answered at Gate 5: team is owner + Claude, no fixed pilot date, Supabase for the cloud (D-15, meaning to confirm). Still needed when possible: **store network (U-03)**; device models (U-04); GST registration type (U-06); budget and Windows version of store PCs. Phase 0 can start without them but its re-estimate will be less certain.
4. Approve starting the external lead-time items in P0: a Windows code-signing certificate, an accountant and a CA engaged for review, and pilot hardware procurement.

## 2. How work will be run

**Per work package (WP):** (1) contract and test vectors first; (2) failing test; (3) implementation within the stated file/crate scope; (4) all tests run and results read; (5) review with `code-review` (and `security-review` for crypto, auth, sync, tenancy, hardware); (6) evidence recorded in `project_state.md`. These steps adopt the GRAVITAS invariants as written rules (ground before editing, stay in scope, verify the task, learn from failures, satisfy the contract, mark uncertainty). The GRAVITAS runtime is **not** installed and nothing here claims mechanical enforcement.

**Definition of done:** acceptance criteria met with executed evidence; no float in money paths; migrations reversible or explicitly one-way and documented; audit and error states implemented; accessibility checks for UI; docs updated in the owning file only.

**Branches and reviews:** one branch per phase under `claude/…`; small commits; no pull requests unless the owner asks; dependency additions require licence check (`research.md` §4 method) and a recorded reason.

**CI (to be created in P0):** Linux job (Rust fmt/clippy/tests, WASM build, TS tests, vector parity) and a **Windows job** (build, installer, desktop E2E). Availability and cost of Windows runners is `UNVERIFIED`; if none, the owner's Windows PC is the fallback and Windows checks become manual evidence.

**Reporting:** at each phase exit, a report in `project_state.md`: what was built, tests run and their results, measurements, open defects, estimate vs actual, decisions changed. No test is reported as passed unless it was executed and its output read.

**Skill selection per phase:** before each phase, re-run skill discovery (Part 4.3), read the SKILL.md of any skill before use, and record which were used. Planned (names only, instructions unread): `code-review`, `security-review`, `simplify`, `frontend-design`, `design-taste-frontend`, `emil-design-eng`, `animate`, `architecture-diagram`, `dataviz`, `run`, `docx`/`xlsx`/`pdf`, and `supabase:supabase-postgres-best-practices` (as Postgres guidance only). Third-party skills (`superpowers`, `ui-ux-pro-max`, GSD Core) are **not installed**; each needs owner approval, a pinned commit and a read of its skill files first. The previously named skills that do not exist here (gravitas*, gsd-*, qa-plan, etc.) are unavailable; Playwright, `code-review` and written checklists replace them.

## 3. Phase 0 work packages

| WP | Task | Output | Acceptance | pw (L/M/H) |
|---|---|---|---|---|
| 0.1 | Repository skeleton: `contracts/`, `vectors/`, crates, apps, CI on Linux | Compiling empty workspace, CI green | Fresh clone builds in CI | 0.5 / 1 / 1.5 |
| 0.2 | **S-01** `kosh-core` money/units/tax/rounding with ~50 golden vectors; native + WASM; run vectors in Node; schema generators for TS/Dart | Spike report | Identical results natively, in WASM, in Node; generator output compiles | 1.5 / 2.5 / 4 |
| 0.3 | **S-02** Tauri v2 on Windows: installer, WebView2, SQLCipher build, DPAPI wrapping, reboot test, signed update with bad-signature refusal | Spike report with logs | See `phases.md` P0 acceptance | 1.5 / 2.5 / 4 |
| 0.4 | **S-03** Desktop E2E: scripted checkout on Windows build | Harness | Unattended pass | 1 / 1.5 / 2.5 |
| 0.5 | Hardware simulators: ESC/POS capture, scale on virtual serial; **S-05/S-06** with real devices if available | Simulators + notes | Receipt and scale read round-trip | 0.5 / 1 / 1.5 |
| 0.6 | **S-07** Baselines on pilot-class PC: SQLite fsync cost, webview IPC round-trip, key-event→paint | Numbers vs TRD §12 budget | Results recorded (pass or documented miss) | 0.5 / 0.5 / 1 |
| 0.7 | Design: token pipeline, mock-ups for SCR-05, 07, 09, 24, 32, 04 | Mock-ups for review | Owner feedback recorded | 0.5 / 1 / 1.5 |
| 0.8 | Start accountant/CA: send posting matrix, rounding policy, costing policy, invoice series question | Review thread | Questions delivered; replies tracked | 0.2 / 0.3 / 0.5 |
| 0.9 | Re-estimate and update `phases.md`; phase exit report | Revised estimates | Owner reviews | 0.3 / 0.5 / 0.8 |

Sum L/M/H = 6.5 / 10.8 / 17.3 pw, rounded to the phase total 7 / 11 / 17 in `phases.md`.

## 4. Phase 1 outline (not yet broken down)

`kosh-core` modules (money, units, rounding, tax, lots, posting, series), `kosh-store` (schema, migrations, SQLCipher, backup/restore, constraints, audit chain), transactions for sale/return/cancel/receipt/adjustment, chart-of-accounts seed, fault-injection harness. Work packages are written at the P0 exit, using what the spikes teach.

## 5. Risk register (top risks)

| ID | Risk | Likelihood | Impact | Mitigation | Early signal |
|---|---|---|---|---|---|
| R1 | Scope far exceeds capacity (estimate 57–127 pw to pilot) | High | High | Scope levers (`phases.md` §7); phase gates; re-estimate after P0 | P0 actuals > 1.3× estimate |
| R2 | Windows/Tauri/WebView2 issues (signing, updater, encryption) | Medium | High | S-02 first; Windows CI or the owner's PC | S-02 slips |
| R3 | WASM/contract-generation chain fails | Medium | Medium | Fallback to separate implementations + vectors | S-01 unstable |
| R4 | Rounding or GST handling wrong | Medium | High | CA validation; vectors; no compliance claims | CA comments |
| R5 | Costing policy rejected by accountant | Medium | High | Early review in P0/P1 | Reply in P1 |
| R6 | Hardware variance (printers, scales) | High | Medium | Pilot-device testing; tested-device list; no universal claims | Real-device failures |
| R7 | Latency target missed on pilot PC | Medium | High | Early baselines (0.6); in-memory index; profiling in P2 | S-07 numbers |
| R8 | Hub becomes a single point of failure | Medium | High | Island mode, backup, rebuild drill (P4) | Drill findings |
| R9 | Migration data quality | High | High | Early sample export (U-07); reconciliation; parallel run | Import error rates |
| R10 | Store staff do not adopt; shortcut map rejected | Medium | High | Early cashier trials in P2; adjustable map | Usability findings |
| R11 | Key loss locks the owner out of encrypted data | Low | Severe | Recovery-key ceremony, restore drill | Drill |
| R12 | Competitor claims turn out stronger than assumed | Medium | Medium | Hands-on trials; measured differentiation | Trial results |
| R13 | Single-person dependency (bus factor); the stated team is the owner plus Claude | High | High | Documentation in repo; reproducible builds | |
| R14 | Third-party skill/plugin supply-chain risk | Low–Medium | High | Not installed by default; pin, read, approve | |
| R16 | Supabase dependency: cost, region/data residency, pooler limits, lock-in; hosting of the sync gateway | Medium | Medium | S-04 spike; keep Postgres-portable schema; self-host exit path; owner approves plan and region before creating a project | Spike findings, quote |
| R15 | Pricing does not cover support and hosting | Medium | High | Unit-economics model in P8; start tracking support effort in the pilot | |

## 6. Decisions and inputs needed before each phase

| Before | Needed |
|---|---|
| P0 | Approval; Windows environment; PRD O-01…O-07 confirmed |
| P1 | Spike results; D-01, D-13 settled; accountant engaged |
| P2 | U-04 and U-05 (devices, barcode formats); cashier availability for trials |
| P3 | U-08 (accountant preferences), U-11 (credit policy), U-12 (returns/discount limits) |
| P4 | U-02, U-03 (counters, network); decision on hub PC |
| P5 | U-07 (current software, export samples), U-09 (languages), U-06 (GST type), certificate, store schedule |
| P6 | U-13 (loyalty), provider choices, pilot feedback |
| P7 | Supabase plan, region and budget approved by the owner; D-05, D-06, D-15 settled |
| P8 | Pricing strategy inputs (§8 of `PRD.md`, `research.md` §2 gaps) |

## 7. Cross-document consistency check

Performed by reading and by a script that checks IDs. Results:

| Item | Result |
|---|---|
| Requirement IDs cited in TRD/design exist in PRD | Pass (script) |
| Every pilot P0 row appears in the `phases.md` matrix with TRD, design, phase and verification | Pass (script; 99 rows) |
| Roles, PIN approval list, 6-digit manager PIN | Consistent across PRD STF-002, TRD §10, design §5 |
| Costing | PRD FIN-012/INV-017 and TRD D-03 agree (lots FIFO/FEFO; WAC is P2) |
| Keyboard shortcuts | Defined only in `design.md` §4; PRD and TRD refer to none |
| Returns without invoice | P1 in PRD, design SCR-09 and phases |
| Offline sync, stock conflicts | PRD SYN-004, TRD §7.6, design SCR-35 agree |
| Payment status | **Fixed:** TRD `sale_tender.status` added to match design's "unconfirmed" UPI state |
| Locations/transfers | **Fixed:** design SCR-15 now P0 for floor↔stockroom to match PRD INV-012 |
| Petty cash | **Fixed:** PRD POS-020 now includes drawer paid-outs; FIN-010 is P1 |
| Phase numbering | **Fixed:** earlier "Phase 4" references now point to P7 |
| Known open | Four P0 items undesigned (TRD §17); technology versions to be pinned at P0; competitor facts unverified (`research.md`) |

Not yet cross-checked (no basis): V1's own documents, the conversation, tax rules against CA input.

## 8. Independent review board (Part 18)

Each perspective was applied by me against the documents; **this is self-review, not independent human review**, and it should be repeated by real specialists (accountant, CA, a store manager, a cashier) before go-live.

| Perspective | Verdict | Findings and open issues |
|---|---|---|
| Retail ERP architect | Plausible, unproven | Lots, ledger and variance model suit supermarket realities; no evidence yet on 25k-SKU search UX, scheme/promotion complexity (deferred), or multi-store |
| Accounting reviewer | Conditional | Journals are balanced and traceable by construction, but correctness of accounts, GRN accrual, discounts, bank charges and rounding needs an accountant; costing method unapproved |
| Offline systems engineer | Conditional | Event model, idempotency, quarantine and W7 are sound on paper; hub failure, clock handling and long-offline cases need drills; store network unknown |
| Security architect | Conditional | RLS and immutability behaviours verified in a spike; device, key and update security are Windows-dependent and unproven; offline PIN residual risk accepted and documented |
| Cashier | Unknown | Shortcut map, layout and speed are untested; no cashier has seen anything |
| Store manager | Partially served | Returns, counts and variance cases specified; purchase matching, promotions and supplier returns arrive after the pilot |
| Business owner | Partially served | Daily summary in pilot, full dashboard in P6; honest labels designed; trust depends on accountant sign-off |
| Product designer | Conditional | System and rules are specified with measured contrast; nothing has been drawn or tested; fonts and Devanagari unverified |
| QA engineer | Good coverage on paper | Fault injection, replay, tenant tests and hardware emulators planned; E2E on real Windows build unproven (S-03) |
| Commercial strategist | Weak | No validated price, cost model or competitor price data; support cost unknown; the pilot is the only commercial evidence so far |

Issues the board raised that changed documents: payment status model, transfer priority, petty-cash split, phase numbering. Issues recorded but unresolved: everything listed as Conditional or Unknown above.

## 9. Readiness for Gate 6

**Ready for owner review**, not for implementation. Required before P0 starts: owner approval of §1. Required before relying on any compliance-related design: accountant and CA review. Required before pilot: all items in `phases.md` P5 acceptance.
