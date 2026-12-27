# KoshOS — research.md (Gate 2, first pass)

Date checked for every source below: **2026-12-27**. Status: **first pass, not exhaustive.** Only public vendor marketing pages and official GST/PIB pages were consulted. No authenticated or native application (desktop, Android, backend) of any competitor was inspected, so native behaviour is `UNVERIFIED` throughout. No REA evidence bundles were available (see `project_state.md`).

Label set: `V-OBSERVED` `OFFICIALLY-DOCUMENTED` `INDEPENDENTLY-VERIFIED` `THIRD-PARTY-REPORTED` `INFERRED` `UNVERIFIED` `UNKNOWN` `CONTRADICTED`.
"Read directly" = the page was fetched and its text searched. "Search summary only" = I saw only a search tool's summary of the page, so the claim is as strong as that summary and no stronger.

## 1. Source register

| ID | Source | URL | How read | What it proves | What it does not prove |
|---|---|---|---|---|---|
| S01 | Vyapar POS billing page | https://vyaparapp.in/free/pos-billing-software | Read directly | Vyapar *states* it supports multi-counter billing with sync, loyalty points, batch numbers with expiry alerts, weighing scale (USB/Bluetooth), cash drawer, offline use, multi-device sync; lists Desktop plans Gold / Retail Pro / Platinum | Real behaviour, concurrency, conflict handling; which plan unlocks multi-counter (not stated); unit conversion, Khata, API (not on this page); the plan table shows ₹308/month for both Gold and Retail Pro, so the price mapping is unreliable |
| S02 | GoFrugal supermarket POS page | https://www.gofrugal.com/retail/supermarket-pos/ | Read directly | GoFrugal *states* offline billing, multi-counter use (customer case: seven counters), weighing-scale integration, batch-wise inventory with damage/expiry entries "with automatic posting in accounts", loyalty/CRM, 75+ offer families, multi-store | Edition names, pricing/licensing, PO-GIN-GRN reconciliation, GMROI (none appear on this page); real offline conflict behaviour |
| S03 | myBillBook homepage | https://mybillbook.in/ | Read directly | myBillBook *states* POS billing with "multiple counters with real-time sync", batch tracking, expiry management, loyalty points, WhatsApp/SMS reminders with UPI links, mobile + desktop | Plan prices (the ₹ figures on the page are demo data inside mock-ups, not prices); which plan includes POS; offline behaviour (not stated); batch/expiry depth |
| S04 | Marg supermarket page | https://margcompusoft.com/supermarket-software.html | **Not opened.** TLS certificate verification failed from this environment; I did not bypass it. Search summary only | Per summary: batch/expiry tracking, near-expiry alerts, barcode, PLU for weighed items, multi-counter checkout | Everything. Treat all Marg rows as `UNVERIFIED` |
| S05 | Marg support pages | https://care.margcompusoft.com/ (several pages) | Search summary only | Per summary: Control Room near-expiry days setting, expiry display while billing, batch expiry edit, breakage/expiry issue entry | Which edition applies; whether supermarket scheme handling exists |
| S06 | Vendor pricing | various vendor pages | Search summary only | Pricing pages disagree across pages and tiers for myBillBook and Vyapar | Any current price. **No competitor price is established.** |
| S07 | PIB backgrounder "GST Reforms 2025" | https://static.pib.gov.in/WriteReadData/specificdocs/documents/2025/sep/doc202594628401.pdf | Read directly (PDF text) | Official government statement of a two-slab GST structure (5%, 18%), a 40% rate for specified luxury/sin goods, effective 22 Sep 2025, with tobacco/pan masala treated separately | The item-by-item rate schedule (that is in CBIC notifications, not read) |
| S08 | e-Invoice portal advisory pages | https://einvoice6.gst.gov.in/content/e-invoicing-mandate-extended-to-businesses-with-an-atto-of-rs-5-cr/ | Search summary only | Official site states ₹5 crore threshold from 1 Aug 2023 under Notification 10/2023-Central Tax | The notification text; any later change |
| S09 | HSN advisories | https://www.pib.gov.in/PressReleasePage.aspx?PRID=1708713 and https://tutorial.gst.gov.in/downloads/news/updated_advisory_hsn_table12_25042025.pdf | Search summary only | 4-digit HSN up to ₹5 cr turnover, 6-digit above (Notification 78/2020-CT); GSTR-1/1A Table 12 HSN reporting phases, Phase 3 from May 2025 | Current obligations for a given store; confirm with CA |
| S10 | CGST Rules PDF | https://cbic-gst.gov.in/pdf/18052021-CGST-Rules-2017-Part-A-Rules.pdf | Search summary only | Invoice serial number up to 16 characters, alphanumeric plus `-` and `/`, unique per financial year | Rule text as currently amended; any ₹200 consolidated-invoice rule (**not found, do not rely on it**) |
| S11 | DPDP Rules 2025 | https://www.pib.gov.in/PressReleasePage.aspx?PRID=2190655 | Search summary only | Rules notified 14 Nov 2025 with phased commencement; data-fiduciary obligations reported as taking effect around 13 May 2027 | Exact commencement clauses; consult the Gazette text |
| S12 | e-invoice scope change (secondary) | https://taxguru.in/goods-and-service-tax/gst-invoicing-impact-notification-no-04-2026-central-tax-dated-26-10-2026.html | Search summary only; `THIRD-PARTY-REPORTED` | A reported Notification 04/2026-CT (26 Oct 2026) widening e-invoicing scope from 1 Jan 2027, threshold unchanged | Must be confirmed on cbic-gst.gov.in before any design depends on it |
| S13 | Composition scheme (secondary blogs) | e.g. https://razorpay.com/learn/gst-composition-scheme-benefits/ | Search summary only; `THIRD-PARTY-REPORTED` | Commonly cited: ₹1.5 cr limit (₹75 lakh in some states), 1% for traders, no ITC, restrictions on inter-state sales | Official text (Section 10 CGST Act, Rule 5) not read |

## 2. Competitor capability benchmark (claims, not measurements)

Cell format: label · source. "—" = not found in the sources read.

| Capability | myBillBook | Marg ERP 9+ / MargBooks | GoFrugal RetailEasy | Vyapar |
|---|---|---|---|---|
| Multi-counter billing | OFFICIALLY-DOCUMENTED (claim) · S03 | UNVERIFIED · S04 | OFFICIALLY-DOCUMENTED (case study) · S02 | OFFICIALLY-DOCUMENTED (claim) · S01 |
| Offline operation | not stated on page read · S03 | UNKNOWN | OFFICIALLY-DOCUMENTED · S02 | OFFICIALLY-DOCUMENTED · S01 |
| Batch / expiry | OFFICIALLY-DOCUMENTED (claim; depth UNKNOWN) · S03 | UNVERIFIED (strongest in V1 hypothesis) · S04, S05 | OFFICIALLY-DOCUMENTED · S02 | OFFICIALLY-DOCUMENTED · S01 |
| Weighing scale / weight barcodes | — | UNVERIFIED · S04 | OFFICIALLY-DOCUMENTED (scale); price/weight-embedded barcode not on page · S02 | OFFICIALLY-DOCUMENTED (scale, Retail Pro tier) · S01 |
| Loyalty | OFFICIALLY-DOCUMENTED · S03 | — | OFFICIALLY-DOCUMENTED · S02 | OFFICIALLY-DOCUMENTED · S01 |
| Reminders (WhatsApp/SMS) | OFFICIALLY-DOCUMENTED · S03 | — | OFFICIALLY-DOCUMENTED (SMS/WhatsApp promotions) · S02 | WhatsApp integration listed on Gold plan · S01 |
| Trade schemes / free qty | — | UNVERIFIED (appears on pharma page only) · S04 | "75+ offer families" for sales offers · S02; purchase schemes UNKNOWN | — |
| Procurement (PO/GRN/3-way) | — | UNKNOWN | UNVERIFIED (search summary of other pages only) | — |
| Double-entry accounting | not read | UNVERIFIED | automatic posting of damage/expiry to accounts · S02 | not read |
| Multi-store / HQ | not read | UNKNOWN | OFFICIALLY-DOCUMENTED · S02 | multiple firms; multi-store UNKNOWN · S01 |
| Hardware (drawer, printer) | thermal receipts UNVERIFIED | UNVERIFIED | OFFICIALLY-DOCUMENTED (printers, scanners, scales) · S02 | OFFICIALLY-DOCUMENTED (drawer, scanner, printer, scale) · S01 |
| Pricing | conflicting · S06 | UNKNOWN | UNKNOWN | desktop from ~₹308/month billed annually + 18% GST per S01; conflicts elsewhere · S06 |

### 2.1 Re-check of inherited (V1) hypotheses

| V1 hypothesis (from master prompt) | Result |
|---|---|
| Vyapar lacks native loyalty | **CONTRADICTED** by Vyapar's own page (S01: "Loyalty Points", Retail Pro tier). Vendor claim only, behaviour unverified. |
| Vyapar weak on multi-counter | **CONTRADICTED as stated** by S01 ("Multiple Billing Counters", with sync). Concurrency quality `UNVERIFIED`; tier not stated. |
| Vyapar lacks advanced expiry/batch automation | **Partly CONTRADICTED**: S01 claims batch numbers, expiry tracking and advance alerts. Depth (FEFO, expired-sale blocks) `UNVERIFIED`. |
| Vyapar public API missing | UNKNOWN (not on page read) |
| myBillBook has less supermarket batch/expiry depth | UNVERIFIED. S03 claims batch tracking and expiry management; depth not observable. |
| myBillBook limited in offline multi-counter | UNVERIFIED. S03 claims multi-counter real-time sync and does not mention offline. |
| GoFrugal strengths: multi-counter, scale, offline, loyalty | Supported as vendor claims (S02). PO/GIN/GRN, GMROI, add-on pricing complexity, API limits remain `UNVERIFIED`. |
| Marg strengths (batch, schemes, MIS, double-entry, learning curve) | All `UNVERIFIED` (S04 not opened). "Older UX / steeper learning curve" is an opinion with no source. |

**Implication:** the V1 "gap" narrative against Vyapar and myBillBook is not safe to build on. KoshOS differentiation must come from measured performance, offline correctness under contention, cost integrity (historical COGS), cross-module consistency and owner explainability, not from "they lack X". Verifying those competitor claims needs hands-on trials (free trials exist per S01) or owner-supplied access.

## 3. Regulatory and compliance register (software functionality ≠ legal validation)

| Topic | Finding | Label | Design consequence |
|---|---|---|---|
| GST rate structure | 5% and 18% standard slabs plus 40% for specified goods from 22 Sep 2025 (S07) | INDEPENDENTLY-VERIFIED against the PIB document (policy summary, not the notifications) | Tax rates must be effective-dated data per HSN, never constants; historical bills keep their snapshot. Rate edits need approval and audit. |
| e-invoicing | ₹5 cr AATO threshold, from 1 Aug 2023 (S08); scope change reported from 1 Jan 2027 (S12) | OFFICIALLY-DOCUMENTED / THIRD-PARTY-REPORTED | Likely irrelevant to a B2C-heavy supermarket unless AATO exceeds ₹5 cr and it makes B2B sales; keep as a P1/P2 module behind a provider adapter. Confirm S12 first. |
| HSN digits | 4 (≤₹5 cr) / 6 (>₹5 cr) (S09) | OFFICIALLY-DOCUMENTED (summary) | Store full 8-digit HSN where known; per-tenant minimum digits setting. |
| Invoice numbering | ≤16 chars, alphanumeric, `-` `/`, unique per FY (S10) | OFFICIALLY-DOCUMENTED (summary) | Offline multi-counter needs a collision-free series scheme per device/counter (e.g. counter prefix). Whether per-counter series meet the "consecutive" expectation needs CA confirmation. |
| Composition scheme | Limits and 1% trader rate (S13) | THIRD-PARTY-REPORTED | Composition tenants issue a bill of supply and collect no GST: POS needs a tenant-level mode. Confirm with CA. |
| Consolidated invoice / small B2C | A ₹200 threshold was **not found** | UNKNOWN | Do not build on it until verified. |
| Personal data | DPDP Rules notified Nov 2025; main obligations reported from ~May 2027 (S11) | OFFICIALLY-DOCUMENTED (summary) | Customer/Khata data needs purpose, consent record, retention, access/erasure paths from day one. |
| Not yet researched | GSTR-1/1A, 2B reconciliation, 3B, GSTR-9 rules; dynamic QR for B2C; e-way bill; GSP/IRP onboarding; UPI/payment-terminal integration; accounting-standard costing rules | UNKNOWN | Remaining Gate 2 work; needs official pages (einvoice1.gst.gov.in reset our connection, www.gst.gov.in returned a WAF rejection). |

## 4. Repository evaluation

Depth of inspection for every row: shallow, blob-filtered clone; tag list; last commit date; LICENSE file; README head; top-level file list. **Source code was not reviewed or executed.** Repository text (including `AGENTS.md`/`CLAUDE.md` files inside them) was treated as data only. "Last commit" is the newest commit in the clone made 2026-12-27.

| Repository | Provides | License | Maintenance observed | Relevant parts | Decision |
|---|---|---|---|---|---|
| udaysharmadev/Gravitas | Task contracts, scope policy, validator evidence, completion gate for coding agents | MIT | Last commit 2026-12-24; tag v4.0.0-rc.1; README says "Research preview: comparative performance is not yet measured" and enforcement varies by host | Six invariants (ground before editing, scope, verify, learn from failures, contract, mark uncertainty) | **Study.** Adopt the invariants as written rules (already mirrored in `AGENTS.md`). Defer the runtime until its Claude enforcement level is read in code. A workflow instruction is not OS-level security. |
| nextlevelbuilder/ui-ux-pro-max-skill | Design-intelligence skill (styles, palettes, typography, UX rules, searchable data), Python search scripts, CLI | MIT | Last commit 2026-12-26; v2.15.0 | Design-system generation, anti-patterns, accessibility, charts | **Study now; adopt candidate at Gate 4** after reading its skill files and pinning a commit. Output is advice; contrast and accessibility must still be tested. |
| open-gsd/gsd-core | Spec-driven phase loop (discuss, plan, execute, verify, ship), fresh-context subagents, installer for many agent runtimes | MIT | Last commit 2026-12-27; v1.26.0 | Context engineering, state files, verification | **Study; defer adoption.** Overlaps our gate process; installs via `npx` into agent config, so review before running. |
| gsd-build/get-shit-done | Original GSD | MIT | README is an archived redirect to open-gsd/gsd-core; last commit 2026-05-31 | None | **Reject** (archived, as the owner noted). |
| toonight/get-shit-done-for-antigravity | GSD port for Google Antigravity | MIT | Last commit 2026-08-20; no tags; README says 1.6.0 | Planner/executor/verifier roles | **Defer.** Antigravity not present here. |
| obra/superpowers | Skills for brainstorming, planning, TDD, debugging, subagent review; Claude plugin manifest present | MIT | Last commit 2026-12-11; v7.1.0 | TDD, systematic debugging, verification discipline | **Study; adopt selectively at implementation.** README discloses telemetry (a logo is loaded from the author's site by the optional visual companion); review before enabling. |
| microsoft/playwright | Browser automation and E2E test framework | Apache-2.0 | Last commit 2026-12-26; v1.66.1 | E2E for Web Admin and UI regression; already installed here | **Adopt.** Testing the Tauri/WebView2 desktop shell with it is `INFERRED`-limited; plan a separate desktop E2E approach and validate on Windows. |
| motiondivision/motion | Motion (formerly Framer Motion) | MIT | Last commit 2026-12-15; v15.0.3 | README: `npm install motion`, `import { motion } from "motion/react"`, "Framer Motion is now Motion" | **Adopt for Owner/Manager UI only.** Do not use legacy `framer-motion` imports. No animation in cashier checkout. |
| tailwindlabs/tailwindcss | Utility CSS framework | MIT | Last commit 2026-12-09; v4.3.5 | Tokens, theming | **Adopt.** |
| tauri-apps/tauri | Desktop shell (Rust + system webview) | MIT or Apache-2.0 (both license files present) | Last commit 2026-12-23; tauri-v2.13.1 | Windows POS shell, IPC commands | **Adopt, pending Windows proof** (WebView2, installer, auto-update signing, printer and serial access). Cannot be validated in this Linux environment. |
| facebook/react | UI library | MIT | Last commit 2026-12-24; v19.3.1 | UI | **Adopt.** |
| fastify/fastify | Node HTTP framework | MIT | Last commit 2026-12-23; stable v5.12.10; v6 only alpha/rc | API | **Adopt v5**; reconsider v6 after stable. |
| drizzle-team/drizzle-orm | TypeScript SQL ORM and migrations | Apache-2.0 | Last commit 2026-11-13; stable 0.45.4; v1.0.0 only at rc.6 | Schema, migrations | **Adopt with conditions.** Pin a version; verify RLS/policy support, Postgres features and migration safety before committing. Alternatives not yet evaluated. |
| colinhacks/zod | Schema validation | MIT | Last commit 2026-12-23; v4.6.7 | Shared contracts in TypeScript | **Adopt.** Does not by itself solve cross-language contract sharing. |
| redis/redis | In-memory data store | Code from Redis 8 is offered under RSALv2, SSPLv1 or AGPLv3 (LICENSE.txt) | Active (2026-12-25) | BullMQ backing store | **Defer / avoid as a production dependency** until legal review. Redis ≤7 is under an older permissive license; alternatives such as Valkey were **not inspected**. |
| taskforcesh/bullmq | Queue library | MIT | Last commit 2026-12-26 | Background jobs | **Defer.** README describes it as Redis-based, so it inherits the Redis decision. Prefer a PostgreSQL-backed queue for P0 (proposal, not yet evaluated). |
| flutter/flutter | Mobile framework | BSD-style (LICENSE text) | Last commit 2026-12-25; tag 3.50.4 | Phase 4 mobile | **Adopt for mobile phase.** Not installed here. |
| simolus3/drift | Dart SQLite layer | MIT | Last commit 2026-12-26; v4.5.1 | Mobile local DB | **Adopt for mobile phase.** SQLCipher compatibility `UNVERIFIED`. |
| rusqlite/rusqlite | Rust SQLite bindings | MIT | Last commit 2026-12-26; v0.44.0 | Desktop local DB; Cargo features include `bundled-sqlcipher` | **Adopt.** |
| sqlcipher/sqlcipher | Encrypted SQLite | BSD-style (Zetetic) | Last commit 2026-12-13 | Local DB encryption | **Adopt candidate.** Key management is still undesigned. |
| serialport/serialport-rs | Rust serial port crate | MPL-2.0 | Last commit 2026-11-23; v4.10.1 | Scales, scanners, pole display | **Adopt** (file-level copyleft; fine for linking, track modifications). |
| fabienbellanger/escpos-rs | Rust ESC/POS crate (named by search; **repo not cloned**) | MIT per crates.io summary | UNVERIFIED | Receipt printing | **Study.** Other ESC/POS libraries (TS/Dart, TSPL/ZPL) not yet identified. |
| lucide-icons/lucide | Icon set | ISC | Last commit 2026-12-25; latest version ambiguous from tags | Icons | **Adopt.** |
| postgres/postgres | Database | PostgreSQL License | Active (2026-12-26); REL_18_7 and REL_19_0 tags seen | Cloud DB, RLS | **Adopt.** Choose a supported major version deliberately; V1's "16" is a decision to revisit. Local psql here is 16.16. |

Rust and TypeScript language repositories were not cloned; their toolchains are installed locally (rustc 1.100.1, Node 22.24.0).

## 5. Gaps that block a complete Gate 2

1. Marg: certificate failure on margcompusoft.com means nothing about Marg is directly read. Options: owner allows a retry later, supplies brochures, or a trial.
2. Competitor pricing, plan boundaries and edition names (all four).
3. Procurement, accounting, scheme and unit-conversion depth for every competitor. No native inspection.
4. Official GST pages not opened: notification texts, GSTR guides, e-invoice portal (connection reset), dynamic QR rules.
5. Third-party hardware: no scale-protocol or printer-model data (needs pilot-store hardware list).
6. Independent user-review evidence for any competitor: none collected.
