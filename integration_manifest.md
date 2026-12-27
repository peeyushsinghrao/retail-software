# KoshOS integration manifest (Stage 6) — PROPOSED

Single source of truth for what KoshOS reuses. Status: **planning only; nothing below has been copied or vendored.** **After spike F-1 no foundation is selected** (`TRD.md` §18): where a row says "Odoo" it describes what would apply *if* Odoo is attached as a back office (hybrid, option D), which is neither decided nor recommended yet; the "fallback (option C)" column is equally live. Commits are the ones inspected on 2026-12-27 (`research.md` Part B). "Tests" means upstream test files reviewed, **not executed** (running third-party tests was blocked in this session). Rows were written before F-1; F-1 evidence (research.md Part C) affects rows 3 (stock ledger: valuation drifts after backdating, D6), 16 (accounting: aggregated session entries, mutable unless hash mode, H1–H4) and 22 (offline: counter must be native, A3/A4).

Integration types: Dependency · Vendored · Adapted · Fork · Separate service · Independent (behaviour-based) · Reference · Rejected.

| # | KoshOS domain | Selected (option D) | Source paths / packages | Commit | Licence | Type | Tests (reviewed) | Fallback (option C) |
|---|---|---|---|---|---|---|---|---|
| 1 | POS and billing | KoshOS counter (own) + Odoo `point_of_sale` backend models for ingest | ours: `crates/kosh-core`, `crates/kosh-hw`; Odoo: `addons/point_of_sale/models/pos_order.py` (`_process_order`, uuid) | odoo `5baf35cafb92` | own / LGPL-3 | Independent + Separate service | Odoo POS: 34 test files | Own ingest gateway (TRD §7) |
| 2 | Product catalogue | Odoo `product`, `stock` | `addons/product`, `addons/stock` | `5baf35cafb92` | LGPL-3 | Separate service | not counted | Own (TRD §4) |
| 3 | Inventory / stock ledger | Odoo `stock`, `stock_account` | `addons/stock/models/stock_quant.py`, `addons/stock_account/models/` | `5baf35cafb92` | LGPL-3 | Separate service | not counted | Own lots + ledger; InvenTree traceability as reference |
| 4 | Barcode | USB HID (no library); EAN-13/weight parser in `kosh-hw`; camera: ZXing-C++ (P1); labels: bwip-js (P1) | `crates/kosh-hw/src/barcode.rs`; zxing-cpp `wrappers/`; bwip-js `src/` | zxing-cpp `f7a6cf76bcd7`, bwip-js `4dcf6129ba4b` | own / Apache-2.0 / MIT (+OFL font) | Dependency | not run | same |
| 5 | Batch and expiry | Odoo `stock` lots/expiry (`product_expiry`) | `addons/product_expiry` (not yet read) | `5baf35cafb92` | LGPL-3 | Separate service | — | Own FEFO lots (TRD §3.5) |
| 6 | Unit conversion | Odoo `uom`; counter uses integer base units (`kosh-core`) | `addons/uom` (not yet read) | `5baf35cafb92` | LGPL-3 | Separate service + Independent | — | Own |
| 7 | Warehouse and racks | Odoo `stock` locations; OCA `stock-logistics-warehouse` only after per-module review | OCA 19.0 | OCA `7b3fb302b558` | AGPL-3 | Separate service (Odoo add-on) | — | Own (P1) |
| 8 | Purchasing | Odoo `purchase`, `purchase_stock` | `addons/purchase*` | `5baf35cafb92` | LGPL-3 | Separate service | — | Own (P6) |
| 9 | Supplier management | Odoo partners + vendor bills | `addons/account`, `addons/purchase` | `5baf35cafb92` | LGPL-3 | Separate service | — | Own |
| 10 | Three-way matching | Odoo purchase/bill matching (+OCA if needed) | not yet read | — | LGPL-3 / AGPL-3 | Separate service | — | Own (P6) |
| 11 | Customers and Khata | Odoo partners + receivables; credit-limit enforcement offline in KoshOS counter | `kosh-core` (to build) | — | LGPL-3 / own | Separate service + Independent | — | Own |
| 12 | Loyalty and rewards | Odoo `loyalty`, `pos_loyalty`; LoyaltyOS ledger design as reference | Odoo `addons/loyalty`; loyaltyos `apps/api/prisma/schema.prisma` (`PointTransaction`, `PointLot`) | odoo `5baf35cafb92`, loyaltyos `9adbae8fac5a` | LGPL-3 / MIT | Separate service / Reference | loyaltyos: 115 test files | Adapt LoyaltyOS (MIT) |
| 13 | Promotions | Odoo `loyalty` programs (promotions, coupons); OfferKit core as reference | offerkit `packages/core/src/discount/index.ts`, `redemption/stack.ts` | offerkit `bdd7ad257d1a` | LGPL-3 / MIT | Separate service / Reference | offerkit core: 10 test files | Adapt OfferKit core into `kosh-core` |
| 14 | Payments | Counter tender capture (own); Odoo payment methods | `kosh-core` (to build) | — | own / LGPL-3 | Independent | — | Own |
| 15 | Returns and refunds | Counter return events → Odoo refund orders | own + Odoo POS refunds | — | own / LGPL-3 | Independent + Separate service | — | Own (TRD §5) |
| 16 | Accounting | Odoo `account` with hash-secured journals | `addons/account/models/account_move.py` (`inalterable_hash`, `secure_sequence_number`) | `5baf35cafb92` | LGPL-3 | Separate service | — | Own ledger (TRD §6) |
| 17 | GST | Odoo `l10n_in`, `l10n_in_edi`, `l10n_in_ewaybill*`, `l10n_in_pos`; counter tax via `kosh-core` with rates from Odoo; FloCafe tax-pack design as reference | Odoo `addons/l10n_in*`; FloCafe `docs/decisions/0004-data-only-tax-packs.md` | odoo `5baf35cafb92`, FloCafe `352d8642abda` | LGPL-3 / MIT | Separate service + Independent | — | Own GST tables (data-only packs); india-compliance and Odoo as references |
| 18 | Cash management | KoshOS counter shifts/day close; Odoo session close | own | — | own | Independent | — | Own |
| 19 | Employees and permissions | KoshOS counter roles/PINs; Odoo users for back office | own | — | own / LGPL-3 | Independent | — | Own |
| 20 | Reporting and analytics | Odoo reports + KoshOS owner dashboard; TanStack Table, Recharts; Superset later | `@tanstack/table`, `recharts` | TanStack `1c9b27536fba`, recharts `ec1ec9948f67` | MIT | Dependency | not run | same |
| 21 | AI business intelligence | Rule-based first (P2) | — | — | — | Independent | — | same |
| 22 | Offline sync | Counter event outbox (own, TRD §7); PowerSync for owner devices' read model | powersync-service, powersync-js (web), powersync.dart (Flutter) | `934685d69037`, `e4f152fbe45d`, `caa725365020` | Apache-2.0 | Dependency / Separate service | not run | same, against Supabase Postgres |
| 23 | Hardware | `kosh-hw` + tauri-plugin-thermal-printer (Windows spooler, queue) + escpos-rs drivers + serialport-rs; ESC/POS emulator for tests | plugin `src/desktop_printers/windows.rs`, `src/printer_queue.rs`; escpos-rs `src/driver/*`; serialport-rs | `bbfc360ff94d`, `46a82c3d54c9`, `246ac0cb87dd`, emulator `bbaba47df40a` | MIT / MIT / MPL-2.0 / MIT | Dependency (decide in S-05) | plugin has `src/test/*`, not run; escpos-rs `cargo test` (default features, approved run) failed to compile its examples, library tests not reached | same |
| 24 | Notifications | Later; provider adapters | — | — | — | Independent | — | same |
| 25 | Multi-branch | Odoo multi-company/warehouses (P1) | — | — | LGPL-3 | Separate service | — | Own (P6+) |
| 26 | Integrations (OCR invoices, commerce) | Docling service (P2) with human verification; Saleor later (P2) | docling; saleor | `97a0c7a8d44d`; `30e96205b5ec` | MIT (models unchecked); BSD-3 | Separate service | not run | same |
| — | UI foundation | shadcn/ui components copied in and restyled; Radix primitives; Lucide; Tailwind; Motion | shadcn `apps/v4/registry` (not yet read) | `7d685c2bd1f4`, radix `ae67d893d5ba` | MIT / MIT / ISC / MIT / MIT | Vendored (shadcn) + Dependency | — | same |

## Rejected or reference-only (with reason)
ERPNext, POS Awesome, india-compliance (GPL); KLiK PoS, Metabase core, OCA modules until reviewed (AGPL); OSPOS (visible-footer clause); OpenLoyalty (200-customer limit); DukaanSaathi, KiranaTrack, mybillbook_scrape (no licence); erpnext_gst_compliance (archived); OCA l10n-india (empty); ZXing, ZXing-JS (maintenance mode); Automerge, Yjs, PouchDB (CRDT/document models unsuitable for ledgers); Electric (read path only); PowerSync Tauri plugin (alpha); node-serialport (Node); OpenBoxes (EPL, reference); OFBiz (Java, reference); python-escpos (reference).

## Rules for any future copy
1. Licence decision recorded here **before** any copy. 2. Copied code keeps its header, licence and NOTICE, plus a modification note and the upstream commit. 3. One canonical implementation per business rule. 4. GPL/AGPL code never enters proprietary KoshOS components. 5. `THIRD_PARTY_NOTICES.md` and `sbom.cdx.json` are regenerated in the same commit.

## Spikes
`spikes/f1/` holds KoshOS-authored scripts that drive an externally installed Odoo 19.0 (LGPL-3) for evaluation only. It contains no Odoo source; Odoo itself is not distributed with KoshOS.
