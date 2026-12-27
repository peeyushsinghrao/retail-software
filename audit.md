# KoshOS — audit.md (Gate 1, V1 audit)

**Scope limit (read first).** The six V1 files and the ChatGPT conversation were not available, so this audit covers only what the master prompt says about V1 and its own requirements. It can find contradictions, gaps and risks in that material. It **cannot** say what V1 documents actually contain, which owner decisions exist, or whether the six V1 files agree with each other. Re-run this audit when those files arrive.

Severity: **S1** can lose money or data or break the pilot; **S2** significant rework risk; **S3** quality or clarity.
Status of every recommendation: `PROPOSED` unless stated. Nothing here is an approved decision.

## 1. Findings

| ID | Sev | Area | Finding | Basis | Proposed resolution |
|---|---|---|---|---|---|
| A01 | S1 | Competitor premise | V1 weaknesses claimed against Vyapar and myBillBook (no loyalty, weak multi-counter, thin expiry) are contradicted by those vendors' own pages. | `CONTRADICTED`, `research.md` §2.1 | Drop "they lack X" positioning. Differentiate on measured speed, offline correctness, cost integrity, explainability. Verify by hands-on trial. |
| A02 | S1 | Stock sync | Stock cannot be synced as an absolute quantity. Two offline counters selling the last unit is the prompt's own test case. | Prompt 8.1, `INFERRED` | Stock is derived from an append-only movement ledger (commutative sums). Negative balance is allowed to *record* and raises a variance case. Never "last write wins" on stock. |
| A03 | S1 | Invoice numbering offline | Several offline counters need unique GST invoice numbers (≤16 chars, unique per FY). A shared counter needs a network. | `research.md` S10; `INFERRED` | Per-device (counter) series with a prefix, assigned at device registration. Needs CA confirmation that parallel series are acceptable. |
| A04 | S1 | Costing policy | The prompt lists FIFO, batch costing, weighted average and FEFO together. They give different COGS. | Prompt 6.7 | One explicit policy per tenant, chosen from a small set. Proposed default: actual batch cost for batch-tracked items (FEFO issue), weighted average for non-batch items; no per-sale switching. COGS stored on every sale line at transaction time. Needs accountant sign-off (which methods the applicable accounting standard allows is `UNKNOWN` here). |
| A05 | S1 | Rounding and tax | "Correct rounding" is undefined. Inclusive-price back-calculation, line vs invoice rounding, and paise rounding produce different totals. | Prompt 9 | Specify in TRD with golden test vectors; tax rates effective-dated per HSN (rates changed 22 Sep 2025, `research.md` S07). |
| A06 | S1 | Three-language rules | Money, tax, promotions and costing rules would live in Rust, TypeScript and Dart. Divergence is a financial-accuracy risk. | Prompt 7.2 | Decision D-01 (below). Minimum: one rule specification with shared golden vectors run in every language in CI. |
| A07 | S1 | Loyalty fraud | A fixed offline redemption cap per bill is bypassed by redeeming at several counters before sync. The ₹200 figure is illustrative. | Prompt 8.3, `INFERRED` | Cap per customer per rolling window, allocated as a budget per device; above it requires online. Configurable, with velocity checks and return clawback. |
| A08 | S1 | Local DB encryption | "Mandatory encryption" names no key management: where the key lives, recovery after OS reinstall, theft, backup restore. | Prompt 9 | Key in Windows credential store (DPAPI), wrapped recovery key held by the owner, documented restore drill. SQLCipher via rusqlite feature is available (`research.md` §4). Windows behaviour unverified here. |
| A09 | S1 | Hardware bridge | If implemented as a localhost server, any local process or web page could reach printers/serial ports. | Prompt 9 | Prefer in-process Tauri commands with no listening socket. Any network print service requires pairing and authentication. |
| A10 | S2 | Redis | Redis 8+ is licensed RSALv2/SSPLv1/AGPLv3 for new code; BullMQ requires a Redis-style server. Prompt itself says to justify Redis. | Verified from repo LICENSE and README, `research.md` §4 | Do not take Redis in P0. Use a PostgreSQL-backed job queue. Revisit with legal review. |
| A11 | S2 | Dependency versions | Drizzle's 1.0 is at release candidate, Fastify 6 at alpha/rc, PostgreSQL 16 is not current. | Verified tags, `research.md` §4 | Record exact pinned versions in TRD; decide PG major version deliberately. |
| A12 | S2 | Palette | `#D97706` saffron on `#F8F7F4` is 2.97:1 and white on it 3.19:1, below 4.5:1 for normal text. Teal `#0F766E` on light is 5.11:1 (passes); teal `#14B8A6` on `#0D1117` 7.60:1; amber `#F59E0B` on dark 8.81:1. | Computed this session (WCAG formula) | Saffron only as fill/large text or a darker saffron for text. Re-derive during Gate 4. |
| A13 | S2 | Language | No Hindi or Devanagari requirement appears, for a Rajasthan pilot. Plus Jakarta Sans is not known to cover Devanagari (`UNVERIFIED`). Thermal printers need raster or code-page handling for Devanagari. | `INFERRED` | Ask the owner for UI/receipt languages. Plan i18n, a Devanagari fallback font and receipt rendering test. |
| A14 | S2 | Performance targets | "≤50 ms scan-to-cart p95" and "under 12 s checkout" have no measurement boundary or protocol. | Prompt 6.1 | Define start (HID key event) and end (row painted), device class, dataset (25,000 SKUs) and keystroke script; measure on pilot-class hardware. |
| A15 | S2 | Timeline | The 18-week plan is declared unapproved by the prompt itself. The scope (POS, inventory, procurement, accounting, GST, sync, three clients, hardware) is multi-person-year in nature. | `INFERRED` | Need team size and availability from owner. Build a dependency plan, then estimate with ranges. Pilot P0 must be a small subset. |
| A16 | S2 | Pricing | ₹5–8k pilot and ~₹20k target are untested. One competitor desktop plan lists ~₹308/month billed annually + 18% GST (S01), itself inconsistent with other pages. | `research.md` S01, S06 | Unit-economics model before any price. Hosting, support and migration costs unknown. |
| A17 | S2 | Shortcut map | The prompt says V1 F-key assignments conflict. | Prompt 6.1 | One canonical map in `design.md`; one table, referenced elsewhere. Cannot reconcile until V1 files exist. |
| A18 | S2 | Composition / Bill of supply | Not mentioned. A composition tenant cannot collect GST. | `research.md` S13, third-party | Tenant tax mode with bill-of-supply output; confirm with CA. |
| A19 | S2 | Licensing and activation | No software-licence, activation, offline grace, or tenant-suspension model for a commercial product. | Gap in prompt | Design in TRD; offline grace period configurable. |
| A20 | S2 | Data migration | Stated in the V1 roadmap as a late phase only (now P5 in `phases.md`). Pilot store is on existing software; opening stock, ledgers and customer dues must be imported, reconciled and signed off. | Gap | Pull forward a migration spike; cutover plan with parallel run. Ask owner for current software and export samples. |
| A21 | S2 | Return and refund rules | Policy for returns without invoice, cross-batch returns, refund method and loyalty/tax reversal is only listed, not defined. | Prompt 6.1, 9 | Specify as workflows with accounting entries in the posting matrix. |
| A22 | S2 | Backup | "Encrypted backup" and "restore testing" lack destination, frequency, RPO/RTO. | Prompt 9 | Define RPO/RTO per tier; first restore drill before pilot. |
| A23 | S2 | Payments | UPI, card and settlement are listed but integration method (static QR, dynamic QR, payment-terminal API, manual confirm) is undefined. Reconciliation to bank/settlement is a hard problem. | Prompt 6.1, 6.10 | Start with manual tender entry plus reference capture; integrations behind adapters later. |
| A24 | S3 | Tenant isolation test | RLS plus app-level `tenant_id` is correct in principle; connection pooling can leak session variables between tenants if misused. | `INFERRED` | Use transaction-scoped settings; test with pooled connections. |
| A25 | S3 | AI insights | The prompt wants explainable AI insights with evidence. Early versions should be deterministic rules; model-generated text must cite computed metrics. | Prompt 6.11 | P2; start with rule-based alerts. |
| A26 | S3 | Evidence provenance | The old REA evidence IDs and sizes are given but the data is not. | Prompt 3.1 | Treated as unverified. |
| A27 | S3 | Skills | V1 `AGENTS.md` reportedly named skills at paths on the previous PC. None exist here (`project_state.md` §5). | Verified by search | Recorded; no work depends on them. |
| A29 | S2 | Partial returns and tax rounding | Found while computing the review pack: returning two units of one line separately reverses taxable value 276.20 against 276.19 billed (1 paisa), because each return is rounded on its own. | Computed with the oracle, WP0.8 | Ask the CA (review pack question C5): proportional reversal from the original line vs recompute; then add golden vectors |
| A28 | S3 | Environment | The target is a Windows desktop product but development tooling here is Linux. | Verified | Windows build, installer, hardware and printer tests are external validation items. Set up a Windows CI or the owner's PC early. |

## 2. Open architecture decisions

Gate 4 put a proposed resolution for each of these into `TRD.md` §2 (same D-numbers, plus D-09 to D-14). They remain unapproved.

| ID | Decision needed | Options | Leaning (not decided) |
|---|---|---|---|
| D-01 | How to keep money/tax/costing rules identical across desktop, web, mobile and server | (a) one Rust core compiled to native, WASM and mobile bindings; (b) TypeScript core everywhere except Flutter; (c) separate implementations plus shared golden vectors | (c) as a floor for sure; (a) worth a spike because it removes divergence at the source. Needs cost/complexity evidence. |
| D-02 | Cloud job queue | PostgreSQL-backed queue vs Redis/Valkey + BullMQ | PostgreSQL-backed for P0 |
| D-03 | Costing policy | See A04 | Needs accountant |
| D-04 | Offline invoice series | See A03 | Needs CA |
| D-05 | PostgreSQL major version | Current vs older | Choose after support-window check |
| D-06 | ORM | Drizzle (pre-1.0 stable) vs SQL-first migrations + query builder | Spike with RLS test |
| D-07 | Desktop E2E strategy | Playwright on the web layer plus Windows-specific driver tests | Validate on Windows |
| D-08 | How counters in one store stay consistent when the internet is down (PRD O-03, SYN-007) | (a) one counter or a store PC acts as a local hub over the LAN; (b) peer-to-peer between counters; (c) each counter fully independent, reconcile via cloud later | Depends on U-03 (store network). (a) gives the strongest guarantee; needs a hub-failure story. Decide at Gate 4 |

## 3. What this audit could not check

Contradictions between V1 files; the actual F-key table; the actual data model; V1 pricing detail; conversation decisions and corrections.
