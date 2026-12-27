# KoshOS — PRD.md (Gate 3 draft v0.1)

Status: **PROPOSED, not approved.** Written without the ChatGPT conversation or the V1 documents. Where the owner's earlier decisions might differ, those would win (`AGENTS.md` authority order). Every priority below is a proposal that needs owner approval. Architecture lives in `TRD.md` (Gate 4); screens and shortcuts in `design.md` (Gate 4); sequencing in `phases.md` (Gate 5). This file does not repeat them.

Requirement **Source** column: `M§` = stated in the owner's master prompt; `A##` = from `audit.md`; `N` = added by me, needs owner approval. **Verification**: U unit, I integration, D database, E2E, P performance, H hardware (on pilot devices), X external validation (CA/accountant/legal), M manual review.

## 1. Vision and positioning

KoshOS is a retail operating system for independent Indian supermarkets and kiranas: billing, stock, purchasing, customer credit, cash control and books in one product that keeps trading when the internet fails, and whose numbers an owner and an accountant can trust.

**What we will claim only after measuring it:** faster checkout, safe offline multi-counter trading, cost history that never silently changes, and reports that label what is verified, estimated or forecast. Competitor feature parity is *not* a differentiator: Vyapar, myBillBook and GoFrugal already claim multi-counter, loyalty, batch/expiry and scale support (`research.md` §2.1). Parity is the entry ticket; proof of correctness under stress is the product.

**Non-goals (v1):** e-commerce storefront, payroll, restaurant/KOT, manufacturing, filing GST returns inside KoshOS, payment-gateway aggregation, marketing automation beyond reminders, marketplace integrations.

## 2. Market and pilot context

**Owner answers at Gate 5 (2026-12-27):** the pilot supermarket has **one billing counter**; the owner wants the counter and **all of the owner's devices to stay in sync**; team is owner + Claude; no fixed date; cloud on Supabase. Consequence: multi-counter operation and the in-store hub move out of the pilot; cloud sync to owner devices moves into it. The product remains multi-counter for later customers.

Confirmed by the master prompt: pilot is a multi-counter supermarket in Chittorgarh, Rajasthan; grocery, FMCG, packaged and loose staples; multiple counters; barcode products; weighing-scale products; thermal printers; cash drawers; stockrooms and shelves; customers on credit; several employees; daily purchases and sales. Long-term: kirana, supermarkets, general and department stores across India; multi-tenant.

### 2.1 Unknowns register (blocks or shapes decisions)

| ID | Unknown | Why it matters | Who answers | Blocks |
|---|---|---|---|---|
| U-01 | Decisions and corrections in the ChatGPT conversation; V1 files | May override anything here | Owner | All priorities |
| U-02 | Staff, SKUs, bills/day, peak bills/hour (counters = 1, answered at Gate 5) | Capacity targets, licence tiers, sync design | Owner / store | NFR targets, D-08 |
| U-03 | Store network: wired LAN? Wi-Fi? how often does the internet fail? **Still open:** the Gate 5 answer was "We will setup supabase", which is a cloud choice, not the store network | Decides whether counters can see each other offline | Owner / store | D-08 |
| U-04 | Exact models: scanners, printers (58/80 mm, interface), cash drawers, scales (protocol), pole display | Hardware drivers and test plan | Store | HW-001–008 |
| U-05 | Barcode formats for loose/weighed goods (prefix, weight vs price embedded, check digits) | Scale workflow | Store / scale vendor | POS-005 |
| U-06 | GST registration: regular or composition; annual turnover band; B2B share | Tax mode, e-invoicing relevance | Owner + CA | GST-001, GST-007 |
| U-07 | Current software and export formats; opening-stock and dues data quality | Migration effort | Owner | ONB-002 |
| U-08 | Accountant/CA availability and their preferred costing, chart of accounts, export format (e.g. Tally) | Posting matrix, costing policy | Owner | FIN, A04 |
| U-09 | UI and receipt languages (English, Hindi, other); staff literacy | i18n, fonts, printing | Owner | NFR-008, HW-008 |
| U-10 | Payment methods and terminals in use (static/dynamic UPI QR, card machines) | Tender recording, reconciliation | Store | POS-007 |
| U-11 | Credit (udhaar) policy: customer count, limits, lock-days, interest, who approves | Khata rules | Owner | CUS |
| U-12 | Returns and discount policy; approval limits | Permission matrix | Owner | POS-008, POS-013 |
| U-13 | Is loyalty required for the pilot? | Scope | Owner | LOY |
| U-14 | Development team size/availability, budget, pilot date, Windows version of store PCs. **Partly answered (Gate 5):** owner + Claude only; no fixed pilot date; budget and Windows version unknown | Phase estimates | Owner | `phases.md` |
| U-15 | Who supports the store (remote access, hours), data-residency preference | Support model, hosting | Owner | SUP-001 |
| U-16 | Is a second store planned within 12 months? | Multi-store priority | Owner | INV-013 |

## 3. Personas

| Persona | Goal | Critical tasks | Pain if we fail | Success measure (to prove) |
|---|---|---|---|---|
| Cashier | Bill every customer fast without mistakes | Scan, weigh, tender, hold, return, shift close | Queue builds; cash short | Checkout targets in POS-001/025; zero training-blocking modals |
| Store manager | Keep the floor running; approve exceptions | PIN approvals, void/return review, shift review, stock issues | Fraud, disputes, delays | Every exception visible same day with who/why |
| Inventory clerk | Know what is where; find discrepancies | Receiving, shelving moves, counts, write-offs | Wrong stock, expired sales | Count variance traceable to movements |
| Purchase operator | Order and receive correctly; pay suppliers | PO, GRN, invoice entry, price/qty variance, returns | Overpaying, duplicate payment | Supplier payable matches ledger |
| Accountant / CA | Trustworthy books | Review postings, close periods, export | Unreconcilable numbers | Trial balance balances; sale-to-ledger traceability |
| Owner | Understand the business without digging | Daily summary, cash, dues, stock/expiry risk | Surprise losses | Dashboard figures labelled and reconcilable |
| Auditor (read-only) | Verify controls | Audit log, immutable records | Altered history | Cannot edit; tampering detectable |
| Credit customer | Buy on credit, pay later, privacy | Khata balance, statement | Wrong dues; data misuse | Balance always equals ledger |

## 4. Core workflows (with failure states)

Each workflow becomes screen states in `design.md` and tests in §10.

| ID | Workflow | Main path | Failure / edge states that must be specified |
|---|---|---|---|
| W1 | Checkout | Scan/search → cart → tender (split allowed) → save → print/open drawer → next customer | Unknown barcode; weight read fails; expired batch; price changed since scan; printer offline (sale still saved, reprint later); payment pending; power cut mid-sale (sale is either whole or absent) |
| W2 | Hold / recall | Hold bill → recall on same or other counter | Held bill with stale prices; held across shift close; abandoned holds |
| W3 | Return / refund / exchange | Find original invoice → pick lines/qty → reason → refund method → credit note | Partial return; return after price/tax change; no original invoice; batch of returned goods; loyalty/tax/COGS reversal |
| W4 | Shift and day close | Open with float → trade → count denominations → variance → close; day close reconciles all counters | Count mismatch; shift left open; reopen with approval |
| W5 | Receive goods | (Optional PO) → GRN with batch/expiry/cost/free qty → supplier invoice → match → payable | Short/over delivery; price variance; invoice before goods; duplicate invoice number |
| W6 | Stock count | Count (full or cycle, optionally blind) → variance → review → approve adjustment | Count during trading; recount; adjustment above limit |
| W7 | Offline contention | Two counters sell the last unit offline → both sales kept → stock goes negative → variance case → owner alert → investigation → authorised correction | Only a case and alert: physical stock stays unverified until counted; both customers keep valid bills |
| W8 | Khata payment | Select customer → record receipt → allocate → print | Overpayment; reversal of wrong receipt; limit breach at sale |
| W9 | Tax/price change | Effective-dated update → applies to new bills only | Rate change mid-day; held bills; old returns use original snapshot |
| W10 | Outage and recovery | Trade offline → reconnect → sync → reconcile | Interrupted sync; device clock wrong; device revoked while offline; corrupted local DB → restore |
| W11 | Onboarding and cutover | Store profile → tax mode → series → import → opening balances → parallel run → go-live | Import errors; opening stock not matching ledger |

## 5. Requirements

All statuses `PROPOSED`. "Pilot" column: ✔ in pilot scope (P0), ○ later.

### 5.1 POS and checkout
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| POS-001 | Barcode scan adds the item to the cart; p95 ≤ 50 ms from scan event to cart row painted with 25,000 local products (target, boundary defined in TRD) | P0 | M§6.1, A14 | P |
| POS-002 | Search by name, SKU, PLU, partial barcode; first results ≤ 100 ms p95 at 25,000 products (target, new) | P0 | M§6.1, N | P |
| POS-003 | Multiple barcodes per product | P0 | M§6.1 | U/D |
| POS-004 | Quantity change by keyboard; decimal quantities for weighed items to 3 places | P0 | M§6.1 | U/E2E |
| POS-005 | Weighed items: read scale weight and parse weight-/price-embedded barcodes; formats configurable per tenant | P0 | M§6.12, U-05 | U/H |
| POS-006 | Hold any number of bills per counter; recall; prices re-validated on recall | P0 | M§6.1 | E2E |
| POS-007 | Split tender: cash, UPI, card, customer credit (loyalty later); tender totals must equal bill total | P0 | M§6.1 | U/E2E |
| POS-008 | Item and bill discounts within role limits; above limit needs manager PIN | P0 | M§6.1, 9 | I/E2E |
| POS-009 | Price override requires permission, reason, audit entry | P0 | M§9 | I |
| POS-010 | Tax computed from price/tax snapshot; GST-inclusive and exclusive pricing; documented rounding with golden vectors | P0 | M§9, A05 | U/X |
| POS-011 | Receipt on 58 mm and 80 mm ESC/POS; reprint is marked as duplicate and logged | P0 | M§6.1 | H/E2E |
| POS-012 | Digital receipt (PDF/link) | P1 | M§6.1 | I |
| POS-013 | Returns/exchanges against an original invoice; return without invoice needs manager approval and reason | P0 / P1 (no-invoice) | M§6.1, 9, U-12 | I/E2E |
| POS-014 | Refund to cash or customer credit with credit note; accounting, tax, stock and COGS reversal in one transaction | P0 | M§6.1, 8.2 | I/D |
| POS-015 | Cancel/void a bill with mandatory reason; role-gated; original retained | P0 | M§6.1, 9 | I/E2E |
| POS-016 | Promotion engine: percent/amount off, BOGO, combos, schedule, exclusions | P1 | M§6.1 | U/I |
| POS-017 | Wholesale price tier per customer group | P1 | M§6.1 | U |
| POS-018 | Product variants (size/flavour) | P1 | M§6.1 | U |
| POS-019 | Cashier session with login, shift open with opening float | P0 | M§6.1 | I |
| POS-020 | Shift close: denomination count, expected vs counted, variance recorded, report printed; cash paid out of the drawer is recorded with reason and counted in expected cash | P0 | M§6.1 | I/E2E |
| POS-021 | Cash drawer opens on cash tender; "no sale" opens are logged with user | P0 | M§6.1, 6.12 | H |
| POS-022 | Several counters trade at once in one store (pilot has one counter) | P1 | M§1.3 | I/P |
| POS-023 | No network call, blocking animation or unneeded modal in the normal checkout path | P0 | M§6.1 | E2E/M |
| POS-024 | Five-item keyboard-only mixed-tender checkout under 12 s (target; scripted protocol in TRD) | P0 | M§6.1, A14 | P |
| POS-025 | Touch operation of POS (large targets) | P1 | M§10.1 | M |

### 5.2 Product and inventory
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| INV-001 | Product master: category, brand, pack size, HSN, tax category, MRP, selling price, units, barcodes, SKU/PLU, active flag | P0 | M§6.2 | U/D |
| INV-002 | Base unit plus alternates with exact integer conversion (e.g. bag → kg → g); stock held in base units | P0 | M§6.2 | U |
| INV-003 | Append-only stock ledger; every change is a movement with source document; stock is derived | P0 | M§6.2, A02 | D |
| INV-004 | Batch, manufacture and expiry captured at receiving for flagged products | P0 (depth: O-02) | M§6.2 | I |
| INV-005 | FEFO suggested at billing; expired batch sale blocked unless permitted override with reason | P0 | M§6.2, 9 | I/E2E |
| INV-006 | Near-expiry and expired-stock report; configurable days | P0 | M§6.10 | I |
| INV-007 | Adjustments (damage, expiry write-off, shrinkage, correction) need reason; approval above limit | P0 | M§6.2, 9 | I |
| INV-008 | Stock count with variance review and approved posting | P0 | M§6.2 | I/E2E |
| INV-009 | Blind and cycle counts | P1 | M§6.2 | I |
| INV-010 | Negative stock is recordable; policy configurable; a sale is never blocked by a stale count by default | P0 | A02 | D/I |
| INV-011 | Reorder point and low-stock list; automated purchase suggestions | P0 list / P1 suggestions | M§6.2 | I |
| INV-012 | At least two locations (shop floor, stockroom) with moves between them; racks/bins later | P0 / P1 | M§1.3, 6.2 | I |
| INV-013 | Inter-store transfers | P2 (U-16) | M§6.2 | I |
| INV-014 | Stock valuation report under the tenant's costing policy | P0 | M§6.2, 6.7 | I/X |
| INV-015 | Repack: bulk goods converted to packed units with cost carried through | P1 | N | I |
| INV-016 | Barcode label printing (TSPL/ZPL) | P1 | M§6.2, 6.12 | H |
| INV-017 | Weighted-average costing as additional tenant policy | P2 | M§6.2, A04 | X |

### 5.3 Purchase and suppliers
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| PUR-001 | Supplier master with GSTIN, terms, contacts | P0 | M§6.3 | U |
| PUR-002 | Goods receipt without PO, with batch, expiry, cost, free quantity | P0 | M§6.3 | I |
| PUR-003 | Purchase invoice entry creating payable; duplicate supplier-invoice number rejected | P0 | M§6.3 | I |
| PUR-004 | Supplier payments, partial, allocated to invoices; supplier ledger | P0 | M§6.3 | I |
| PUR-005 | Free quantity cost handling per tenant policy | P0 | M§6.3, 6.7 | U/X |
| PUR-006 | Purchase orders with approval | P1 | M§6.3 | I |
| PUR-007 | Partial and multiple receipts per PO | P1 | M§6.3 | I |
| PUR-008 | Three-way match (PO, GRN, invoice) with qty/price tolerances and variance handling | P1 | M§6.3 | I |
| PUR-009 | Landed cost (freight, charges) allocation | P1 | M§6.3 | U/X |
| PUR-010 | Purchase returns and debit notes | P1 | M§6.3 | I |
| PUR-011 | CSV/Excel import of products, suppliers, opening stock, with row-level error report | P0 | M§6.3, A20 | I |
| PUR-012 | Import of supplier invoices from PDF/CSV with human verification before posting | P2 | M§6.3 | I/M |
| PUR-013 | Trade schemes and purchase discounts beyond free quantity | P1 | M§6.3 | U/X |
| PUR-014 | Payables ageing | P1 | M§6.3 | I |

### 5.4 Customers, Khata and loyalty
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| CUS-001 | Customer profile with minimal fields (name, phone; GSTIN optional) | P0 | M§6.4 | U |
| CUS-002 | Credit sale with per-customer limit and lock-days enforced at POS; override needs manager PIN | P0 | M§6.4, 9 | I/E2E |
| CUS-003 | Customer ledger, receipts, partial payments, balance equals ledger at all times | P0 | M§6.4 | D/I |
| CUS-004 | Overdue ageing report | P0 | M§6.4 | I |
| CUS-005 | Printed/shared statements | P1 | M§6.4 | I |
| CUS-006 | WhatsApp/SMS reminders through an authorised provider; consent flag required | P1 | M§6.4 | I/X |
| CUS-007 | UPI payment link/QR on reminders | P2 | M§6.4 | I |
| CUS-008 | Consent, purpose, retention fields; export and erase workflow | P0 data / P1 UI | M§6.4, S11 | I/X |
| CUS-009 | Customer groups, retail/wholesale class | P1 | M§6.4 | U |
| LOY-001 | Points earn/redeem with ledger; multipliers, exclusions; clawback on returns | P1 (U-13) | M§6.5 | U/I |
| LOY-002 | Offline: earn queued; redemption capped per customer window as a device budget; above cap needs online | P1 | M§8.3, A07 | I |
| LOY-003 | Tiers, expiry, referrals, fraud rules | P2 | M§6.5 | I |

### 5.5 Finance and costing
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| FIN-001 | Seeded chart of accounts, tenant-editable, accountant-reviewed | P0 | M§6.6 | X |
| FIN-002 | Every financial document posts a balanced journal in the same database transaction as the document | P0 | M§8.2, 9 | D/I |
| FIN-003 | Posted records immutable; corrections only by reversal/adjustment with link to source | P0 | M§9 | D |
| FIN-004 | Posting matrix (sales, split tender, credit sales, receipts, purchases, discounts, free qty, supplier payments, returns, refunds, expenses, adjustments, expiry write-offs, cash difference, day close) written and signed off by an accountant | P0 | M§9 | X |
| FIN-005 | Each sale line stores transaction-time COGS; later cost changes never alter it | P0 | M§6.7 | D/I |
| FIN-006 | Day book, general ledger, trial balance | P0 | M§6.6 | I |
| FIN-007 | Profit and loss, balance sheet, cash flow | P1 (P&L, BS) / P2 (cash flow) | M§6.6 | I/X |
| FIN-008 | Day close reconciling sales, tenders, cash count and variance | P0 | M§6.6 | I/E2E |
| FIN-009 | Period locks and approved reopening | P1 | M§6.6, 9 | I |
| FIN-010 | Expense vouchers (the drawer "paid out" in POS-020 is the P0 part) | P1 | M§6.6 | I |
| FIN-011 | Accountant export (CSV; Tally-style format only if U-08 requires and the format is verified) | P1 | M§6.6 | I/X |
| FIN-012 | Costing policy per A04, implemented for FIFO/FEFO batch cost; policy change after go-live is prohibited without migration | P0 | M§6.7, A04 | U/X |

### 5.6 GST and compliance (software function only; validation by CA)
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| GST-001 | Tenant tax mode: regular (P0); composition with bill of supply (P1, P0 if U-06 says composition) | P0/P1 | M§6.8, A18 | X |
| GST-002 | Effective-dated rates per HSN; CGST+SGST, IGST, cess; snapshot on every line | P0 | M§6.8, A05 | U/X |
| GST-003 | Invoice series per counter, ≤16 characters, unique per financial year | P0 | M§6.8, A03 | U/X |
| GST-004 | Tax invoice/receipt layout validated by CA | P0 | M§6.8 | X |
| GST-005 | HSN digit setting per tenant turnover | P0 | M§6.8 | U/X |
| GST-006 | Credit and debit notes with tax reversal | P0 (credit), P1 (debit) | M§6.8 | I/X |
| GST-007 | Data export to prepare GSTR-1 and 3B (not filing) | P1 | M§6.8 | X |
| GST-008 | GSTR-2B reconciliation | P2 | M§6.8 | X |
| GST-009 | E-invoice IRN and QR through an authorised provider adapter; only if U-06 shows it applies | P2 | M§6.8, S12 | X |
| GST-010 | E-way bill | P2 | M§6.8 | X |

### 5.7 Staff, security and operations
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| STF-001 | Roles: Owner, Manager, Cashier, Inventory clerk, Purchase operator, Accountant, Auditor; permissions editable per tenant | P0 | M§6.9 | I |
| STF-002 | Manager PIN approval for: void, high discount, price override, no-invoice return, credit-limit override, stock adjustment, expired-stock override, shift reopen, period reopen | P0 (period reopen P1) | M§9 | I/E2E |
| STF-003 | Approval limits configurable per role | P0 | M§6.9 | I |
| STF-004 | Append-only audit log of sensitive actions with who, what, when, device, reason | P0 | M§9 | D |
| STF-005 | Device registration, assignment, revocation | P0 | M§9 | I |
| STF-006 | Offline PIN login with lockout and rate limiting | P0 | M§9 | I |
| STF-007 | Profit/cost visibility is a separate permission | P0 | M§6.9 | I |
| SEC-001 | Tenant isolation by PostgreSQL RLS; tested for reads, writes, jobs, API, exports, webhooks | P0 (cloud is in the pilot) | M§9 | D/I |
| SEC-002 | Local database encrypted at rest with a documented key and recovery plan | P0 | M§9, A08 | I/M |
| SEC-003 | Signed installers/updates; refuse unsigned | P0 before pilot | M§9 | I/X |
| SEC-004 | Hardware access only through authenticated local interface; no raw port exposure to LAN | P0 | M§9, A09 | I |
| SEC-005 | Backups encrypted; restore drilled before pilot; RPO/RTO set in TRD | P0 | M§9, A22 | I/M |
| SEC-006 | Refresh-token rotation, webhook signatures, replay protection | P1 with cloud | M§9 | I |

### 5.8 Sync, reliability and recovery
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| SYN-001 | Every counter keeps billing with no internet | P0 | M§8 | E2E |
| SYN-002 | A sale is atomic: invoice, payments, stock, tax, COGS, journal (and loyalty) all exist or none do | P0 | M§8.2 | D/I |
| SYN-003 | Idempotent processing: replays and retries never duplicate financial effects | P0 | M§8 | I |
| SYN-004 | W7 last-unit scenario: both sales kept, no duplicates, variance detected, owner alerted, investigation case, authorised correction, full audit | P0 | M§8.1 | I/E2E |
| SYN-005 | Process kill or power loss mid-sale leaves either a complete sale or none; DB recovers on restart | P0 | M§8 | I (fault injection) |
| SYN-006 | Sync centre showing queue depth, last success, errors, conflicts | P0 | M§10.2 | E2E |
| SYN-007 | Same-store counters stay consistent offline (mechanism per D-08; pilot has one counter) | P1 | M§1.3 | I/E2E |
| SYN-008 | Clock-skew tolerance; ordering by server version and device sequence, not wall clock | P0 | M§8 | I |
| SYN-010 | The counter and the owner's other devices (phone, browser, second PC) converge through the cloud: sales and stock flow to owner devices; owner edits (products, prices, approvals, adjustments) flow to the counter; the counter keeps trading when internet is down and catches up automatically | P0 | Gate 5 owner answer | I/E2E |
| SYN-009 | Mobile and Web Admin sync | P1 (phases.md P7) | M§7 | I |

### 5.9 Reports and owner view
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| RPT-001 | Daily/period sales by tender, category, item, hour, staff | P0 | M§6.10 | I |
| RPT-002 | Gross profit with its costing method stated; "sales" never labelled "profit" | P0 | M§6.10 | I/M |
| RPT-003 | Low stock, expiry, stock valuation, receivable ageing | P0 | M§6.10 | I |
| RPT-004 | Voids, returns, discounts by staff and reason | P0 | M§6.10 | I |
| RPT-005 | Slow/dead stock, GMROI, basket size, payables ageing, expenses, operating-profit estimate | P1 | M§6.10 | I |
| RPT-006 | Owner dashboard: today's sales, tenders, cash, dues, stock/expiry risks; each figure marked verified, estimated or forecast | P1 (simple daily summary P0) | M§6.11 | E2E/M |
| RPT-007 | Insights with evidence, date range, metrics, limitations, suggested action; rule-based first | P2 | M§6.11, A25 | M |

### 5.10 Hardware
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| HW-001 | USB keyboard-wedge barcode scanners; serial/Bluetooth later | P0 / P1 | M§6.12 | H |
| HW-002 | ESC/POS 58/80 mm over USB; LAN and Bluetooth later | P0 / P1 | M§6.12 | H |
| HW-003 | Cash drawer through printer kick | P0 | M§6.12 | H |
| HW-004 | Weighing scale on the pilot's protocol (U-04); other protocols added per tested device | P0 | M§6.12 | H |
| HW-005 | Hardware setup and diagnostic screen: test print, test scan, drawer pulse, scale read, with logs | P0 | M§6.12 | H/E2E |
| HW-006 | Published list of tested devices; no universal-compatibility claim | P0 | M§6.12 | M |
| HW-007 | Devanagari receipt printing if U-09 requires | P1 | A13 | H |
| HW-008 | Pole display | P2 | M§6.12 | H |

### 5.11 Platform, onboarding and support
| ID | Requirement | Pri | Src | Verif. |
|---|---|---|---|---|
| ONB-001 | Guided store setup: profile, tax mode, series, tenders, roles, devices | P0 | M§10.2 | E2E |
| ONB-002 | Migration: import, validate, reconcile opening stock and customer dues; signed-off reconciliation report | P0 | A20 | I/X |
| ONB-003 | Training mode that cannot post real financial data | P1 | N | E2E |
| ONB-004 | Licence/activation with configurable offline grace and tenant suspension | P1 | A19 | I |
| SUP-001 | Diagnostic bundle (logs, versions, DB integrity) exportable without customer data | P1 | N | M |
| PLT-001 | Web Admin (separate deployment) | P1 | M§7 | E2E |
| PLT-002 | Owner mobile app (Android/iOS) | P1 (phases.md P7) | M§7 | E2E |
| PLT-003 | Windows backoffice experience distinct from POS | P1 | M§10.3 | M |

## 6. Non-functional requirements
| ID | Requirement (targets to prove, not achieved) | Pri | Verif. |
|---|---|---|---|
| NFR-001 | Performance as in POS-001/002/024, measured on pilot-class PCs, not developer machines | P0 | P |
| NFR-002 | Cold start to ready-to-bill ≤ 10 s on pilot PC (new target) | P0 | P |
| NFR-003 | Money in integer paise; quantities in integer base units; no floats in financial paths | P0 | U/M |
| NFR-004 | Local DB sized for 5 years at pilot volumes (to be computed from U-02) | P0 | P |
| NFR-005 | Accessibility: full keyboard operation; text contrast ≥ 4.5:1; touch targets ≥ 44 px where touch is supported; reduced-motion respected | P0 | M/E2E |
| NFR-006 | Visible offline/sync state at all times; errors say what happened and what to do | P0 | M |
| NFR-007 | No telemetry leaving the device without owner-visible disclosure | P0 | M |
| NFR-008 | Localisation-ready UI (English first; Hindi per U-09); ₹ with lakh/crore grouping | P0 ready / P1 content | M/E2E |
| NFR-009 | Gamification only in Owner/Manager views, never in checkout | P0 | M |

## 7. Pilot scope (proposed)

**In pilot (P0):** Windows POS for **one counter**, with cloud sync to the owner's devices (a browser-based owner view first; the Flutter app later); product, units, batch/expiry for flagged items; stock ledger, receiving, counts, adjustments; supplier invoices and payments; Khata; cash shifts and day close; regular-GST invoicing with credit notes; automatic double-entry postings with an accountant-signed matrix; daily reports and expiry/low-stock; roles, PIN approvals, audit; offline operation and the W7 conflict workflow; encrypted backup with a drill; hardware diagnostics for the pilot's own devices; migration and parallel-run cutover.

**After pilot (P1):** PO and three-way match, promotions, loyalty, reminders, P&L/BS, blind/cycle count, label printing, Web Admin, owner mobile app, period locks, accountant exports, licence/activation.

**Later (P2):** e-invoice/e-way bill adapters, 2B reconciliation, multi-store transfers, pole display, payment-link automation, AI insights.

Pilot exit criteria (proposed): see §8.

## 8. Success measures (targets to prove)
1. Scan-to-cart p95 ≤ 50 ms and five-item keyboard checkout < 12 s on the pilot PC.
2. Replay of the same event batch 100 times creates zero duplicate financial records.
3. W7 scenario passes in an automated test and in a staged live drill.
4. Process-kill test during checkout: zero partial sales across ≥ 1,000 injected failures.
5. Trial balance balances every day; stock valuation reconciles to the ledger.
6. A backup restores on a clean machine within the RTO set in the TRD.
7. Accountant signs the posting matrix; CA validates the tax invoice layout.
8. Two-week parallel run: totals match the old system, differences explained.

## 9. Owner decisions needed
| ID | Decision | Default I will assume if not told |
|---|---|---|
| O-01 | Approve P0/P1/P2 and pilot scope above | As written |
| O-02 | Batch/expiry depth for pilot: capture + FEFO + expired-sale block, or lighter | Capture + FEFO + block |
| O-03 | Offline guarantee between counters in one store | **Resolved by the one-counter pilot:** hub deferred to P6; pilot syncs counter ↔ cloud ↔ owner devices (`TRD.md` D-08) |
| O-04 | Costing policy (A04, D-03) | Actual batch cost for batch items; accountant to confirm |
| O-05 | Pilot includes loyalty? | No (P1) |
| O-06 | Return without invoice in pilot? | No (P1) |
| O-07 | Languages | English first, Hindi-ready |

## 10. Verification and traceability
Every P0 row above has a Verification type. Test design follows Gate 4/5; the traceability matrix (Requirement → PRD → TRD → Design → Phase → Verification) is created when `TRD.md`, `design.md` and `phases.md` exist, and no P0 requirement may stay without a TRD section, a design state and a phase before approval. Items marked X are not claimed as compliant until the external party signs off.
