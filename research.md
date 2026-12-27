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

---

# Part B — Open-source repository investigation (Stages 1–4, 2026-12-27)

Scope: the owner's 42 repositories, 17 additional ones the owner named, and 5 found by GitHub search (64 in all, deduplicated). Clones are shallow, blob-filtered, read-only references in `reference-repos/` (git-ignored; regenerate with `tools/repo_inventory.py reference-repos/_meta/repos.txt`). Archive flags and GitHub's licence detection come from the GitHub search API (`tools/repo_github_meta.sh`); licences in the table were **read from the files themselves**, because GitHub returned NOASSERTION for 10 of them.

**Depth codes:** L1 = metadata, licence and README read; L2 = plus project structure, manifests and relevant directories; L3 = specific implementation files read (paths below). **No upstream test suite was executed**: an attempt to run one (escpos-rs) was blocked by the session's safety policy for running third-party code, so "test evidence" below means test files counted/read, not results. Nothing was built or run from these repositories.

## B0. Evidence levels (corrected 2026-12-27)

| Level | Repositories | What was done |
|---|---|---|
| Inventory completed | 64 of 64 | existence, default branch, commit SHA, archived flag, last commit |
| Licence and manifest inspection | 64 of 64 (top-level only) | licence files read (10 that GitHub could not classify were read by hand); manifest licence fields; **not done:** transitive dependencies, bundled assets, OCR model licences, per-module OCA licences |
| README and folder-structure inspection (L1/L2) | 56 | README head, file tree, manifests; 34 of them (L1) little beyond that |
| Implementation-level code inspection (L3) | **8** (not nine, as an earlier report said): ERPNext, Odoo, LoyaltyOS, OfferKit, mybillbook_scrape, escpos-rs, tauri-plugin-thermal-printer, FloCafe | specific implementation files read (paths in B2) |
| Tests actually executed | upstream suites: **1 attempt** (escpos-rs `cargo test`, did not compile with default features). KoshOS-authored functional tests against Odoo 19.0: 52 cases in Part C | upstream Odoo, ERPNext and other suites were **not** run |
| Tests merely read or counted | counts in B2 (e.g. Odoo POS 34 test files, LoyaltyOS 115, OfferKit core 10) | file counts only; contents not reviewed |

Nothing in this part is a full code audit of any repository. Odoo received the deepest treatment (code reading plus the F-1 spike on 19.0); ERPNext was read but never run.

## B1. Inventory and licence table

| Repository | Branch | Commit inspected | Last commit | Archived | Licence (as read) | Depth | Decision |
|---|---|---|---|---|---|---|---|
| [Akshit1018/S.RetailBuddy](https://github.com/Akshit1018/S.RetailBuddy) | main | `a4b5206ca776` | 2026-08-17 | no | MIT | L2 | Reference: small (1 star); offline-queue idea only |
| [apache/ofbiz-framework](https://github.com/apache/ofbiz-framework) | trunk | `a11e1dda2e9d` | 2026-12-24 | no | Apache-2.0 | L1 | Reference only: Java framework, low fit for this stack |
| [apache/pouchdb](https://github.com/apache/pouchdb) | master | `52f0437f4cb5` | 2026-12-12 | no | Apache-2.0 | L1 | Rejected: CouchDB document-revision model, needs CouchDB server |
| [apache/superset](https://github.com/apache/superset) | master | `3b465c447174` | 2026-12-27 | no | Apache-2.0 | L1 | Deferred (P2): optional separate BI service |
| [apoorvanand/OpenLoyalty](https://github.com/apoorvanand/OpenLoyalty) | master | `8c8735c70872` | 2019-11-13 | no | Custom 'Open Loyalty Licence based on MIT': free only non-commercial or up to 200 customers | L2 | Rejected: commercial limit; last code 2019 |
| [automerge/automerge](https://github.com/automerge/automerge) | main | `bc2d09ef5267` | 2026-12-18 | no | MIT | L1 | Rejected for sales/stock/ledger: CRDT merge does not preserve accounting semantics |
| [binkowskidawid/pointflow](https://github.com/binkowskidawid/pointflow) | main | `6d6ff48772f2` | 2026-04-13 | no | MIT | L2 | Reference: event contracts; only 4 test files |
| [colinhacks/zod](https://github.com/colinhacks/zod) | main | `43ef1883df72` | 2026-12-23 | no | MIT | L1 | Selected: TS validation |
| [docling-project/docling](https://github.com/docling-project/docling) | main | `97a0c7a8d44d` | 2026-12-26 | no | MIT (code); model licences not yet checked) | L2 | Selected (P2): supplier-invoice PDF/table extraction as separate service, human verification before posting |
| [drizzle-team/drizzle-orm](https://github.com/drizzle-team/drizzle-orm) | main | `3bcb6a27ec1f` | 2026-11-13 | no | Apache-2.0 | L1 | Candidate (D-06 spike) |
| [fabienbellanger/escpos-rs](https://github.com/fabienbellanger/escpos-rs) | main | `46a82c3d54c9` | 2026-11-25 | no | MIT | L3 | Candidate dependency: USB/serial/Windows usbprint drivers (S-05) |
| [fastify/fastify](https://github.com/fastify/fastify) | main | `683453c4734e` | 2026-12-23 | no | MIT | L1 | Selected if a custom gateway is kept (D-06/D-15) |
| [flutter/flutter](https://github.com/flutter/flutter) | master | `df2f99c347cf` | 2026-12-25 | no | BSD-3-Clause | L1 | Selected (P1): owner mobile app |
| [frappe/erpnext](https://github.com/frappe/erpnext) | develop | `d5f4810f81b1` | 2026-12-25 | no | GPL-3.0 | L3 | Foundation candidate A (not selected, not executed); reference only: GPL, no code reuse into proprietary components |
| [frappe/erpnext_gst_compliance](https://github.com/frappe/erpnext_gst_compliance) | master | `bd78ba4556f5` | 2022-01-06 | **yes** | GPL-3.0 (license.txt); GitHub: archived | L1 | Rejected: archived 2022; historical reference only |
| [FreeOpenSourcePOS/FloCafe](https://github.com/FreeOpenSourcePOS/FloCafe) | main | `352d8642abda` | 2026-12-26 | no | MIT | L3 | Reference/adapt: offline-first rules, data-only tax packs, rounding policies |
| [Garletz/escpos-virtual-printer-emulator](https://github.com/Garletz/escpos-virtual-printer-emulator) | main | `bbaba47df40a` | 2026-08-09 | no | MIT | L1 | Dev tool candidate for printer tests |
| [inventree/InvenTree](https://github.com/inventree/InvenTree) | master | `a806b9f5e0e1` | 2026-12-27 | no | MIT | L2 | Reference: stock traceability (StockItem, tracking history, batch, expiry) |
| [jvillatox/loyaltyos](https://github.com/jvillatox/loyaltyos) | main | `9adbae8fac5a` | 2026-12-19 | no | MIT | L3 | Selected (P1): adapt points ledger model (idempotency keys, reversal links, expiring point lots, tiers, approvals) |
| [lucide-icons/lucide](https://github.com/lucide-icons/lucide) | main | `d12716834ef2` | 2026-12-25 | no | ISC (repo also has brand-logo statement) | L1 | Selected: direct dependency |
| [luis3132/tauri-plugin-thermal-printer](https://github.com/luis3132/tauri-plugin-thermal-printer) | main | `bbfc360ff94d` | 2026-12-23 | no | MIT | L3 | Candidate dependency: Windows spooler printing, queue, raster (S-05) |
| [metabase/metabase](https://github.com/metabase/metabase) | master | `af2e93302afc` | 2026-12-26 | no | AGPL-3.0 outside enterprise/; Metabase Commercial Licence inside enterprise/ and for embedding | L2 | Not selected for P0/P1. Embedding is possible by three routes (AGPL open source, embedding licence, commercial licence), each with conditions; see B2 |
| [metafloor/bwip-js](https://github.com/metafloor/bwip-js) | master | `4dcf6129ba4b` | 2026-08-19 | no | MIT (bundled Inconsolata font: OFL; canvas-toblob/FileSaver: MIT) | L2 | Selected (P1): barcode/label image generation in UI and PDFs |
| [microsoft/playwright](https://github.com/microsoft/playwright) | main | `08ed21cb8b9b` | 2026-12-26 | no | Apache-2.0 | L1 | Selected: dev/test dependency |
| [motiondivision/motion](https://github.com/motiondivision/motion) | main | `95c12c662daf` | 2026-12-15 | no | MIT | L1 | Selected: owner/manager UI only |
| [Musab1khan/KLiK_PoS](https://github.com/Musab1khan/KLiK_PoS) | 04/nov | `4032d2e7a916` | 2025-11-10 | no | AGPL-3.0 | L2 | Reference only: network copyleft |
| [neondatabase/electric](https://github.com/neondatabase/electric) | main | `3f9809fb0bd8` | 2026-10-06 | no | Apache-2.0 | L2 | Not selected: read-path only by its own README; writes remain ours |
| [OCA/l10n-india](https://github.com/OCA/l10n-india) | 19.0 | `1b3b0c1e978e` | 2025-09-30 | no | AGPL-3.0 | L2 | Not usable: no modules on branches 14.0-19.0 (scaffolding only) |
| [OCA/stock-logistics-barcode](https://github.com/OCA/stock-logistics-barcode) | 19.0 | `e57881ba6f58` | 2026-11-11 | no | AGPL-3.0 | L1 | Same as above |
| [OCA/stock-logistics-interfaces](https://github.com/OCA/stock-logistics-interfaces) | 18.0 | `dbafdac2edc0` | 2026-11-06 | no | AGPL-3.0 | L1 | Same as above |
| [OCA/stock-logistics-orderpoint](https://github.com/OCA/stock-logistics-orderpoint) | 19.0 | `4f5e5c4518b4` | 2026-11-11 | no | AGPL-3.0 | L1 | Same as above |
| [OCA/stock-logistics-warehouse](https://github.com/OCA/stock-logistics-warehouse) | 19.0 | `7b3fb302b558` | 2026-12-26 | no | AGPL-3.0 | L1 | Only relevant if Odoo is adopted; per-module licence check needed then |
| [odoo/odoo](https://github.com/odoo/odoo) | 20.0 | `5baf35cafb92` | 2026-12-27 | no | LGPL-3.0 (core and checked addons: point_of_sale, l10n_in, l10n_in_pos, loyalty, pos_loyalty, iot_drivers) | L3 | Under evaluation: F-1 spike run on 19.0 (research.md Part C); not selected as foundation; open question is whether it can act as back office behind a native counter |
| [offerkit/offerkit](https://github.com/offerkit/offerkit) | main | `bdd7ad257d1a` | 2026-11-20 | no | MIT | L3 | Selected (P1): adapt promotion/discount stacking (integer minor units, bps, half-away rounding) |
| [openboxes/openboxes](https://github.com/openboxes/openboxes) | develop | `dcec6a798b75` | 2026-12-23 | no | EPL-1.0 | L2 | Reference only (weak copyleft; Grails/Java) |
| [opensourcepos/opensourcepos](https://github.com/opensourcepos/opensourcepos) | master | `d663c61053ba` | 2026-12-20 | no | MIT + extra terms: no copyright claim; OSPOS footer must stay visible on every page | L2 | Reference only: footer clause is incompatible with KoshOS branding |
| [PaddlePaddle/PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) | main | `5cf92330404e` | 2026-12-03 | no | Apache-2.0 (code); model licences not yet checked | L1 | Alternative (P2) for scanned images |
| [pandutpuu/kiranatrack](https://github.com/pandutpuu/kiranatrack) | main | `064ec0d2feff` | 2026-09-16 | no | No licence file | L2 | No reuse: rights not granted |
| [powersync-community/powersync-pos-demo](https://github.com/powersync-community/powersync-pos-demo) | main | `c204de3e6646` | 2025-12-15 | no | CC0-1.0 | L1 | Reference |
| [powersync-ja/powersync-js](https://github.com/powersync-ja/powersync-js) | main | `e4f152fbe45d` | 2026-12-23 | no | Apache-2.0 | L2 | Selected (P4): web owner view; Tauri plugin is alpha (0.0.7), not for the counter |
| [powersync-ja/powersync-service](https://github.com/powersync-ja/powersync-service) | main | `934685d69037` | 2026-12-24 | no | Apache-2.0 (root, libs, modules, packages checked) | L2 | Selected (P4/P7): sync service for owner devices; counter keeps its own event outbox in P0 |
| [powersync-ja/powersync.dart](https://github.com/powersync-ja/powersync.dart) | main | `caa725365020` | 2026-12-22 | no | Apache-2.0 per package (no root licence file) | L2 | Selected (P7): Flutter owner app sync |
| [python-escpos/python-escpos](https://github.com/python-escpos/python-escpos) | master | `02e96770cca3` | 2026-12-24 | no | MIT | L1 | Reference only (Python) |
| [radix-ui/primitives](https://github.com/radix-ui/primitives) | main | `ae67d893d5ba` | 2026-12-26 | no | MIT | L1 | Selected: accessible primitives under shadcn components |
| [recharts/recharts](https://github.com/recharts/recharts) | main | `ec1ec9948f67` | 2026-12-27 | no | MIT | L1 | Selected: direct dependency for owner charts |
| [resilient-tech/india-compliance](https://github.com/resilient-tech/india-compliance) | develop | `3b2180ff6291` | 2026-12-24 | no | GPL-3.0 | L2 | Reference only: active ERPNext GST/e-invoice app; GPL |
| [saleor/saleor](https://github.com/saleor/saleor) | main | `30e96205b5ec` | 2026-12-22 | no | BSD-3-Clause | L1 | Deferred (P2): online commerce |
| [saleor/saleor-dashboard](https://github.com/saleor/saleor-dashboard) | main | `8c99bf172c21` | 2026-12-22 | no | BSD-3-Clause | L1 | Deferred (P2) |
| [serialport/node-serialport](https://github.com/serialport/node-serialport) | main | `9fa68817b0b2` | 2026-01-02 | no | MIT | L1 | Not selected: Node; Rust stack uses serialport-rs |
| [serialport/serialport-rs](https://github.com/serialport/serialport-rs) | main | `246ac0cb87dd` | 2026-11-23 | no | MPL-2.0 | L2 | Selected: direct dependency (scales, serial scanners) |
| [shadcn-ui/ui](https://github.com/shadcn-ui/ui) | main | `7d685c2bd1f4` | 2026-12-25 | no | MIT | L1 | Selected: copy-in component source, restyled to KoshOS tokens |
| [squeakycheese75/open-incentives](https://github.com/squeakycheese75/open-incentives) | main | `a7fc782b63d4` | 2026-07-14 | no | MIT | L2 | Reference: Go rule-evaluation design |
| [suryaprakash-sp/mybillbook_scrape](https://github.com/suryaprakash-sp/mybillbook_scrape) | main | `5be968589c27` | 2025-11-09 | no | No licence file | L3 | No reuse: a client for myBillBook's private web API that exports a logged-in user's own inventory; not myBillBook source |
| [tailwindlabs/tailwindcss](https://github.com/tailwindlabs/tailwindcss) | main | `4a74dde2ee97` | 2026-12-09 | no | MIT | L1 | Selected: direct dependency |
| [TanStack/table](https://github.com/TanStack/table) | main | `1c9b27536fba` | 2026-12-24 | no | MIT | L1 | Selected: direct dependency for large grids |
| [tauri-apps/tauri](https://github.com/tauri-apps/tauri) | dev | `3da58562fd5b` | 2026-12-23 | no | Apache-2.0 OR MIT | L1 | Selected: counter desktop shell (Windows spike pending) |
| [tesseract-ocr/tesseract](https://github.com/tesseract-ocr/tesseract) | main | `a924623e6fde` | 2026-12-25 | no | Apache-2.0 | L1 | Fallback OCR engine (P2) |
| [U-Gaurav187/DukaanSaathi](https://github.com/U-Gaurav187/DukaanSaathi) | main | `51790fefdd8b` | 2026-12-03 | no | No licence file | L2 | No reuse: rights not granted |
| [ucraft-com/POS-Awesome](https://github.com/ucraft-com/POS-Awesome) | develop | `a86fd291ab18` | 2024-02-09 | no | GPL-3.0 | L2 | Reference only: copyleft, last push 2024-08, no offline layer found |
| [valkey-io/valkey](https://github.com/valkey-io/valkey) | unstable | `9cee125d69a4` | 2026-12-27 | no | BSD-3-Clause | L1 | Deferred: only if a cache/queue is proven necessary (Redis 8+ licence avoided) |
| [yjs/yjs](https://github.com/yjs/yjs) | main | `6f37fde1837f` | 2026-12-26 | no | MIT | L1 | Rejected for sales/stock/ledger (same reason) |
| [zxing-cpp/zxing-cpp](https://github.com/zxing-cpp/zxing-cpp) | master | `f7a6cf76bcd7` | 2026-12-26 | no | Apache-2.0 | L2 | Selected (P1): camera scanning on mobile/tablet; wrappers incl. android, ios, rust, wasm |
| [zxing-js/library](https://github.com/zxing-js/library) | master | `1722d0744fb5` | 2026-04-29 | no | Apache-2.0 | L1 | Rejected: README says maintenance mode only |
| [zxing/zxing](https://github.com/zxing/zxing) | master | `9ffe6068c4d6` | 2026-12-25 | no | Apache-2.0 | L1 | Rejected: README says maintenance mode only |

## B2. Code-level findings that drive decisions

**ERPNext** (`frappe/erpnext` @ `d5f4810f81b1`)
- `erpnext/stock/valuation.py`: `FIFOValuation.add_stock(qty: float, rate: float)`; quantities and rates are Python floats; `stock_ledger_entry.json` stores `actual_qty` as Float and values as Currency.
- `erpnext/accounts/general_ledger.py` `get_debit_credit_allowance()`: a debit/credit mismatch of up to 0.5 (most vouchers) is accepted and balanced by `make_round_off_gle()`.
- `erpnext/accounts/utils.py` lines ~1875–1891 (`repost_gle_for_stock_vouchers`): when a backdated stock entry changes valuation, the existing ledger entries of the affected vouchers are compared with the expected ones and, if different, **deleted and recreated** (`_delete_accounting_ledger_entries` then `make_gl_entries(from_repost=True)`), driven by `repost_item_valuation.py`. Recalculating later valuations after a backdated receipt is normal perpetual-inventory behaviour, not a defect. It conflicts with the *KoshOS* rule that posted records never change and a sale's COGS is frozen, because the posted COGS entry of an earlier sale is rewritten in place. ERPNext also has controls: `stock_frozen_upto` in Stock Settings and `validate_stock_frozen_by_closing_entry` in `stock_ledger.py` (blocks stock transactions dated before a closed period). A worked example comparing ERPNext-as-read, Odoo-as-observed and the KoshOS rule is in Part C §C6; the ERPNext column is a clean-room model of the code as read, **not an execution of ERPNext**.
- POS (`erpnext/selling/page/point_of_sale/pos_controller.js`): 12 server calls; no file in the repository matches "offline". POS needs the server.
- GST lives in the separate GPL app `resilient-tech/india-compliance` (active); `frappe/erpnext_gst_compliance` is archived (2022).

**Odoo Community** (`odoo/odoo` 20.0 @ `5baf35cafb92`, LGPL-3)
- India in core, all `LGPL-3` per manifest: `l10n_in`, `l10n_in_edi` (e-invoice), `l10n_in_ewaybill`, `l10n_in_ewaybill_irn`, `l10n_in_pos`, `l10n_in_stock`, `l10n_in_purchase_stock`, `l10n_in_sale(_stock)`, `l10n_in_boe`.
- POS offline (code): `addons/point_of_sale/static/src/app/plugins/offline_plugin.js` keeps the UI usable offline, with browser storage in `app/models/utils/indexed_db.js` and `utils/devices_synchronisation.js`. **Tested behaviour (Part C, A1–A5):** sales made offline are held in IndexedDB, survive a SIGKILL of the browser and reach the server exactly once after reconnect; but the POS page cannot be reloaded or reopened while offline (A3, A4), there is no LAN or peer sync between counters, and no variance workflow. Browser storage is therefore durable for already-open counters, not a guarantee of continuous trading.
- Order de-duplication: `addons/point_of_sale/models/pos_order.py` `_process_order(order, existing_order)` matches on `uuid`. Tested: repeated delivery, retry with regenerated line and payment ids, and an extra payment line were all absorbed (B1–B3). This is duplicate protection for one order, **not** multi-counter consistency: two counters selling the last unit both succeed and leave negative stock with no alert (B5), an order stamped with an already closed session is rejected (B4), and client-supplied totals are stored without verification (B6).
- Accounting timing (code and tests): an order creates its stock picking immediately but no accounting entry; the **session close** posts one aggregated journal entry (sales by tax group, one COGS line, payments by method; Part C, C6a). Invoiced orders create individual customer invoices at sync (`INV/…`), and refunds create credit notes (`RINV/…`, linked to the invoice). So there are three record types: per-order POS records, per-order invoices where requested, and aggregated session entries; the ledger holds only the last two.
- Immutability: `account_journal.py` `restrict_mode_hash_table` ("Secure Posted Entries with Hash"); `account_move.py` `inalterable_hash`, `secure_sequence_number`, `_check_fiscal_lock_dates`. **Scope tested (H1–H5):** with the option off (default) posted invoices and POS-session entries can be reset to draft, edited and re-posted; with it on, *new* entries in the enabled journals (INV, POSS, CSH1 in the test) were hashed and could not be reset; entries posted earlier and the stock journal were not hashed; POS orders and order lines (H4) are not protected at all. The hash covers journal entries in enabled journals only, not the POS or inventory system.
- Arithmetic: floats with `currency_id.round()` and `float_compare`; Postgres numeric storage.
- Stock: `stock_quant.py` `_get_available_quantity(..., allow_negative=...)`; negative quants permitted.
- Hardware and loyalty in Community: `iot_drivers` ("Connect the Web Client to Hardware Peripherals"), `loyalty`, `pos_loyalty`, all LGPL-3.
- OCA `l10n-india`: empty on 14.0–19.0. OCA stock modules: AGPL-3.0.

**POS candidates.** OSPOS: PHP/CodeIgniter, 95 test files, licence adds a mandatory visible footer → reference only. POS Awesome: Vue on Frappe, GPL, last push 2024-08, no offline files. KLiK PoS: React/TS on Frappe with `services/backgroundSyncService.ts`, AGPL. FloCafe (MIT, Electron + better-sqlite3, ~700 test files): written ADRs `0001-offline-first-core.md` (no network on the billing path) and `0004-data-only-tax-packs.md` (country tax rules as declarative signed data, one engine; decimal arithmetic, separate tax and payable rounding policies) — the strongest design reference for our GST tables.

**Loyalty and promotions.** OpenLoyalty: licence limits free commercial use to 200 customers; last code 2019 → rejected. LoyaltyOS (MIT, Prisma/Postgres, 115 test files): `PointTransaction` with `@@unique([programId, idempotencyKey])`, `reversedFromId`/`reversedById`, `balanceAfter` (Int), `PointLot.expiresAt`, `PointAdjustmentRequest` with approval and idempotency, `Tier`, `Campaign`, `Coupon`, `Segment` → best ledger. OfferKit (MIT, Drizzle): `packages/core/src/discount/index.ts` ("All money is in integer cents"; percent in bps; `Math.sign(n) * Math.round(Math.abs(n))`), `packages/core/src/redemption/stack.ts` `stackRedeem()`, 10 core test files → best promotion core; its rounding matches `kosh-core`. Open Incentives (MIT, Go engine with condition tests, Postgres and SQLite schemas) and PointFlow (MIT, 4 tests) → reference.

**Sync.** PowerSync (Apache-2.0 throughout): server streams Postgres data into client SQLite; client writes go to an upload queue (`CrudTransaction`, `PowerSyncBackendConnector.uploadData`) that **our backend applies** — compatible with a validating gateway. `@powersync/tauri-plugin` is 0.0.7 and its README states alpha status (Rust layer and IPC subject to change). Electric: "read-path sync engine" (README). PouchDB: CouchDB revision trees. Automerge/Yjs: CRDTs. None of them provides financial-event ordering, uniqueness or variance handling; KoshOS keeps its own event outbox and server rules (TRD §7) and uses PowerSync for the downstream read model on owner devices.

**Hardware.** `luis3132/tauri-plugin-thermal-printer` (MIT): Tauri 2 plugin; Windows printing via `winapi` winspool (`src/desktop_printers/windows.rs`), network printing, `printer_queue.rs`, code-page encoder, image/logo raster, barcode/QR commands, `src/test/*`. `fabienbellanger/escpos-rs` (MIT): feature-gated drivers (`serial_port`, `usb` via rusb, `native_usb` via nusb, Windows `usbprint`, `hidapi`), graphics. ZXing and ZXing-JS: maintenance mode only. ZXing-C++: active, wrappers for Android, iOS, Rust, WASM. USB HID scanners need no decoder library.

**Inventory.** InvenTree (MIT, Django): `stock/models.py` `StockItem` holds a mutable quantity with batch and `expiry_date`, history in `StockItemTracking` → traceability ideas, not our ledger model. OpenBoxes: EPL-1.0, Grails → reference.

**OCR.** Docling (MIT): local PDF layout and table extraction, VLM option; model licences unchecked. PaddleOCR (Apache-2.0; model licences unchecked). Tesseract (Apache-2.0; 100+ languages via traineddata).

**BI.** Metabase (`LICENSE.txt`, `LICENSE-EMBEDDING.txt`, `LICENSE-MCL.txt` read): source outside `enterprise/` is AGPL-3.0; inside `enterprise/` and for the Enterprise binaries it is the Metabase Commercial Licence, which requires a valid licence from Metabase; the embedding file licenses the app-embed.js software to *execute* it free of the AGPL requirements of the Metabase application, but forbids modifying, obstructing or redistributing it. **Correction:** an earlier note said embedding was impossible. Embedding is possible by three routes: (1) run the AGPL open-source edition as a separate service and comply with AGPL (network-use source offer for any modified version; whether linking it into a proprietary product is acceptable is a question for a lawyer); (2) the embedding licence for the embed script, under the restrictions above; (3) a commercial licence from Metabase for enterprise features. Prices and exact plan boundaries were not verified. Superset: Apache-2.0, optional later.

**myBillBook scrape.** Python client for myBillBook's private web API using the user's own login headers (`auth.py`, `scraper.py`: `get_all_items`, `get_items_stats`); exports one account's inventory. Not proprietary source; no licence; nothing reused.

## B3. What this investigation did not do
- One upstream test run was made with the owner's explicit approval (one exact command): `cargo test` in escpos-rs @ `46a82c3`. **Result: did not compile.** With default features, its examples fail (`cannot find ui in escpos`, missing `rusb`/`UsbDriver`, missing `draw_line`/`bit_image`), because they need non-default features (`ui`, `usb`, `graphics`). Library tests were therefore not reached. A run with `--all-features` (or per-feature) needs separate approval. Finding for adoption: the crate's examples are not feature-gated, so CI would need explicit feature sets.
- No other upstream test suites were run. Odoo 19.0 was installed and run in isolation for F-1 (Part C) and tested with KoshOS-authored cases, not with Odoo's own suite. ERPNext was never installed or run; every ERPNext statement is from reading code.
- Toolchain note: Go 1.27.5 is installed in this environment (relevant for Open Incentives' Go tests).
- Model licences for Docling/PaddleOCR, transitive dependency licences of selected libraries, and per-module OCA licences are unchecked.
- Most L1/L2 repositories were not read at implementation level.


---

# Part C — F-1 isolated Odoo feasibility spike (2026-12-27)

**Status:** executed in isolation on synthetic data. **This is evidence about Odoo, not approval of any architecture.** Nothing from Odoo was copied into KoshOS; Supabase and the approved architecture are unchanged; no production code was written; no live data or store was involved. Results: **27 PASS, 14 FAIL, 7 NOT TESTED, 4 INFO** (counts of recorded checks; FAIL means the *requirement stated in the row* was not met).

## C1. Pin and environment
- **Release:** Odoo Community **19.0**, `version_info` (19, 0, 0, FINAL), commit `8cbf39884b28b9f362c815fbfba4ff26229cde2f` (2026-12-26). The Part B code reads were on 20.0 @ `5baf35cafb92` (also FINAL); the behaviours in this report were all observed on 19.0, and I read the 19.0 sources I relied on (`pos_order.py`, `pos_session.py`, `stock_account`). The two branches were not diffed.
- **Environment:** Linux VM x86_64, Python 3.13.18, PostgreSQL 16.16, Chromium via Playwright for browser tests, localhost only. Dedicated non-superuser database role, own venv. Deviations from Odoo's requirements: `psycopg2-binary` instead of source `psycopg2`, `python-ldap` omitted, and **a placeholder `wkhtmltopdf` script** (the real one was not installable) so invoice PDFs are blank; PDF rendering and printing are untested.
- **Databases:** `f1_c` (variant A: Customers location carries a valuation account) and `f1_d` (variant B: it does not). Company: synthetic "F1 Synthetic Mart", Rajasthan, INR, `l10n_in` chart. Modules: `point_of_sale, l10n_in, l10n_in_pos, l10n_in_sale, stock_account, purchase, purchase_stock, product_expiry` (84 modules loaded, no demo data).
- **Footprint measured:** server process 302 MB resident while idle after testing; database 62 MB after the test data; source checkout 1.3 GB; installing 84 modules into a fresh database took about 1 minute of registry loading (upgrade time not measured).

## C2. Configuration the India chart did **not** supply (found the hard way)
1. POS payment methods need an outstanding-receipts account; categories need income, stock-journal, valuation and price-difference accounts (session close failed with a database constraint until set).
2. Stock accounting entries appear **only** if (a) valuation accounts are set on the Vendors and Inventory-adjustment locations and (b) the company has a stock journal. Without them receipts and scrap post nothing and the ledger silently diverges from stock.
3. **Trap:** also giving the Customers location a valuation account makes COGS post twice: once per delivery and again at session close (D8, ledger COGS exactly 2× the true figure). Leaving it unset is the working configuration.
4. Odoo refuses to edit a tax or payment method while any POS session has unposted orders.
5. One cash payment method per counter.

## C3. Results (every check recorded, none hidden)

| ID | Required behaviour | Status | Evidence |
|---|---|---|---|
| A1 | POS accepts and completes a sale with no connection; receipt shows GSTIN and CGST/SGST | **PASS** | browser (Chromium via Playwright), network set offline: 2 sales completed, receipts printed with local numbers 266-1-000002/000003; a one-time "Connection Lost" notice must be dismissed |
| A2 | sales made offline are held on the device and not yet on the server | **PASS** | server order count unchanged while offline; browser IndexedDB store point-of-sale-1-f1_d held pos.order=3 (2 sales + 1 empty draft), pos.payment=2 |
| A3 | POS page can be reloaded while offline | **FAIL** | page.reload while offline failed with net::ERR_FAILED; the POS cannot restart without the server even though service workers are registered (scopes /odoo and /pos/) |
| A4 | POS can be reopened offline after the browser process is killed (SIGKILL) | **FAIL** | after kill -9 and relaunch of the same profile, navigation to the POS failed (net::ERR_FAILED) until the network was restored; billing cannot resume offline after a crash or restart |
| A5 | unsynchronised sales survive a SIGKILL and reach the server exactly once after reconnecting | **PASS** | 3 orders created by the test (1 online, 2 offline) all present on the server after reconnect: no loss; duplicate-UUID count 0. (Run 3 times; every run identical) |
| A6 | two real browser counters offline both selling the last unit | **NOT TESTED** | only the API-level replay (B5) was run; two simultaneous offline browser sessions were not driven |
| A7 | browser closed normally (not killed) while offline, then reopened | **NOT TESTED** | SIGKILL (harsher) was tested; the reopen-offline limitation in A4 applies equally |
| A8 | server saved the order but the HTTP response was lost (real network cut mid-request) | **NOT TESTED** | simulated only at API level (B2: client resends with regenerated line and payment ids); no real mid-request network cut |
| B1 | same order UUID delivered 3 times -> one order, one picking, stock decremented once | **PASS** | orders=1 pickings=1 payments=1 onhand 100.0->97.0 |
| B2 | retry after saved-but-no-response (client regenerated line/payment ids) | **PASS** | orders=1 payments=1 lines=1 |
| B3 | retry carrying an extra payment line for an already paid order | **PASS** | payments=1 amount_paid=28.0 total=28.0 |
| B4 | sync an order stamped with an already-closed session | **FAIL** | UserError: No open session available. Please open a new session to capture the order.  (order rejected; the sale must be re-entered or recovered manually) |
| B5a | two counters both sell the last unit: both sales preserved | **PASS** | orderA=Counter 1 - 000004/paid orderB=Counter 2 - 000001/paid |
| B5b | resulting negative stock is recorded | **PASS** | on hand 1.0 -> -1.0 |
| B5c | negative stock raises an alert / investigation case automatically | **FAIL** | negative quants=2 (visible in Inventory > Reporting); activities/alerts created on quant=0; no case/workflow object exists in stock or POS modules |
| B6 | server rejects or corrects client-supplied totals that do not match line prices | **FAIL** | true total 56.00; payload claimed 156.00 (line subtotal inflated by 100); Odoo stored amount_total=156.00, state=paid, no error: totals from the client are trusted |
| C1 | split payment cash + UPI + card on one order | **PASS** | state=paid payments=[('Cash 1', 300.0), ('UPI', 200.0), ('Card', 140.4)] total=640.4 |
| C2a | discounts and mixed GST rates, tax-excluded prices: order accepted | **PASS** | total=1571.06 tax=101.8599999999999 lines=[('Rice 5kg', 1040.0, 1092.0), ('Sunflower Oil 1L', 133.2, 139.86), ('Biscuits 800g', 240.0, 283.2), ('Salt 1kg', 56.0, 56.0)] |
| C2b | GST-inclusive prices: Odoo totals/taxable value vs KoshOS oracle (rounding) | **FAIL** | odoo total/taxable/tax=146920/137672/9248 oracle total/taxable/tax=146920/137673/9247 \| oracle cgst=4624 sgst=4623 \| odoo components(paise)={'2.5% SGST S': 2793, '2.5% CGST S': 2793, '9% SGST S': 1831, '9% CGST S': 1831, '0% Exempt': 0} |
| C3a | inter-state sale to a Gujarat customer, invoiced, with the Inter State fiscal position: IGST applied | **PASS** | invoice=INV/26-27/0005 fp=Inter State tax lines=['18% IGST S', '5% IGST S'] total=600.0; Odoo backend auto-detects "Inter State" for this partner, but the POS order only used it because the test set it; in the POS UI it applies only if listed in the counter configuration and the partner carries it (… |
| C3b | intra-state sale to a Rajasthan customer, invoiced, with Within Rajasthan fiscal position: CGST+SGST | **PASS** | invoice=INV/26-27/0006 fp=Within Rajasthan tax lines=['2.5% CGST S', '2.5% SGST S', '9% CGST S', '9% SGST S'] |
| C4a | partial return (1 of 2) of a non-invoiced order | **PASS** | orig=Counter 1 - 000010 total=1040.0 refund=Counter 1 - 000010 REFUND total=-520.0 state=paid refunded_line_link=True picking_in=['WH/POS/00012']/['outgoing'] |
| C4b | partial return of an invoiced order creates a posted credit note | **PASS** | invoice=INV/26-27/0003 refund_move=RINV/26-27/0001 type=out_refund state=posted total=80.0 reversed_entry=INV/26-27/0003 |
| C5a | unpaid (draft) order creates no stock/accounting and can be cancelled | **PASS** | unpaid order state=draft pickings=0; after cancel state=cancel |
| C5b | a paid order cannot be silently cancelled (must be refunded) | **PASS** | cancel call returned without error; order state afterwards=paid (no-op if still paid) |
| C6a | close session with cash 5.00 short | **PASS** | state=closed results=({'successful': True}, {'successful': True}) |
| C6b | close second counter session with exact cash | **PASS** | state=closed |
| C7a | invoice number format fits 16-char limit (CGST Rule 46 per our summary of S10) | **PASS** | invoice names (len)=[('INV/26-27/0002', 14), ('INV/26-27/0001', 14)]; pilot-review-pack assumption: <=16 chars alnum + "-" "/" (to be confirmed by CA) |
| C7b | B2C receipt number is a GST invoice series | **INFO** | receipts without an invoice carry the POS reference (e.g. 266-1-000002: session-based, local); account.move invoice numbers (INV/26-27/0005, 14 chars) are assigned by the server at sync and only for invoiced orders. Which one satisfies the CA is unresolved (review pack C6/C7) |
| C8 | e-invoice (IRN, QR), e-way bill generation | **NOT TESTED** | needs Odoo IAP credits and NIC/GST-portal credentials: l10n_in_edi calls iap.account._l10n_in_connect_to_server (/iap/l10n_in_edi/1/authenticate) |
| C9 | GSTR-1/3B return reports in Community edition | **INFO** | odoo/addons has l10n_in, l10n_in_edi, l10n_in_ewaybill*, l10n_in_pos, l10n_in_sale*, l10n_in_stock, l10n_in_purchase_stock, l10n_in_boe, l10n_in_hr_holidays: no l10n_in_reports module (return reports are not in the Community repository) |
| D1 | stock decremented when the order is synced, not at session close | **PASS** | observed in B1: salt 100 -> 97 while the session was still open; picking state done at sync (smoke test) |
| D2a | average cost (AVCO): weighted average updates on a second receipt and prices the sale | **PASS** | on hand 98.0 @ 110.0, then +100 @ 130: expected avg 120.1010, Odoo 120.1010; 10 units sold value=1201.01 |
| D3 | backdated purchase (FIFO): effect on earlier sale valuation and on already-posted accounting | **INFO** | rice move values changed for 0 earlier moves: {} \| ledger journals (count, debit total) before={'CSH1': (2, 2162.06), 'CSH2': (1, 118.0), 'POSS': (6, 5905.46), 'INV': (4, 2540.0), 'BILL': (0, 0), 'BNK1': (2, 340.4), 'MISC': (0, 0), 'CABA': (0, 0), 'EXCH': (0, 0), 'STJ': (6, 72070.0)} after={'CSH1':… |
| D3m | minimal backdating scenario (10@100 bought, 5 sold, then 10@80 dated before the first receipt) | **INFO** | sale move value frozen at 500 and ledger COGS stays 500; remaining stock valuation 1400 vs inventory ledger 1300: gap 100 with no correcting entry (spikes/f1/tests/53_backdate_min.py) |
| D4 | damaged stock written off via scrap: stock and value reduced | **PASS** | scrap state=done move value=[120.0] new account moves=1 linked=[('STJ/26-27/12/0008', 'STJ')] |
| D5 | customer return re-enters stock at the original sale cost | **PASS** | return move WH/POS/00012 value=400.0 (original sale cost 400.0/unit) |
| D6a | ledger Inventories balance equals stock valuation (no double or missing postings) | **FAIL** | ledger=81368.99 valuation=82338.99 diff=-970.0 |
| D6b | ledger COGS equals net value of goods delivered to customers | **PASS** | ledger=5581.01 stock-move value=5581.01 diff=0.0 |
| D6c | backdated receipt: ledger and stock valuation stay equal | **FAIL** | rice scenario: valuation 900 above ledger (9 units sold at frozen 400 would have come from the backdated 300 lot); same mechanism as D3m |
| D6d | negative stock is valued consistently in ledger and valuation report | **FAIL** | "last unit" item: stock -1; ledger nets -70 (in 70, out 140) while the stock valuation report shows 0; reporting artefact, not a posting error |
| D7a | FEFO: stock picking reserves the earliest-expiring lot first, expired lot not offered | **PASS** | reserved lot=['LOT-SOON'] (lots: late +20d, soon +3d, expired -2d); removal strategy=First Expiry First Out (FEFO) |
| D7b | POS refuses or warns when selling an expired lot | **NOT TESTED** | requires driving the POS lot-selection UI with lot-tracked products; not exercised in F-1 |
| D8 | stock valuation entries and POS session-close COGS do not double count (Customers location carries a valuation account) | **FAIL** | variant A (database f1_c): ledger COGS 11,162.02 = exactly 2 x 5,581.01 (value of goods delivered): COGS posted once per delivery and again at session close. Variant B (Customers location unvalued): ledger COGS 5,581.01, exact |
| D9 | stock accounting works with the India chart without extra setup | **FAIL** | no stock entries until (1) valuation accounts were set on Vendors/Inventory-adjustment locations and (2) the company stock journal was set; categories needed valuation, stock-journal and price-difference accounts; payment methods needed an outstanding-receipts account (SETUP1/2) |
| E1 | multi-store / multi-company flows, per-tenant isolation, upgrade path | **NOT TESTED** | analysed only (TRD 18); no second company or upgrade was exercised |
| H1 | posted POS session accounting entry cannot be altered (hash mode off, default) | **FAIL** | POS session move POSS/26-27/12/0001: reset-to-draft, edited a line and re-posted WITHOUT error |
| H2 | posted customer invoice cannot be altered (hash mode off, default) | **FAIL** | customer invoice INV/26-27/0003: reset-to-draft, edited a line and re-posted WITHOUT error |
| H3 | hash-protected posted invoice cannot be reset to draft | **PASS** | UserError: You cannot reset to draft a locked journal entry. |
| H4 | a paid POS order line cannot be edited after its session is closed | **FAIL** | order Counter 1 - 000018 state=done session=closed: price_unit 28.0 -> 29.0; amount_total=56.0 |
| H5 | value of a completed stock move cannot be changed through the manual-value field | **PASS** | WH/POS/00001: value 60.0 -> 60.0; account moves created=0; only the value_manual field was tried (no effect for this move); other routes (revaluation wizard, direct write) not tested |
| H6 | hash chain detects direct database tampering (integrity check) | **NOT TESTED** | Odoo exposes an integrity report in the UI; not exercised in F-1 |

Raw results: `spikes/f1/tests/F1_RESULTS.json` (and the per-variant `results_*.jsonl`).

## C4. Findings by area
**A. Offline durability.** Sales completed with the network cut, with GST receipts and local numbers (A1); they were held in the browser store (A2) and survived SIGKILL, reaching the server once each after reconnect (A5). The cost: with no network the POS page cannot be reloaded or reopened (A3, A4), so a restart during an outage stops billing until the server is reachable. Not tested: normal browser close, a real mid-request network cut, two real offline counters (A6–A8). The two offline sales in A5 are the only multi-step durability evidence; it was run three times with the same outcome.

**B. Synchronisation.** Duplicate delivery, lost-response retries and extra payment lines on a paid order are absorbed (B1–B3). Two counters selling the last unit keep both sales and leave stock at −1 (B5a, B5b) but nothing alerts anyone or opens a case (B5c). An order stamped with a closed session is rejected, so its sale is not recorded server-side until someone opens a session (B4). Client totals are trusted: an inflated total was stored (B6), so any ingest path must validate before sending.

**C. Accounting and GST.** Split cash/UPI/card works (C1). With GST-inclusive prices Odoo's total equals the KoshOS oracle's to the paisa, but its taxable value is one paisa lower (C2b: it rounds the CGST and SGST halves separately) — a rule decision for the CA, not a bug. Intra-state invoices carry CGST+SGST and inter-state ones IGST when the right fiscal position is applied (C3a, C3b); the backend detects the position from the customer's state, but the POS UI behaviour was not exercised. Returns work, a credit note links to its invoice (C4a, C4b). Draft orders create no stock or accounting; paid orders cannot be cancelled (C5). Invoice numbers are 14 characters (C7a). B2C receipts carry a local POS reference rather than an invoice-series number (C7b, open for the CA). **Per-order vs aggregated:** per-order invoices exist only for invoiced orders; everything else reaches the ledger as one aggregated entry at session close (sales by tax group, one COGS line, payments by method) and cash differences post as a separate loss entry (C6a, 5.00 short → 5.00 loss). Not tested: e-invoice/IRN and e-way bill (need Odoo IAP and NIC credentials), GSTR-1/3B (no return-report module in the Community repository). **No accounting or GST conclusion here has been reviewed by an accountant.**

**D. Inventory and costing.** Stock falls when the order syncs, not at close (D1). Average cost behaves as specified (D2a). Completed moves keep their value after a backdated receipt, and posted entries are untouched (D3, D3m); but the **valuation of remaining stock is re-computed** while the ledger is not, leaving a gap (D6a, D6c; see §C6), and the stock report shows zero for negative stock while the ledger nets it (D6d). Scrap posts a loss entry once the stock accounts exist (D4). Returns restock at the original cost (D5). FEFO picking works at stock-picking level (D7a); POS-level expiry blocking was not tested (D7b).

**E. Immutability.** By default posted session entries and invoices can be reset to draft, edited and re-posted (H1, H2). Hash mode protects new entries in the journals it is enabled on (H3) but not POS orders (H4), the stock journal entries posted before it was enabled, or the stock move values beyond the one field tried (H5); integrity checking was not exercised (H6).

## C5. Odoo behaviour corrections applied to earlier research
Odoo offline support, accounting granularity, hash scope, Metabase and ERPNext statements were corrected in B0 and B2 above.

## C6. Reproducible example: a backdated purchase (valuation, COGS and ledger)
Scenario: buy 10 @ 100 on day 8, sell 5 on day 10, then record on day 12 a purchase of 10 @ 80 **dated day 5** (before the first receipt, so FIFO-by-date now puts it first).

| Behaviour | Sale COGS | Remaining stock value | Effect on records |
|---|---|---|---|
| ERPNext (clean-room model of the code as read; **not executed**) | 400 | 1400 | The sale's COGS entry (500) is deleted and recreated as 400; ledger = valuation = 1400. Expected recalculation, but the posted entry changes |
| Odoo 19.0 (**observed**, `spikes/f1/tests/53_backdate_min.py`) | 500 (frozen) | 1400 | Sale COGS untouched; inventory ledger stays 1300 against valuation 1400: a 100 gap with no correcting entry |
| KoshOS design (TRD §3.5) | 500 (frozen) | 1300 | The lot a sale consumed was fixed when it was sold; ledger = valuation = 1300; the cheaper history is knowingly not re-sequenced |

Run `python3 spikes/f1/models/backdating_models.py` for the model. **Distinguishing the two things:** recalculating valuation after a backdated receipt is expected behaviour in any perpetual FIFO system. It violates the KoshOS immutability rule only when it rewrites posted COGS (ERPNext as read). Odoo does not rewrite history but leaves the ledger and the stock report disagreeing until someone posts a revaluation. Both are decisions an accountant must accept; KoshOS's own rule avoids both at the price of FIFO-by-date accuracy.

## C7. Reproduction
`spikes/f1/build_env.sh f1_d` (with `F1_CUSTOMER_VALUATION=0`; `=1` gives variant A) builds the database from scratch; then run the numbered scripts in `spikes/f1/tests/` with `odoo-bin shell -d f1_d --no-http < tests/NN_name.py`; browser tests: start the server and run `spikes/f1/browser/a3_offline.js`. Needs the pinned Odoo checkout (`PIN.txt`), a Python 3.13 venv with Odoo's requirements, PostgreSQL 16 and Playwright. Scripts contain no Odoo source; Odoo is used as an installed program only.

## C8. Limits of this spike
Single synthetic company, one warehouse, two counters in one database, small data; no performance or load testing; no upgrade, multi-company or multi-database test; e-invoice, e-way bill, GSTR reports, barcode/weight items, loyalty, real printers and the POS UI's fiscal-position selection were not exercised; the placeholder PDF tool means invoice printing is unverified; the earlier unexplained 2,157.06 "loss" line (a closing run on a misconfigured database) did not reproduce and is treated as a setup artefact, not a finding.

---

# Part D — F-2 ingest spike (2026-12-27)

Question F-1 could not answer: **can Odoo be the back office while KoshOS computes each sale's tax and its cost from the lot the counter actually picked?** Same isolated environment as F-1 (Odoo Community 19.0 @ `8cbf39884b28`, synthetic data, own database role). Scripts: `spikes/f1/tests/60_f2_ingest.py`, `61_f2_cogs.py`, `62_f2_pv.py`; results `spikes/f1/tests/results_f2.jsonl`. The rules engine was called through the real `kosh-eval` binary, not a re-implementation.

| ID | Required behaviour | Status | Evidence |
|---|---|---|---|
| F2-1 | Odoo's own stock valuation can be switched off | **PASS** | product categories set to `periodic` (Odoo 19 offers `periodic` or `real_time`; there is no "manual") |
| F2-2 | Odoo stores the same bill total and taxable value kosh-core computed | **PASS** | two-line GST-inclusive bill: kosh-core total 148400 paise / taxable 141334; Odoo 148400 / 141334; difference 0 |
| F2-3 | a KoshOS per-sale cost can be written onto the Odoo stock move | **FAIL** | writing `stock.move.value_manual = 800.00` created a `product.value` revaluation row linked to the move, but `move.value` stayed at Odoo's own 300.00 and **no ledger entry was produced** (COGS 7621.11 and Inventory 81128.89 unchanged, 0 new account moves). Same with `periodic` and `real_time` |
| F2-4 | a gateway that re-prices with kosh-core catches a tampered total | **PASS** | payload claimed 62000 paise, kosh-core said 52000, so the gateway rejects before Odoo sees it (F-1 B6 showed Odoo itself stores the claim unchecked) |
| F2-5 | a dedicated always-open ingest session accepts events regardless of counter sessions | **PASS** | answers F-1 B4: the gateway owns one ingest session per business day |
| F2-6 | a day total can be reconciled between the systems | **PASS** (weak) | both sides expose a per-day sum, so the check is mechanical. Equality here is by construction, not an independent agreement test |
| F2-7 | Odoo can be the system of record for COGS while KoshOS computes it | **FAIL** | follows from F2-3: the two systems would hold different costs for the same sale |

## D1. What this settles
**Tax is not the problem; cost is.** Odoo accepts KoshOS's prices and tax to the paisa (F2-2), takes events through an ingest session (F2-5), and a validating gateway fixes the one real integrity hole F-1 found (F2-4). But Odoo keeps its own cost for every sale and will not take ours (F2-3). Attaching it for accounting would mean two different costs for the same sale, which is exactly the dual source of truth the owner ruled out, and F-1 already showed Odoo's own valuation drifting from its ledger after a backdated purchase (D6a, D6c).

The owner's non-negotiable is that each sale keeps the cost it had when it was sold, and that a later cheaper purchase never rewrites past profit. `kosh-store` implements that and proves it (`the_cost_of_a_sold_item_never_changes_when_stock_is_bought_cheaper_later`, plus 1,000 crash runs with no partial sale).

## D2. Decision
**KoshOS owns costing, the stock ledger and the books natively.** Odoo is not attached for accounting. The hybrid is not adopted.

What stays open rather than being closed by this: Odoo remains a candidate later for *purchasing paperwork and GST return preparation only*, where it holds no cost of its own. That would be a new spike with its own evidence, not a consequence of this one. Nothing in the product now depends on Odoo, and `spikes/f1/` is evaluation scaffolding, not shipped code.
