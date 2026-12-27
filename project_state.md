# KoshOS — project_state.md

Last updated: 2026-12-27 (UTC). Owner instructions: "Proceed with Gate 1 and 2 from the master prompt alone", "Proceed to Gate 3 with the unknowns listed", "Proceed to Gate 4 with the defaults", "Proceed to Gate 5 with the defaults". Current position: **Gates 1–5 first pass done (limited); Gate 0 still incomplete. Ready for owner review (Gate 6), not for implementation.**

## 1. Gate status
| Gate | Status |
|---|---|
| 0 Context recovery | Partial. Shared conversation NOT read. Six prior docs and evidence bundles NOT available. |
| 1 Audit | First pass in `audit.md`, **covering only what the master prompt says about V1**. Re-run when V1 files arrive. |
| 2 Research | First pass in `research.md`. Direct reads: Vyapar, GoFrugal, myBillBook pages and the PIB GST document. Marg not opened (TLS failure). Official GST pages mostly via search summaries. 23 repositories inspected at metadata/README level only. Not exhaustive. |
| 3 Product definition | Draft `PRD.md` v0.1: personas, 11 workflows, 144 requirement rows (including 9 non-functional) with P0/P1/P2, pilot scope, 16 unknowns (U-01–U-16), 7 owner decisions (O-01–O-07). Proposed, not approved. |
| 4 Architecture and UX | Draft `TRD.md` v0.1 (14 decisions D-01–D-14, domain rules, data model, posting matrix, sync, security, 7 spikes S-01–S-07) and `design.md` v0.1 (tokens with measured contrast, shortcut map, 37 screen specs). Proposed, not approved. Two throwaway spikes run (SQLite, PostgreSQL RLS). Four P0 requirements still undesigned (TRD §17). |
| 5 Blueprint | Drafts `phases.md` (9 phases, dependency graph, effort L/M/H, calendar scenarios, 99-row traceability matrix) and `implementation_plan.md` (approval request for Phase 0 only, work packages, 15 risks, consistency check, self-review board). Pilot go-live estimate 57 / 86 / 127 person-weeks; no team velocity data. |
| 6 Owner approval | **Requested** in `implementation_plan.md` §1 (Phase 0 only). Not yet given. No production code written. |

## 2. Source-access log (what was actually attempted)
| Source | Attempt | Result |
|---|---|---|
| Shared ChatGPT conversation `https://chatgpt.com/share/6b308e22-2384-83ec-a26c-c8e117315b17` | First blocked by session network policy (HTTP 403 from proxy). Host was then allowed via a new personal environment approved by the owner. Plain HTTP fetch returned 200 with a JS shell containing only the title "Check out this chat". Headless Chromium render returned HTTP 503 for the share document and the page title "Details could not be loaded."; the body held only generic sidebar suggestions. | **INACCESSIBLE. Zero messages of the conversation were read.** No workaround was attempted. |
| Six V1 files (`AGENTS.md`, `research.md`, `PRD.md`, `TRD.md`, `design.md`, `phases.md`) | Workspace inspected. Only `README.md` ("# retail-software") existed, from the initial commit. | **Not present.** The prompt contains only a summary of them, not the files. |
| REA evidence bundles (`evidence/phase1-bundle.json`, `phase2-bundle.json`) and the eight `ev_…` identifiers | Not in the workspace. | **Not available.** The identifiers in the prompt prove nothing about the bundles' contents. |
| Google Drive / GitHub for the old assets | Not searched yet. Drive and Gmail connector tools are listed in the session, but connection and contents are unverified. | Pending owner direction (searching a personal Drive is outside "unrelated folders" without approval). |

## 3. Missing-material register (owner action requested)
1. Export of the ChatGPT conversation (HTML, PDF or Markdown), or paste of it. **Highest priority.**
2. The six V1 Markdown documents.
3. REA evidence bundles and any research exports.
4. Earlier prompts relevant to the project.
5. Pilot-store facts: counters, product count, the exact printer / scanner / scale / drawer models, current software, staff count, GST registration type, and whether they sell loose goods by weight.
6. Confirmation of target dev machine (Windows version) and who builds and tests on it, since this session runs on Linux.

Everything below that depends on these is `UNVERIFIED`: V1 requirements beyond what the master prompt states, owner decisions made in the conversation, and all competitor findings (inherited as working hypotheses only).

## 4. Environment discovery (verified by running commands this session)
- Runtime: Linux 6.18 x86_64 cloud container (not Windows). Project root `/home/user/retail-software`, git repo, branch `claude/inspiring-goldberg-2t2sjs`, remote `origin` → `peeyushsinghrao/retail-software`. 60 GB disk available.
- Installed: git 2.43.0, gh 2.89.0, Node 22.24.0, npm 10.9.9, pnpm 10.28.0, Python 3.13.18, rustc/cargo 1.100.1, psql 16.16 client, redis-server 7.0.15, Docker CLI 29.10.2 (daemon not tested).
- Not installed: Flutter, Dart, sqlite3 CLI. Chromium and Playwright are pre-installed (Playwright was used to attempt the share page).
- Network: limited allowlist. Environment `retail-software` (`env_01BX5ynFMEE814ekkuWBSzFT`, personal), approved by the owner, allows `chatgpt.com`, `vyaparapp.in`, `www.gofrugal.com`, `margcompusoft.com`, `care.margcompusoft.com`, `mybillbook.in`, `www.gst.gov.in`, `tutorial.gst.gov.in`, `einvoice1.gst.gov.in`, `cbic-gst.gov.in`, `static.pib.gov.in`, `www.pib.gov.in`.
- Fetch behaviour observed: shell `curl` through the proxy reached Vyapar, GoFrugal, myBillBook, PIB, CBIC and tutorial.gst.gov.in. The WebFetch-based subagents reported DNS failures for the same hosts, so use the shell for fetching. `margcompusoft.com` fails TLS verification (not bypassed). `einvoice1.gst.gov.in` resets the connection. `www.gst.gov.in` returns a WAF "Request Rejected" page to scripted requests.
- Public GitHub repositories can be cloned read-only without attaching them. Scratch clones live under the session scratchpad, not in the project.
- Hardware, Windows installers, Tauri Windows builds and serial/USB devices: **cannot be verified in this environment** — require external validation.

## 5. Skill and tool inventory
Search of `/root/.claude/skills` and `/root/.claude/plugins` for each name listed in Part 4.2 (gravitas*, ui-ux-pro-max, tailwind-design-system, design-system, ux-design, ux-review, framer-motion, gsd-*, qa, qa-plan, regression-suite, perf-profile, grill-me, teamwork, reverse-engineer-anything, architecture-decision, create-architecture, security-audit, gdrive, run-workflow, generative_ui, superpowers): **none found.** No `.claude`, `.agents` or `.gemini` directories exist in the workspace or home. Antigravity, Codex, Gemini, Replit, Z.ai and Perplexity: not present in this environment.

Installed and potentially relevant (names from the session's skill list; their SKILL.md files **not yet read, so none counts as used**): `frontend-design`, `design-taste-frontend`, `emil-design-eng`, `animate` / `animation-performance` / `remove-animations` (UI motion), `code-review`, `security-review`, `simplify`, `deep-research`, `docs`, `docx`, `xlsx`, `pdf`, `pptx`, `architecture-diagram`, `archify`, `concept-diagrams`, `dataviz`, `supabase:supabase-postgres-best-practices`, `init`, `run`. Many other installed skills (video, Unity, social media, GSAP, 3D) are irrelevant to KoshOS and should stay unused.

Playwright (runtime) is available. Connector tools for Gmail, Google Drive, Supabase, Netlify, ForgeGUI and others are listed as deferred tools; **their connection status is unverified and none has been used.** Supabase and Netlify tools must not be used on KoshOS without owner approval (they could create paid or external resources).

**Skills used so far: none.** Suggested alternatives for the missing ones: `deep-research` for competitor research; `frontend-design` + `design-taste-frontend` for design strategy (UI UX Pro Max may be installed after the owner approves and its repository has been inspected); `code-review` and `security-review` for verification; Playwright for E2E.

## 6. Part 5 repositories — inspection status
23 repositories inspected at the level stated in `research.md` §4 (tags, last commit, LICENSE, README head, file list). No source code was reviewed or run. No skill or tool from them was installed. The one skill-list correction: `open-gsd/gsd-core` is the live upstream; `gsd-build/get-shit-done` is an archived redirect (verified in its README).

## 7. Decisions awaiting the owner
- Gate 5 answers received: team = owner + Claude (scheduled as 1 engineer until measured); pilot date = none fixed; "We will setup supabase" (recorded as TRD D-15; not a store-network answer). **Still open:** U-03 store network; whether Supabase means managed cloud only or something more; budget. No Supabase project has been created.
- Gate 3 answers: unknowns U-01–U-16 and decisions O-01–O-07 in `PRD.md` §2.1 and §9. The assumed defaults are listed there.
- Still outstanding: the conversation export and V1 files (section 3). Gate 1 and Gate 2 results are provisional until they arrive.
- Whether to proceed to Gate 3 (product definition) on the same basis, or first obtain the pilot-store facts (hardware models, GST registration type, languages, current software, team size).
- Decisions D-01 to D-07 in `audit.md` §2 need discussion before Gate 4; D-03 and D-04 need an accountant/CA.
- Whether to allow a retry on Marg (TLS) and further GST host checks, or supply Marg material directly.
- Drive/Gmail search for the old documents: still not authorised.

## 8. Next actions
0. Owner reviews `implementation_plan.md` §1 and answers: team size/availability, pilot date, store network, device models.
1. If material arrives: read it, rebuild the requirement knowledge base, re-run `audit.md`, correct `research.md`.
2. Otherwise on approval: Gate 3 product definition (personas, workflows, P0/P1/P2, pilot scope) using only owner-confirmed facts, with unknowns listed.
3. Close the gaps in `research.md` §5.

## 9. Phase 0 log (approved 2026-12-27)

| WP | Status | Evidence |
|---|---|---|
| 0.1 Repo skeleton | Done (Linux part) | Cargo workspace, `crates/kosh-core`, `vectors/`, `tools/`, `contracts/`, `.github/workflows/ci.yml`. **CI file is untested** (never run on GitHub; Windows runner availability unverified) |
| 0.2 S-01 `kosh-core` | **Partly passed** | Native: 4 unit tests + 344 golden vectors pass. Vectors come from an independent Python oracle (`tools/gen_vectors.py`), reproducible (identical hash on regeneration). Mutation check: 3 deliberately broken rules were caught, 1 equivalent mutant not (expected). WASM build (190 KB) run in Node 22: all 344 vectors identical (`tools/wasm_check.mjs`). `cargo fmt`, `clippy -D warnings` clean. **Not done:** TS/Dart contract generators (Dart not installed), running inside Tauri on Windows. The vectors test the code, not the rules: rounding, CGST/SGST split and round-off modes are still proposals awaiting CA/accountant |
| 0.3 S-02 Tauri on Windows | **Blocked** | No Windows machine attached; no PC folder available to this session |
| 0.4 S-03 Desktop E2E | **Blocked** | Needs 0.3 |
| 0.5 Simulators / S-05, S-06 | **Done for virtual devices only** | New crate `kosh-hw`: ESC/POS encoder (58/80 mm, text, rows, cut, drawer pulse, raster framing) with a virtual-printer decoder that rejects unknown bytes; scale stream parser (two generic profiles, integer grams, survives every chunk split and noise); weight/price-embedded EAN-13 parser with configurable template; 11 tests pass. `tools/scale_sim.py` streams frames over a Linux pty (smoke-tested). `format_inr` added to `kosh-core` (lakh/crore). **No real printer, scale or drawer used; formats are generic examples, not any model's protocol (U-04/U-05). S-05/S-06 still need the pilot's devices** |
| 0.6 S-07 Baselines | **Blocked** | Needs the pilot PC. Prepared `tools/windows_survey.ps1` (read-only, **untested**: PowerShell not available here) |
| 0.7 Design mock-ups | **Done (first round)** | Token pipeline `tools/build_tokens.py` (52 contrast checks pass, in CI). Font coverage verified (see `design.md` §2.2): single family Noto Sans with tabular figures. Six static mock-ups in `design/mockups/` (POS, tender, return, day close, sync centre, owner dashboard; light + dark for POS and dashboard), generated by `tools/gen_mockups.py` with sample data whose money follows the proposed rules (sample bill ₹1,409.00). Rendered with Chromium and self-critiqued; fixed serif fallback on buttons, clipped chart legend, misaligned columns, a shift-status inconsistency, and a misleading profit line that mixed GST into sales. Skill used: `frontend-design` (instructions read). **Not yet:** owner feedback, cashier testing, touch variants, mobile layouts |
| 0.8 Accountant/CA package | **Done, ready to send** | `review/KoshOS_accountant_CA_review_pack.docx` (4 pages, A4): 11 GST questions for the CA, 13 accounting questions, proposed rules, 3 worked examples computed by the oracle, posting table, starting chart of accounts. Built with docx-js per the `docx` skill (instructions read); rendered to PDF and inspected; validator passed. Raised new finding A29 (partial-return rounding, 1 paisa). **Not yet sent:** the owner needs to forward it |
| 0.9 Re-estimate | Partly done | Pilot total re-baselined to 59 / 89 / 131 pw for the one-counter + cloud sync scope; will be redone after Windows spikes |

## 10. Open-source integration mission (owner paste, 2026-12-27) — Stages 0–6 first pass

| Stage | Status | Evidence |
|---|---|---|
| 0 Context | Done | Existing docs read; same gaps as before (no V1 files, no transcript) |
| 1 Inventory | **Done**: 64 repositories (42 supplied, 17 owner-added, 5 found by GitHub search), all exist | `research.md` B1; `tools/reference_repos.txt`; clones in `reference-repos/` (git-ignored) |
| 2 Licence audit | **Done for top-level licences** (read from files; 10 that GitHub could not classify read by hand) | `research.md` B1. Not done: transitive dependencies of selected libraries, OCR model licences, per-module OCA licences |
| 3 Source inspection | **Partial**: 8 repos at L3 (implementation files read; an earlier line said 9, corrected), the rest L1/L2 | `research.md` B2 with file paths and commits |
| 4 Subsystem comparison | Done on the inspected evidence | `research.md` B2, `integration_manifest.md` |
| 5 Foundation selection | **DECIDED after F-2: option C (custom KoshOS).** Odoo takes our prices and tax exactly but keeps its own cost per sale and will not accept ours, so attaching it would mean two costs for one sale | `research.md` Part D; `TRD.md` §18 |
| 6 Integration strategy | Proposed manifest, nothing copied | `integration_manifest.md`; `THIRD_PARTY_NOTICES.md` and `sbom.cdx.json` reflect only what is in the repo today |
| 7–12 | Not started | Depend on the foundation decision |

**Tests:** one approved run: escpos-rs `cargo test` (default features) failed to compile because its examples need non-default features; library tests not reached. Any further run (e.g. `--all-features`) and F-1 (Odoo) need separate owner approval.

**Skill discovery (re-run for this phase):** none of gravitas*, ui-ux-pro-max, design-system, ux-design, tailwind-design-system, framer-motion, qa, playwright skill, gsd-*, reverse-engineer-anything, security-audit, architecture-decision, create-architecture, qa-plan, regression-suite, perf-profile, generative_ui, run-workflow, gdrive, grill-me, teamwork is installed. Skills used in this mission: none (GitHub search via `gh api`, git, Python scripts).

**Decisions awaiting the owner (this mission):**
1. (Answered) Foundation: native counter and ledger first; spike F-2 early; per-domain Odoo-or-native decided by F-2.
2. Licensing model: B for KoshOS's own components, D-hybrid if Odoo is adopted (lawyer to confirm).
3. If D: retire or keep Supabase (D-15); accept session-level books in Odoo or require per-sale moves; host Odoo where.
4. Permission to run third-party code in isolation (F-1, upstream tests).

## 11. Spike F-1 (owner-approved 2026-12-27: isolated Odoo feasibility only)

| Item | Status |
|---|---|
| Scope boundary | Respected: no production code, no third-party code copied into KoshOS, Supabase and approved architecture unchanged, no merge, synthetic data only, Odoo isolated under `/home/user/f1-spike` (outside the repo) with its own database role |
| Release tested | Odoo Community 19.0 (final), commit `8cbf39884b28b9f362c815fbfba4ff26229cde2f`; earlier code reads were on 20.0 and were not diffed |
| Results | 27 PASS, 14 FAIL, 7 NOT TESTED, 4 INFO (`research.md` Part C; raw data `spikes/f1/tests/F1_RESULTS.json`) |
| Corrections made | `research.md` B0 (evidence levels; implementation-level inspection was **8** repositories, not nine), Odoo offline/accounting/hash statements, Metabase licensing routes, ERPNext valuation with a reproducible comparison (C6) |
| Foundation scorecard | Recalculated in `TRD.md` §18: D Hybrid 68.2, B Odoo 65.2, C Custom 61.4, A ERPNext 52.6 (extended matrix); margins are inside scoring error; the earlier 82 is withdrawn |
| Recommendation | Not to decide yet; keep native counter work (Phases 0–2 unaffected); run narrow spike **F-2** before Phase 3 (needs owner approval) |
| Cleaned up | Odoo server process and the PostgreSQL cluster started for the spike were stopped; the browser profile was removed; `reference-repos/` and the Odoo checkout remain git-ignored/outside the repo |
| Honest gaps | Not executed: ERPNext; Odoo's own test suite; e-invoice/e-way bill; GSTR; two real offline browser counters; POS expiry blocking; upgrades; multi-company; accountant review of any accounting result; real wkhtmltopdf (placeholder used) |

## 12. Owner approvals for the build run (2026-12-27)
- Approved: production code on `claude/inspiring-goldberg-2t2sjs` for **pilot (P0) plus P1 scope**; reuse of permissively licensed repository code where licences allow ("fork or take only what is needed": GPL/AGPL code is still never copied into proprietary components).
- Foundation: "do whatever is best" for custom + F-2 + Odoo, so: native counter, ledger and rules engine first; F-2 run early; each back-office domain gets exactly one implementation (Odoo or native) chosen by F-2.
- Cloud: create a Supabase project, **free tier, Mumbai region**; stop and ask if Mumbai is unavailable. Development and tests use local PostgreSQL.
- Plan of record: `/root/.claude/plans/` run plan (milestones M0–M9); progress is logged below as each milestone finishes.

## 13. Build log (milestones)

| Milestone | Status | Evidence |
|---|---|---|
| M0 Housekeeping | Done | stale score corrected, approvals recorded (§12) |
| M1 Rules engine | **Done** | `crates/kosh-core` split into money, units, tax, costing, promo, loyalty, posting, series. 457 golden vectors from the independent Python oracle (`tools/gen_vectors.py`) pass natively and in WASM; 4 deliberate mutations all caught; `kosh-eval` CLI added |
| M2 Local store | **Done** | `crates/kosh-store`: schema enforces immutable posted documents, append-only stock ledger, non-negative balanced journal lines, hash-chained audit. 17 behaviour tests pass. **1,000 SIGKILL-during-commit runs committed 5,818 sales with no partial sale** (`tests/fault_injection.rs`, now in CI at 200 runs) |
| M5 Spike F-2 | **Done** | `research.md` Part D: 5 PASS, 2 FAIL. Decided the foundation |
| M3 Counter app | Not started | |
| M6 Gateway, Supabase | Not started | |
| M4/M7/M8 Back office, owner apps, P1 | Not started | |
| M9 Quality and final ledger | Not started | |


### M6 — cloud gateway and Supabase (2026-12-27)

Built: `services/gateway` (Fastify + Zod + node-postgres), PostgreSQL schema with forced RLS,
append-only event log, server-side re-pricing of every sale through the kosh-core WASM engine,
quarantine, variance cases, read-model pull by `server_version`.

**Verified here** (commands run, output read):
- 13 integration tests against local PostgreSQL 16, all passing: replay x100 -> one event;
  out-of-order gap refused with the missing sequence named; tampered total quarantined with
  its reason and never stored; cross-tenant read returns nothing and cross-tenant write is
  refused by RLS; no tenant set -> no rows (fails closed); pooled-connection tenant leak;
  append-only event log; revoked device's events held, not dropped; unknown device refused;
  malformed batch rejected with a reason.
- Mutation testing on the gateway: 4 deliberate defects introduced. 3 were caught
  immediately. **1 was not**: disabling the transaction-scoped tenant setting still passed,
  because the leak test exercised raw queries rather than `withTenant`. The test was rewritten
  to use the real path, now fails on that mutation and passes on the fix. Recorded because the
  original test gave false assurance.
- Two bugs found by these tests and fixed: the stock upsert had an inverted sign, so a sale
  *increased* stock; and `SUM` over `bigint` returned money as strings.

**Done on the hosted project:** Supabase project `koshos-pilot` created, Mumbai
(`ap-south-1`), free tier, ref `nltgouzpnrochlffpalw`. Schema applied; all nine tables report
RLS enabled; security advisors clean after pinning `search_path` on `current_tenant()` and
`refuse_mutation()` (the advisor flagged this, and `current_tenant()` is what every isolation
policy calls).

**Not done, and required before any real data:**
- Device authentication. Requests carry tenant and device *headers*, which identify but do not
  authenticate. Certificate or signed-token auth is specified and not implemented. The gateway
  must not face the public internet until it is.
- The `kosh_app` NOBYPASSRLS role has not been created on the hosted project; Supabase's own
  roles bypass RLS.
- The isolation guarantees were verified against local PostgreSQL, not against the hosted
  project.


## 14. Final ledger (2026-12-27)

Branch `claude/inspiring-goldberg-2t2sjs`. No PR opened, main untouched.

### Verified here (command run, output read)
| Item | Evidence |
|---|---|
| Rules engine | `cargo test --workspace` all green; 459 golden vectors identical natively and in WASM (`tools/wasm_check.mjs`); 4/4 mutation checks caught |
| Local store | 17 + 22 + 10 tests; 1,000 SIGKILL-mid-commit runs, no partial sale (re-run after migration 002 and the argon2 change) |
| GST/books | GSTR-1/3B tables reconcile to the trial balance; 10 tests, 5/5 mutants caught |
| Controls | Period lock enforced by schema trigger and cannot be reopened; expenses; PO + three-way match; 22 tests, 6/6 mutants caught |
| PINs | argon2id, OS random salt (`getrandom`), test covers wrong/corrupt/empty |
| Gateway | 13 PostgreSQL integration tests: replay x100, gaps, tamper quarantine, cross-tenant read/write, fail-closed, pooled-connection leak (mutation-proven), append-only log |
| Counter UI | 12 browser tests, keyboard-only checkout, offline and printer-failure paths |
| Back office UI | 14 browser tests, 4/4 mutants caught |
| Lint/format | `cargo fmt`, `cargo clippy --workspace --all-targets -D warnings` clean |
| Supabase | Project `koshos-pilot`, Mumbai, free tier; schema applied; security advisors clean |

### Built but NOT verified
- Tauri shell (`apps/counter/src-tauri`): cannot compile here (no GTK/WebKit). Windows CI job added, **never run**.
- All GitHub Actions workflows: **never run on GitHub**.
- `commands.rs` logic that has no equivalent test (scan, hold/recall, print queue).

### Not built (scope cut, said plainly)
- Flutter owner app (no toolchain here).
- Promotion and loyalty are in `kosh-core` with vectors but **not wired** into the counter, store or screens.
- Label printing, licensing/activation, reminders, store-hub LAN mode.
- Gateway endpoints the back office needs (`/v1/daybook`, `/stock`, `/khata`, `/gst`, `/pl`, `/trial-balance`, `/attention`): back office runs on a sample shop only.
- Counter-to-gateway sync client (outbox exists locally; nothing sends it).
- Purchase tax on direct receipts without a supplier invoice posts zero input GST.
- Free goods show as "over-received" in the three-way match (stated in its caveats).

### Security: open items before any real shop data
1. **Device authentication is absent** (headers identify, do not authenticate). Gateway must not face the internet.
2. `kosh_app` NOBYPASSRLS role not yet created on the hosted Supabase project.
3. Isolation verified on local PostgreSQL, not on the hosted project.
4. Database encryption at rest (SQLCipher/DPAPI) is a stub: `DevFileKeyStore` is development only.
5. No `security-review` / `code-review` skill pass was run on the whole codebase.

### External validation required
Windows build/installer/signing and WebView2; real printer, scale, scanner, drawer; CA/accountant review of the posting matrix, GST tables and `review/KoshOS_accountant_CA_review_pack.docx`; DPDP wording; hosted-Postgres isolation re-test; first run of all CI.

### Skills/tools actually used this stretch
Playwright (pre-installed Chromium), Supabase MCP (create project, apply migration, advisors). No skill invoked.
