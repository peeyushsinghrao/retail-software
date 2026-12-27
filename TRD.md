# KoshOS — TRD.md (Gate 4 draft v0.1)

Status: **PROPOSED, not approved.** Built on `PRD.md` with the owner's instruction "proceed with the defaults" (PRD §9: O-01..O-07 as listed; O-03 resolved to the store-hub design below because U-03, the store network, is still unknown). Nothing here has been built. The only evidence gathered for this document is in §15 (two throwaway spikes on Linux); everything about Windows, Tauri, real printers and real scales is `UNVERIFIED` until the Phase 0 spikes in §16 pass.

Conventions: `D-xx` decisions (§2); `Sxx` spikes; PRD requirement IDs in brackets. Screens are referenced by `SCR-xx` from `design.md`. No source folders exist yet.

## 1. System context

| Component | Runs on | Owns | Offline? | Phase |
|---|---|---|---|---|
| **Counter app** (Windows POS + Backoffice, Tauri v2) | Each counter PC | Local SQLite, domain logic, hardware, sync client, UI | Yes, fully | P0 |
| **Store hub** (same app in "hub mode", on one designated PC) | One store PC | Store-authoritative DB, LAN sync server, backup, cloud uplink | Yes (LAN only) | P0 |
| **Cloud API** (Fastify modular monolith, TypeScript) | Cloud | PostgreSQL 16+ with RLS, tenants, identity, licensing, reporting, jobs, notifications | n/a | P7 |
| **Web Admin** (React SPA, separate deployment) | Browser | Master data at scale, reports, settings | No | P7 (priority P1) |
| **Owner mobile** (Flutter, Android/iOS) | Phone/tablet | Read models, alerts, approvals, scan-to-lookup | Cached reads only | P7 (priority P1) |
| **Hardware bridge** | Inside the counter app (Rust) | Scanner, printer, drawer, scale, display access | n/a | P0 |

**Revised pilot topology (Gate 5 answers: one counter, owner devices must stay in sync):** the counter app syncs directly to the **cloud sync gateway on Supabase** (D-15); owner devices (browser first, Flutter later) read and write through the same gateway. The in-store hub (D-08, §7.7) is **deferred to P6** for multi-counter customers; the protocol is unchanged (D-09), so the hub is the same service pointed at a LAN. Cloud work therefore moves from P7 into P4 (`phases.md`).

## 2. Decision log

Status values: `PROPOSED` (default, awaiting owner), `SPIKE` (must pass a spike before approval). Evidence is cited from `research.md`/`audit.md`/§15.

| ID | Decision | Reason | Alternatives | Trade-offs | Evidence | Status | Outstanding risk |
|---|---|---|---|---|---|---|---|
| D-01 | One Rust crate, **`kosh-core`**, is the only implementation of money, quantity, tax, rounding, costing lots, posting generation and series logic. It ships native (counter app/hub), as WASM (cloud API, Web Admin), and later via FFI for mobile if mobile ever computes bills. UIs display results and never compute authoritative money. CI also runs shared golden vectors. | Removes three-way rule divergence (A06) at the source | (b) TS core + Dart re-implementation; (c) separate implementations + vectors only | Needs Rust skill; WASM-in-Node build chain; mobile FFI cost deferred | A06; vectors protect either way | PROPOSED + **SPIKE S-01** | If S-01 fails, fall back to (c) with vectors |
| D-02 | No Redis in P0. Cloud background jobs use a PostgreSQL-backed queue (`FOR UPDATE SKIP LOCKED` pattern); library chosen by spike | Redis 8+ license (RSALv2/SSPLv1/AGPLv3); BullMQ needs Redis (verified) | Valkey (not inspected), self-licensed Redis ≤7 | Slightly lower queue throughput; one fewer service to run | `research.md` §4 | PROPOSED | Queue library unverified |
| D-03 | Costing: **cost lots**. Every receipt creates a lot (batch-tracked items: batch lot; others: one lot per receipt). Sale consumes lots FEFO for batch items, FIFO for others. Weighted-average valuation is an optional P2 policy, never mixed per tenant. | One consistent method; deterministic COGS (A04, O-04) | WAC only; mixed per product | FIFO COGS is order-dependent offline → solved in §3.5 | A04 | PROPOSED, needs accountant (X) | Accounting standard compliance of method unconfirmed |
| D-04 | Invoice numbers: per-device series allocated inside the sale transaction; format fits 16 chars, e.g. `C1-2627-000123` (14) | Offline uniqueness (A03) | Central counter (needs network) | Several parallel series per store | S10 (summary) | PROPOSED, needs CA (X) | Whether parallel series satisfy the "consecutive" expectation |
| D-05 | PostgreSQL 16 or newer chosen at the start of P7 (`phases.md`) by checking the support window; schema avoids version-specific features until then | A11 | Fix at 16 | None now | tags seen: REL_18_7, REL_19_0 | PROPOSED | Needs deliberate pick |
| D-06 | Cloud data access: SQL-first migrations + a typed query layer; Drizzle remains a candidate pending a spike that proves RLS, composite keys, constraint triggers and safe migrations | Drizzle 1.0 is at rc; RLS/trigger needs are non-negotiable | Drizzle only | Possibly more hand-written SQL | `research.md` §4 | PROPOSED + **SPIKE S-04** | |
| D-07 | Desktop E2E: Playwright on the web layer with a mocked Rust API for UI flows; separate Windows tests drive the real Tauri app | Playwright cannot be assumed to drive WebView2 | Playwright only | Two harnesses | A28 | PROPOSED + **SPIKE S-03** | |
| D-08 | Store consistency design: **store hub** over LAN (see §7.7), **deferred to P6**; the one-counter pilot does not need it. Fallback: counters run standalone ("island mode") if the hub is unreachable | Gives a shared store view while online-LAN and survives hub loss | Peer-to-peer; each counter independent | Hub is a single point for the shared view, not for selling | O-03; U-03 unknown | PROPOSED | If the store has no wired LAN/Wi-Fi, only island mode applies |
| D-09 | One sync protocol used counter→hub, hub→cloud and mobile/web→cloud (read models) | One thing to test | Separate protocols | Protocol must serve both roles | | PROPOSED | |
| D-10 | Contract source of truth: **JSON Schema files in `contracts/`** (events, API, config) with generated Rust, TypeScript/Zod and Dart types, plus `vectors/` (golden test data) | Cross-language consistency | Rust types as source | Generator tooling unverified | | PROPOSED + **SPIKE S-01** | |
| D-11 | Money = signed 64-bit integer paise; quantity = signed 64-bit integer in the item's **base unit** (grams for weighed goods, millilitres for liquids, pieces otherwise); rates in basis points; costs in integer micro-paise per base unit | No floats anywhere in money or stock | Decimal types | Conversion arithmetic must be written carefully | audit A05 | PROPOSED | |
| D-12 | Hardware access only through in-process Tauri commands. The hub's LAN server exposes the sync API only, never printers or serial ports | A09 | Local HTTP bridge | Shared LAN printers use direct TCP 9100 from each counter | | PROPOSED | |
| D-13 | Local DB: SQLite (WAL, `synchronous=FULL`) encrypted with SQLCipher via `rusqlite` feature `bundled-sqlcipher` | Encryption at rest (A08) | Application-level encryption | Build complexity on Windows | rusqlite Cargo features verified | PROPOSED + **SPIKE S-02** | Build and DPAPI on Windows unverified |
| D-14 | Receipt output through one internal receipt document rendered to ESC/POS text or raster, delivered by Windows RAW spooler, TCP 9100 or COM port | Devanagari and logos need raster (A13) | Driver-rendered printing | Raster is slower and larger | | PROPOSED + **SPIKE S-05** | |
| D-15 | **Cloud backend on Supabase** (owner statement, Gate 5: "We will setup supabase"). Use Supabase-managed PostgreSQL (RLS, Auth/Storage/Cron as needed) for P7. KoshOS keeps its own **sync gateway** as the only writer of financial tables (it must run `kosh-core` validation, quarantine and idempotency); apps never write business tables through Supabase's Data API. Connection mode for the gateway: transaction pooler or direct, with tenant context set per transaction and prepared statements off where the pooler requires it. | Owner direction; gives managed Postgres, backups, auth without running infrastructure | Plain managed Postgres + own auth; self-hosted Supabase (Docker) as exit path | Vendor dependency, cost and region still to be checked; Edge Functions (Deno) hosting of the gateway is unverified, so a small Fastify service stays the default | Supabase docs read this session: transaction-mode pooler does not support session-level `SET`, `LISTEN/NOTIFY`, advisory locks or (shared pooler) prepared statements; Drizzle needs `prepare: false`; self-hosting via Docker documented; Mumbai (`ap-south-1`) listed as an Edge Functions region (database region availability not confirmed) | PROPOSED (needs owner confirmation of meaning) + extends **S-04** | Does **not** replace the store hub: Supabase needs internet, so in-store LAN consistency (D-08) is unchanged. Plan prices, DPDP/data-residency fit and project region unchecked. No Supabase project has been created |

## 3. Domain rules (`kosh-core`)

### 3.1 Numbers
- Money: paise (`i64`). Quantity: base-unit integer (D-11). Percentages: basis points.
- Each product has a base unit and ≥1 selling units with `factor_to_base` (integer) so 1 bag = 25,000 g, 1 kg = 1,000 g. Conversions are exact integers; a unit whose factor would be fractional is rejected at product creation.
- Prices are paise per selling unit. Line amount = `round_half_up(unit_price × qty_base / factor_to_base)`.
- **Rounding policy** (proposed; needs CA/accountant, X): half-up at paise; per line; the bill total is optionally rounded to the nearest ₹1 (tenant setting: none, ₹1, 50 paise) with the difference as an explicit round-off line posted to a round-off account.

### 3.2 Tax
- Rates are an effective-dated table keyed by (tenant, HSN or tax category, valid_from). Rate edits never alter existing documents; every line stores its snapshot (rate bps, CGST/SGST/IGST/cess amounts, HSN, taxable value, price-inclusive flag).
- Exclusive pricing: tax = `round_half_up(taxable × rate_bps / 10000)` per line, split CGST/SGST equally with any odd paisa on CGST (rule to be CA-confirmed).
- Inclusive pricing: `taxable = round_half_up(amount × 10000 / (10000 + rate_bps))`, `tax = amount − taxable`, so the customer's paid amount is preserved.
- Composition tenants: no tax lines; document type is *bill of supply*.
- Golden vectors (`vectors/tax/*.json`) cover each rate, inclusive/exclusive, odd paise, zero-rated, discounts before/after tax, and returns.

### 3.3 Promotions
Evaluated deterministically in `kosh-core` from a promotion snapshot; the applied promotion id and discount per line are stored on the sale. P0 has manual discounts only; the engine is P1 (POS-016).

### 3.4 Document numbering
`device_series(device_id, series_code, fy, next_seq)` increments inside the sale transaction, so a rolled-back transaction leaves no gap. Cancelled bills keep their number with status `cancelled`.

### 3.5 Cost lots and COGS
- `lot(id, product, location, batch_no, mfg, expiry, received_qty_base, total_cost_paise, source_doc)`.
- COGS for consuming `q` base units from a lot = `round_half_up(total_cost_paise × q / received_qty_base)`. It depends only on the lot's constants, not on what other counters consumed, so two offline counters cannot disagree about cost.
- The device chooses the lot at sale time using its local view; the sale line stores `lot_id`, qty and COGS. The server or hub never reallocates. A lot driven negative by concurrent sales is a variance case (§7.5), not a rewrite.
- A later cost correction (supplier invoice differs from GRN, landed freight) creates a **cost adjustment document** that posts the difference to an inventory-cost-variance account (and updates the lot for *future* consumption); past sale lines and their COGS stay unchanged (FIN-005).
- Free quantity: lot `received_qty_base` includes the free units and `total_cost_paise` is the invoice value after trade discount, i.e. the cost is spread over paid + free units (policy; accountant to confirm, PUR-005).
- Sales returns restore quantity to the original sale line's lot at the original COGS. Purchase returns remove quantity at lot cost. Write-offs and adjustments consume lots like sales, with their own COGS-equivalent postings.
- Rounding remainders when a lot is exhausted are posted by a lot-close job to an inventory-rounding account.

## 4. Data model

Tenancy: every row carries `tenant_id`; primary keys are `(tenant_id, id)`; foreign keys include `tenant_id`, so a row cannot reference another tenant's row (verified, §15). IDs are UUIDv7 generated on the device. The local SQLite file serves one tenant but keeps the same columns so rows are shippable unchanged.

### 4.1 Entity groups
1. **Org:** tenant, store, location (floor, stockroom, later rack/bin), counter, device, user, role, role_permission, user_pin (argon2id verifier), approval_limit.
2. **Config:** tax_rate (effective-dated), tax_profile, series_definition, device_series, tender_type, price_list, policy (costing, rounding, offline-trust days, offline loyalty budget), promotion (P1).
3. **Catalogue:** product (incl. `reorder_point_base`, `reorder_qty_base`, `track_batch`, `base_unit`), product_barcode (many per product, unique per tenant), unit, product_unit, category, brand, supplier_product (P1).
4. **Stock:** lot, stock_movement (append-only), stock_balance (derived view/projection), stocktake, stocktake_line, variance_case, variance_case_event.
5. **Parties:** customer (consent/purpose/retention fields), supplier, customer_ledger_entry, supplier_ledger_entry.
6. **Documents:** shift, sale, sale_line, sale_tender, sale_return, sale_return_line, credit_note, goods_receipt, goods_receipt_line, supplier_invoice, supplier_payment, customer_receipt, stock_adjustment, expense, cash_drop, day_close, (P1) purchase_order, po_line.
7. **Finance:** account, journal_entry, journal_line, accounting_period.
8. **Sync and audit:** outbox, inbox_cursor, event_log (hub/cloud), device_registry, quarantine, audit_log (append-only, hash-chained), print_job, hardware_event.

### 4.2 Critical tables and constraints
| Table | Key columns | Constraints and notes |
|---|---|---|
| `sale` | id, store, counter, device, shift, invoice_no, business_date, customer?, status(completed/cancelled), totals (taxable, tax, round_off, total paise), created_device_seq | `UNIQUE(tenant, device, invoice_no)`; immutable after insert except `status` via a cancellation document, enforced by trigger; totals must equal sum of lines (check in `kosh-core`, assert in DB test) |
| `sale_line` | sale, product, lot, qty_base, selling_unit, unit_price, discount, taxable, tax snapshot, hsn, cogs_paise | immutable; `cogs_paise` required |
| `sale_tender` | sale, tender_type, amount, reference, `status` (confirmed / unconfirmed) | Σ tenders = total (checked at commit). An unconfirmed UPI/card tender is posted to the clearing account and listed at shift close and day close until the cashier or manager marks it confirmed or failed (a failure creates a reversal and a receivable) |
| `stock_movement` | id, product, lot, location, qty_base (signed), reason, source_doc_type/id, device, seq | append-only; balance = Σ qty; never updated |
| `journal_entry` / `journal_line` | entry: source doc ref, business_date; line: account, debit, credit, dimensions | `debit ≥ 0, credit ≥ 0`, one side zero; deferred constraint trigger requires Σdebit = Σcredit at commit; entries immutable; reversal entries point to `reverses_entry_id` |
| `variance_case` | product/lot, detected_by_event, expected vs observed qty, status, owner, resolution doc | See §7.5 |
| `audit_log` | actor, action, subject, before/after refs, device, reason, hash, prev_hash | insert-only; hash chain per device |
| `outbox` | seq, event_id, type, payload, acked_at | written in the same transaction as the document |

### 4.3 Cloud schema rules
- RLS enabled **and forced** on every tenant table; policy `tenant_id = current_setting('app.tenant_id', true)::uuid` with matching `WITH CHECK`.
- The app connects as a role without `BYPASSRLS`, not owner, not superuser; migrations use a different role.
- Tenant context is set per transaction with `set_config('app.tenant_id', …, true)`. **Session-level settings are forbidden** (they leaked across transactions in the spike, §15). Pooled-connection tests are mandatory.
- Background jobs, exports and webhooks run under the same tenant-scoped transaction wrapper; there is no code path that queries tenant tables without it.

## 5. Transaction boundaries

All of these are a **single local DB transaction**, then side effects run from a persisted queue:

| Operation | Atomic contents | After commit (retriable, persisted) |
|---|---|---|
| Complete sale | invoice number allocation, `sale`, lines, tenders, stock movements per lot, customer ledger entry (credit tender), journal entry, loyalty ledger (P1), audit rows, outbox event | print job, drawer pulse, display update |
| Cancel/void | cancellation document, reversing stock movements and journal, audit, outbox | print |
| Return/refund | return doc, credit note, reversal journal (revenue, tax, stock at original lot cost, COGS), refund tender or customer-ledger credit, outbox | print |
| Shift close | counted denominations, expected vs counted, variance journal, shift status | report print |
| Receive goods | GRN, lots, stock movements, supplier ledger/payable and journal | label print |
| Stock adjustment / count | adjustment doc, movements, journal, audit | |

Idempotency: the cart assigns the sale UUIDv7 when created; committing the same id twice is a no-op returning the stored result. A crash between commit and printing leaves a `print_job` in `pending`, shown in the status bar, never a lost or duplicate sale (SYN-002, SYN-005).

## 6. Posting matrix (Dr/Cr; **every row requires accountant review**, FIN-004)

Accounts (codes illustrative): Cash, Bank, UPI-clearing, Card-clearing, Customer receivable, Inventory, Input GST (CGST/SGST/IGST), Supplier payable, Sales, Sales returns, Output GST (CGST/SGST/IGST), COGS, Round-off, Discount received, Inventory loss (damage/expiry/shrinkage), Inventory-cost variance, Inventory rounding, Cash short/over, Expense accounts, Opening equity, Credit-note liability.

| Event | Debit | Credit |
|---|---|---|
| Cash sale | Cash (total) ; COGS | Sales (taxable), Output GST, Round-off ± ; Inventory (COGS) |
| UPI/card sale | UPI/Card-clearing ; COGS | as above ; Inventory |
| Split tender | each tender account for its amount ; COGS | Sales, Output GST, Round-off ; Inventory |
| Credit sale | Customer receivable ; COGS | Sales, Output GST ; Inventory |
| Customer receipt | Cash/Bank/clearing | Customer receivable |
| UPI/card settlement to bank | Bank (net), Bank-charges expense (fee) | UPI/Card-clearing |
| Purchase (goods received and invoiced) | Inventory (net of trade discount, incl. capitalised freight), Input GST | Supplier payable |
| GRN before invoice (if enabled) | Inventory | GRN-accrual; cleared at invoice |
| Free quantity | no entry; cost spread into lot (§3.5) | |
| Cash discount on payment | Supplier payable | Cash/Bank, Discount received |
| Supplier payment | Supplier payable | Cash/Bank |
| Sales return, refunded cash | Sales returns, Output GST ; Inventory (restock lot, at original COGS) | Cash ; COGS |
| Sales return, to customer credit | Sales returns, Output GST ; Inventory | Customer receivable ; COGS |
| Return of damaged/unsellable goods | Sales returns, Output GST ; Inventory loss | Cash or receivable ; COGS |
| Purchase return / debit note | Supplier payable | Inventory, Input GST (reversal) |
| Expense | Expense account | Cash/Bank/Payable |
| Stock loss (adjustment, damage, shrinkage) | Inventory loss | Inventory |
| Stock gain | Inventory | Inventory loss (credit) |
| Expiry write-off | Inventory loss (expired) | Inventory |
| Cost adjustment after invoice difference | Inventory-cost variance / Inventory | Supplier payable / Inventory-cost variance |
| Shift cash shortage | Cash short/over | Cash |
| Shift cash excess | Cash | Cash short/over |
| Cash deposit to bank (cash drop) | Bank | Cash |
| Opening balances | Inventory, receivables, Cash/Bank | Payables, Opening equity |
| Reversal of any posted entry | swap of original lines | swap of original lines |
| Day close | no postings of its own; locks the business date once shifts are closed and variances posted | |

Journal lines are a **pure function of the source document** (`kosh-core::post(document)`). Counters create them with the document; hub/cloud recompute and compare (§7.3). Composition tenants omit tax accounts. Items needing accountant decision: GRN accrual use, treatment of bank charges, whether discounts also need a memo account for reporting, and credit-note settlement account.

## 7. Synchronisation

### 7.1 Event envelope
`event_id` (UUIDv7), `tenant`, `store`, `device_id`, `device_seq` (monotonic per device, no gaps), `type`, `schema_version`, `payload` (the document with its stock movements and journal), `device_time` (advisory), `prev_hash`, `signature` (device key over the canonical bytes).

Event types: `sale.completed`, `sale.cancelled`, `return.completed`, `shift.opened/closed`, `goods.received`, `supplier_invoice.posted`, `supplier_payment.posted`, `customer_receipt.posted`, `stock.adjusted`, `stocktake.posted`, `customer.created`, `product.draft_created`, `approval.recorded`.

### 7.2 Upstream ingest (hub, cloud)
1. Authenticate device (mutual TLS via a certificate issued at pairing, or signed token with device-key proof).
2. For each event in `device_seq` order: if `device_seq ≤ last_applied` → acknowledge as duplicate; if `= last_applied + 1` → process; if greater → stop, return `need_from = last_applied + 1`.
3. Uniqueness enforced in the database: `UNIQUE(tenant, device_id, device_seq)` and `UNIQUE(tenant, event_id)`.
4. Each event applies in one transaction with its `server_version` assignment.

### 7.3 Validation without silent loss
Upstream recomputes totals, tax, COGS and journal lines from the document with `kosh-core` (native on hub, WASM in cloud) and checks tender sums, device status and schema version. Failures go to **quarantine** with the full payload and open a case for the owner; the event is neither applied nor discarded, and the device receives `quarantined` (not `acked`) so the shop sees it in the Sync centre (SCR-32).

### 7.4 Downstream pull
Devices pull by `server_version` cursor: master data, other counters' sales as read-model rows (not re-executed), balances, prices. Rows and the new cursor are written in one transaction. Master data is single-writer at the hub/cloud: counters cannot edit prices or products offline. Offline creation allowed only for customers (new UUIDs) and **draft products** that need manager approval before becoming sellable elsewhere.

### 7.5 Conflict classes
| Data | Rule |
|---|---|
| Sales, returns, receipts, adjustments | Immutable events; no conflict, only duplicates (rejected by uniqueness) |
| Stock | Sum of movements. Negative lot/product balance after apply opens or updates a `variance_case` (one open case per product/lot). Sale is never rejected |
| Customer credit limit | Local check against the device's last-known balance; overshoot after merge opens a `credit_overrun` case |
| Loyalty (P1) | Per-device budget of redeemable points per customer per window; earn queued; above budget requires online |
| Master data | Hub/cloud authoritative; version check on write; rejected edits return the current version |
| Invoice numbers | Never collide (per-device series) |
| Config (rates, policies) | Effective-dated, applied by the date on the sale |

### 7.6 The last-unit scenario (W7, SYN-004)
Two counters each sell the last unit offline. On reconnect both events are applied (unique ids, different invoice numbers). The balance becomes −1; a `variance_case` is opened, an alert is raised to Owner/Manager, and the case states: sold quantity, stock before, the two bills, counters, times. Workflow: `open → investigating (recount requested) → resolved(adjustment | explained | supplier-short | theft-suspected) → closed`. Resolution posts an authorised `stock.adjusted` document with reason and link to the case; the original sales are untouched. Physical stock is unknown until counted: the system detects and records, it does not fix reality.

### 7.7 Store hub and island mode
- Hub = counter app in hub mode, started on a designated PC; serves the sync API over TLS on the LAN; is also a counter if desired. Pairing: owner approves a device with a one-time code; device generates a keypair; hub issues a certificate.
- Counters push/pull continuously. If the hub is unreachable they continue **island mode**: own lots, own series, own outbox. On return they push, then pull.
- Hub loss: counters hold their full documents; the hub is rebuilt from the latest encrypted backup plus replayed counter events. Counters retain outbox payloads until the hub or cloud confirms a durable checkpoint, and at least 30 days.
- Hub to cloud: same protocol, hub as a device-like client with its own sequence.

### 7.8 Time, trust and revocation
- Ordering uses `(device_id, device_seq)` and `server_version`, never wall clock. `business_date` is stamped on the device; a clock that moves backwards more than a tolerance (proposed 5 minutes) blocks trading until a manager confirms, and the hub's clock is fetched at each contact for comparison.
- **Offline-trust window** (proposed 72 hours, configurable): after that without contact a counter requires reconnection or an owner override.
- Revocation: the hub/cloud marks a device revoked and records its last accepted seq; later events are quarantined for owner review. The device learns at next contact and locks.

### 7.9 Recovery
A device that fails its integrity check on start is locked to read-only recovery: restore from backup (§8.5), then re-pull. Interrupted sync is safe: apply is per-event atomic, cursors advance in the same transaction.

## 8. Counter app architecture (Tauri v2 + Rust + React)

### 8.1 Process model
Rust core owns: SQLite, `kosh-core`, hardware, sync, backup, updater. The React UI is a thin client over typed Tauri commands and an event stream; all authoritative arithmetic is in Rust (D-01). Command names and payloads are generated from `contracts/` (D-10).

### 8.2 Scan-to-cart path (POS-001)
Scanner (keyboard wedge) keystrokes are classified in the UI by inter-key interval (default ≤ 30 ms, min length 6, Enter terminator, configurable prefix/suffix) and sent as one `cart.add_barcode` command. Rust resolves it from an **in-memory index** (barcode → product, built at start, updated incrementally from the DB), runs lot choice (FEFO/FIFO), updates the cart and returns the new cart view. No disk and no network on this path. Latency budget (proposal, to measure): IPC ≤ 5 ms, resolve + cart ≤ 2 ms, React commit and paint ≤ 20 ms, total p95 ≤ 50 ms.
Cart state is held in Rust; each change is also persisted to a `cart_draft` row so a crash recovers the open bill.

### 8.3 SQLite settings
WAL; `synchronous=FULL` for financial commits; `foreign_keys=ON`; `busy_timeout` set; one writer connection (serialised write queue) plus read connections; integrity check on start (quick) and weekly (full); backup uses SQLite's online backup API. Sale commit is a single short transaction (§5).

### 8.4 Encryption and keys
SQLCipher database key (DEK) random per install, wrapped by Windows DPAPI (user or machine scope, decision pending S-02), plus a **recovery key** shown once to the owner and stored by them. Backups are encrypted with a separate backup key derived from the owner passphrase. Key loss without the recovery key is unrecoverable; the setup flow says so.

### 8.5 Backup and restore
Local encrypted backup daily and at day close to a configured folder/drive; hub also uploads to cloud when available. **Proposed RPO** ≤ 24 h local, ≤ 15 min when cloud is reachable; **RTO** ≤ 4 h to bring a replacement hub up. Restore drill on a clean machine is a pilot gate (SEC-005). Restored backups are verified (integrity check and ledger balance check) before use.

### 8.6 Hardware (D-12, D-14)
- **Scanner:** HID wedge first; serial/Bluetooth-SPP through the Rust serial layer later. EAN-8/13 and UPC check digits validated; weight/price-embedded barcode templates are configurable per tenant (e.g. prefix, item-code digits, weight/price digits, check digit) until U-05 is answered.
- **Printer:** `ReceiptDocument` → renderer (ESC/POS text with code pages, or raster for Devanagari/logo/QR) → transport (Windows RAW spooler by printer name, TCP 9100, COM). Print jobs persisted with states `pending/printing/done/failed`; reprint adds "DUPLICATE" and logs the user.
- **Drawer:** ESC/POS pulse through the printer; `no_sale` opens logged with reason and user.
- **Scale:** trait-based driver with per-model profile (baud, framing, request vs continuous, stable flag); simulator for tests; unknown models are added only after a test on the real device.
- **Diagnostics (HW-005):** test print, test scan, drawer pulse, scale read, with logs, exported without customer data.
- Tauri capabilities allow-list only these commands; strict CSP; no remote content; devtools disabled in release builds.

### 8.7 Updates
Signed installers and updates; the updater verifies a signature before applying, and refuses on failure (SEC-003). The Tauri updater's exact signing mechanism is to be confirmed from its documentation in S-02. Staged rollout with rollback keeps the previous version installed.

## 9. Cloud architecture (P7 in `phases.md`)

- **Modules** (TypeScript, one deployable): identity, tenancy, devices, sync-gateway, catalogue, inventory, sales-ingest, purchasing, finance, gst, reporting, notifications, licensing. Modules talk through in-process interfaces; each owns its tables.
- **API:** REST with schemas generated from `contracts/`; idempotency key on non-sync writes; request ids; per-tenant rate limits.
- **Auth:** devices by certificate or key-proof token; users by short-lived access tokens (proposed 15 min) and rotating refresh tokens with reuse detection; step-up approval for owner-sensitive actions.
- **Jobs:** PostgreSQL-backed queue (D-02) for reports, reminders, exports; every job carries a tenant id and opens a tenant-scoped transaction.
- **Webhooks (outbound):** HMAC-signed payload with timestamp and nonce; receivers reject stale or repeated nonces. Inbound provider webhooks verify the provider's signature.
- **Object storage:** invoice PDFs, backups, exports; keys prefixed by tenant; signed short-lived URLs.
- **Observability:** structured logs with tenant id, no customer PII; audit separate from logs.

## 10. Security

| Threat | Control |
|---|---|
| Cross-tenant access | RLS forced, composite FKs, tenant-scoped transactions, non-owner role, automated tests (SEC-001, §15) |
| Stolen counter PC | SQLCipher + DPAPI-wrapped key; device revocation; offline-trust window |
| PIN brute force on a copied database | PIN verifiers stored inside the encrypted DB; argon2id; manager PIN ≥ 6 digits; per-device lockout; **residual risk accepted:** an attacker with Windows admin on a running machine can reach keys — mitigated by logged, reviewed approvals and caps on offline approval amounts |
| Tampered events | device signatures, hash chain, server recompute (§7.3) |
| Replay | unique constraints on `(device, seq)` and `event_id`; nonce on webhooks |
| Local bridge abuse | no listening hardware socket; sync server authenticates devices (mTLS) |
| Malicious update | signature check before install |
| Insider fraud | PIN approvals, immutable records, append-only audit, void/discount reports, no-sale logging |
| Telemetry | No telemetry, usage data or customer data leaves the device without a setting the owner can see and switch off; crash/diagnostic bundles are exported manually and contain no customer data (NFR-007, SUP-001) |
| Privacy | minimal customer fields, consent/purpose/retention (DPDP, S11), export/erase workflow, log redaction |
| Supply chain | pinned dependency versions, lockfiles, license review, no unreviewed agent plugins in CI |

## 11. GST and compliance engine

Software function only; validation by a CA is a gate (PRD §6, X items).
- `tax_profile` per tenant: regular or composition; turnover band (drives HSN digit minimum per S09); state; GSTIN.
- Rate lookup by (HSN, date); effective-dated (S07: rate structure changed 22 Sep 2025).
- Invoice template fields are configured against a **CA-approved field list** (to be supplied at validation; not asserted here).
- Credit notes reference the original invoice and reverse its tax snapshot, not today's rate.
- Data export for GSTR-1/3B preparation (P1) is a report, not filing. E-invoice IRN/QR and e-way bill are adapters behind an interface (P2); applicability depends on U-06 and a confirmation of the reported 2027 scope change (S12).
- Dynamic QR for B2C, GSTR-2B reconciliation and GSP/IRP onboarding are unresearched (`research.md` §3).

## 12. Performance measurement protocol

| Target | Measurement |
|---|---|
| POS-001 scan→cart p95 ≤ 50 ms | Start: Enter keydown of the scanned code in the webview. End: the frame in which the new cart row paints (performance marks + frame callback). 25,000 products, 10,000 scans, cold and warm, on the **pilot-class PC** (spec TBD, U-14), AC power, antivirus on |
| POS-002 search p95 ≤ 100 ms | Keystroke to results painted, 25,000 products, typing realistic names |
| POS-024 five-item checkout < 12 s | Two parts: (a) software-attributable time ≤ 1.0 s across the whole flow, measured by instrumentation; (b) end-to-end time with ≥ 10 trained staff on the pilot hardware, scripted basket (5 distinct scanned items, one quantity change, split cash + UPI, no customer), timer from first scan to receipt print command |
| NFR-002 start ≤ 10 s | Cold boot of the app to ready-to-bill |

The numbers in §15 show database lookups are microseconds on this Linux VM; they do **not** demonstrate the UI target.

## 13. Test architecture (PRD verification codes)

| Code | How | Notes |
|---|---|---|
| U | `cargo test` for `kosh-core` with golden vectors in `vectors/`; the same vectors run against WASM and any other binding | tax, rounding, units, costing, posting, series |
| D | SQL tests on ephemeral PostgreSQL and SQLite: RLS, composite FK, journal balance, immutability, append-only | mirrors §15 |
| I | hub/cloud integration tests: idempotent replay ×100, out-of-order, gaps, interrupted sync, quarantine, revocation, W7 | |
| E2E | Playwright on the web UI with a mocked core; Windows-driven tests for the real app (S-03) | |
| P | benchmark harness on pilot-class PC (§12) | |
| H | ESC/POS capture emulator, serial simulators, then the pilot's real devices | emulator tools unverified |
| Fault injection | kill the process at random points during sale commit ≥ 1,000 times; power-loss simulation on the VM; assert no partial sale and a consistent journal | SYN-005 |
| X | CA/accountant/legal sign-offs listed in §16 | |

## 14. Repository layout (not created yet)

`contracts/`, `vectors/`, `crates/kosh-core`, `crates/kosh-store`, `crates/kosh-sync`, `crates/kosh-hw`, `apps/counter` (Tauri + React), `apps/web-admin`, `services/api`, `apps/mobile`, `packages/ui` (shared React components), `design-tokens.json`, `docs/` (ADR copies not needed; decisions live here).

## 15. Evidence gathered this session (throwaway spikes, Linux VM)

| Check | Result | Limits |
|---|---|---|
| SQLite barcode lookup, 25,000 products, 20,000 lookups (Python `sqlite3`) | p50 2 µs, p95 3 µs, p99 4 µs | Python, warm cache, virtual disk; not the UI path |
| SQLite 5-line sale commit, WAL, `synchronous=FULL`, 300 commits | p50 0.14 ms, p95 0.25 ms, max 0.54 ms | A VM's disk flush is not a shop PC's; the real fsync cost must be measured on the pilot hardware |
| PostgreSQL 16.16, RLS forced, non-bypass role | Fail-closed with no tenant set (0 rows); cross-tenant read 0 rows; cross-tenant write rejected by `WITH CHECK`; composite FK blocked a cross-tenant reference; **session-level setting leaked tenant context to the next transaction** (so it is forbidden); deferred constraint trigger rejected an unbalanced journal at commit and accepted a balanced one; update of a posted sale rejected by trigger | One database, one pooled-style connection, simple policies. Superusers/owners without FORCE bypass RLS; the app role must not be either |

## 16. Spikes and open items

| ID | Spike / item | Exit criterion |
|---|---|---|
| S-01 | `kosh-core` compiles to native and WASM, runs the same vectors in Node and in the Tauri app; contract generators for Rust/TS/Dart work | Identical results on all vectors; build time acceptable |
| S-02 | Tauri v2 on Windows 10/11: WebView2, installer, SQLCipher build, DPAPI key wrap, signed update | Installable, encrypted DB opens after reboot, update refuses a bad signature |
| S-03 | Desktop E2E harness on Windows | Scripted checkout runs unattended |
| S-04 | Cloud data-access layer vs RLS/trigger needs on Supabase (pooler modes, RLS via per-transaction setting, Supabase Queues/Cron vs own queue); gateway hosting choice | Tenant isolation suite passes through the chosen layer |
| S-05 | Printer pipeline with the pilot's printer: text and raster, Devanagari, drawer pulse | Receipt matches approved layout on real device |
| S-06 | Scale protocol of the pilot's scale | Stable-weight reads in the simulator and real scale |
| S-07 | Pilot-class PC baseline measurements | §12 protocol runs; numbers recorded |

**External validations (X):** costing method and posting matrix (accountant); invoice series, receipt/invoice layout, rounding, composition handling, HSN digits (CA); DPDP consent/retention text (legal); Windows code-signing certificate procurement; any payment-provider or e-invoice provider contracts.

**Not designed yet:** data migration tooling details (needs U-07); licensing/activation protocol (ONB-004); mobile offline cache design; reporting read-model design; multi-store transfer flow; UPI/card integration beyond manual reference capture.

## 17. P0 coverage map (requirements not cited elsewhere in this file or in `design.md`)

Written after a mechanical check that found 30 of 98 P0 requirements with no explicit citation. "Gap" means the requirement is **not yet designed**; it is not hidden.

| PRD | Covered by TRD | Covered by design | Status |
|---|---|---|---|
| INV-010 negative stock policy | §3.5, §4.2 (movements), §7.5 | SCR-12, SCR-35 | Covered |
| INV-011 reorder point / low-stock list | §4.1 (`reorder_point_base`), reporting read model | SCR-12, SCR-28 | **Gap:** report query and alert design not written |
| INV-014 stock valuation | §3.5 (Σ remaining lot cost) | SCR-28 | Covered |
| PUR-001 supplier master | §4.1 | SCR-19 | Covered |
| PUR-011 CSV/Excel import | §16 "not designed yet" | SCR-01, SCR-10 | **Gap:** importer design needs U-07 |
| CUS-001 customer profile | §4.1, §7.4 (offline create) | SCR-05 (F2), SCR-21 | Covered |
| CUS-008 consent, purpose, retention | §4.1, §10 | SCR-21 | Covered for data; export/erase UI is P1 |
| FIN-012 costing policy | D-03, §3.5 | SCR-34 | Covered, needs accountant (X) |
| STF-004 audit log | §4.2, §10 | SCR-37 | Covered |
| SEC-002 local DB encryption | D-13, §8.4 | SCR-33 | Covered, needs S-02 |
| SEC-004 hardware access restriction | D-12, §8.6, §10 | SCR-31 | Covered |
| SYN-001 offline billing | §7.7 | SCR-05 (no change when offline), SCR-32 | Covered |
| SYN-003 idempotent processing | §5, §7.2 | SCR-32 | Covered |
| SYN-007 same-store consistency | D-08, §7.7 | SCR-32 | Covered, depends on U-03 |
| SYN-008 clock skew | §7.8 | SCR-32 | Covered |
| HW-001…004, HW-006 | §8.6 | SCR-31 | Covered; real devices pending (S-05, S-06) |
| ONB-001 guided setup | n/a (configuration) | SCR-01 | Covered |
| ONB-002 migration and reconciliation | §16 "not designed yet" | SCR-01 | **Gap:** needs U-07 |
| NFR-001 performance | §12 | §7 | Covered |
| NFR-003 integer money | D-11, §3.1 | n/a | Covered |
| NFR-004 five-year sizing | none | n/a | **Gap:** needs U-02 |
| NFR-005 accessibility | n/a | §2.1, §7 | Covered |
| NFR-006 offline/sync visibility, error wording | §7 | §3, §5 | Covered |
| NFR-007 no silent telemetry | §10 | n/a | Covered |
| NFR-008 localisation | n/a | §2.2 | Covered for design; translations and fonts pending U-09 |
| NFR-009 no gamification in checkout | n/a | §5 | Covered |

Four gaps remain (INV-011 detail, PUR-011, ONB-002, NFR-004); three need owner answers (U-02, U-07).

## 18. Foundation selection (Stage 5) — PROPOSED, needs owner decision

Evidence: `research.md` Part B (code paths and commits). Scores are 1–5 judgements from that evidence, multiplied by weight/5. They are `INFERRED`, not measured; the ranking is sensitive to the financial-invariant and maintenance scores.

| Criterion (weight) | A ERPNext | B Odoo Community | C Custom KoshOS | D Hybrid: KoshOS edge + Odoo back office |
|---|---|---|---|---|
| Functional coverage (15) | 5 → 15 | 5 → 15 | 1 → 3 | 4 → 12 |
| Reusable code (15) | 4 → 12 (only under GPL) | 4 → 12 | 3 → 9 (permissive libs + MIT designs) | 4 → 12 |
| Indian retail (15) | 5 → 15 (india-compliance, GPL) | 5 → 15 (l10n_in, EDI, e-way bill, POS in core, LGPL) | 3 → 9 (we build GST; references exist) | 5 → 15 |
| Financial maturity vs owner invariants (15) | 3 → 9 (mature; floats, 0.5 allowance, deletes/recreates later GL on repost) | 3 → 9 (mature, hash-secured books; floats; POS posts per session) | 4 → 12 (fits invariants by design; unproven) | 4 → 12 (edge keeps per-sale immutable events; books in Odoo) |
| Offline and multi-counter (10) | 1 → 2 (POS online-only) | 3 → 6 (browser IndexedDB, uuid idempotency) | 5 → 10 | 5 → 10 |
| Hardware (10) | 2 → 4 | 3 → 6 (iot_drivers) | 4 → 8 (Tauri plugin, escpos-rs, serialport-rs) | 4 → 8 |
| UX/customisation (5) | 2 → 2 | 2 → 2 | 5 → 5 | 3 → 3 (back office stays Odoo UI) |
| Cross-platform (5) | 2 → 2 | 3 → 3 | 5 → 5 | 4 → 4 |
| Licensing flexibility (5) | 2 → 2 (GPL) | 4 → 4 (LGPL core) | 5 → 5 | 4 → 4 |
| Long-term maintenance (5) | 4 → 4 | 4 → 4 | 2 → 2 (owner + Claude own everything) | 2 → 2 (two systems; yearly Odoo upgrades) |
| **Total (100)** | **67** | **76** | **68** | **82** |

**Recommendation (PROPOSED): option D**, conditional on spike **F-1** passing. KoshOS keeps what only it does well: the offline Windows counter (Tauri/Rust, `kosh-core`, hardware), the owner experience and the design. **Odoo Community becomes the system of record** for catalogue, prices, tax rates, suppliers, customers, purchasing, stock ledger, accounting, GST returns, e-invoice and e-way bill. This removes most of the back-office build (accounting, procurement, GST reporting) that dominates P3 and P6.

**Why not B alone:** fastest to a working store, but the counter would be a browser POS (IndexedDB offline, browser printing via IoT drivers), the brand and UX would be Odoo's, and per-sale atomic postings would not exist. Keep it as the fallback if the hybrid integration fails F-1. **Why not A:** GPL across the whole product, server-dependent POS, and the history-rewriting repost model. **Why not C:** best fit to the invariants but the most reinvention for a two-person team; keep as fallback if Odoo integration or licence review fails.

### 18.1 Domain ownership under D (one canonical implementation per domain)
| Domain | Owner | Note |
|---|---|---|
| Sale capture, offline, shifts, cash drawer, receipts, hardware | KoshOS edge | Immutable local events; `kosh-core` arithmetic |
| Catalogue, prices, units, barcodes, tax rates, customers, suppliers | Odoo | Read-only cache on the counter |
| Stock ledger and valuation | Odoo | Edge keeps a projected balance; variance cases raised by the gateway (TRD §7.6) |
| Accounting, GST, returns filing data, e-invoice, e-way bill | Odoo (`account`, `l10n_in*`) | Journals secured with hash (`restrict_mode_hash_table`) |
| Purchasing, GRN, matching | Odoo `purchase`, `stock` (+ OCA only after per-module AGPL review) | |
| Loyalty and promotions | Odoo `loyalty`/`pos_loyalty`, extended if needed | LoyaltyOS/OfferKit become references only, to avoid two point ledgers |
| Owner dashboard, alerts, approvals | KoshOS (browser first, Flutter later) | Reads via gateway; PowerSync for device sync if kept |

### 18.2 Conflicts the owner must resolve before adopting D
1. **Supabase (D-15)** becomes redundant: Odoo brings its own PostgreSQL, users and API. Keep Supabase only if the gateway needs its own store.
2. **Per-sale journals:** Odoo POS posts accounting per session. Either accept that (the sale is still recorded immediately as a `pos.order` with payments and stock moves, books are created at session close) or ingest each sale as its own posted move. This changes PRD FIN-002's wording.
3. **Two tax engines:** the counter computes tax offline with `kosh-core`; Odoo recomputes on ingest. F-1 must prove identical results on the golden vectors, or the gateway must post the counter's figures as-is.
4. **Floats in Odoo:** amounts are rounded floats in Python and numeric in Postgres. Integer paise remain guaranteed on the counter and in the event log, not inside Odoo.
5. **Hosting and operations:** Odoo needs a server (cloud or store PC), backups and a yearly version upgrade.

### 18.3 Spike F-1 (needs owner approval: it runs third-party code)
Isolated Odoo 20 Community with `l10n_in` and `l10n_in_pos`: create an Indian company, ingest 1,000 counter sales through the API with replayed duplicates, compare tax with `vectors/`, close a session, check GST reports and hash-secured journals, measure the effort to keep Odoo's UI acceptable for the accountant. Exit: no duplicates, tax identical or explained, accountant can work in it. If F-1 fails → option C (or B for a quick pilot).

### 18.4 Licensing model (owner decision)
| Model | What it means here | Recommendation |
|---|---|---|
| A. Fully open source | Publish KoshOS under an OSI licence | Possible, not required |
| **B. Proprietary product on permissive dependencies** | KoshOS edge, gateway and apps proprietary; only MIT/BSD/Apache/ISC/MPL (file-level) code inside | **Recommended for KoshOS's own components** |
| C. Built on a copyleft ERP | ERPNext (GPL) would put the product under GPL | Not recommended |
| **D. Hybrid** | Proprietary KoshOS components talk to an unmodified LGPL Odoo over its API; any KoshOS Odoo add-ons licensed per legal advice; no GPL/AGPL code copied into proprietary parts; OCA AGPL modules only as separate Odoo add-ons after review | **Recommended if option D foundation is chosen; needs a lawyer's confirmation** |

An API boundary is not assumed to settle copyleft questions; GPL/AGPL repositories stay reference-only until reviewed.
