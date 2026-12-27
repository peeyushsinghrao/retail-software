# KoshOS — design.md (Gate 4 draft v0.1)

Status: **PROPOSED, not approved.** This is a specification, not a visual mock-up: no screen has been drawn, rendered or tested with cashiers. Contrast figures were computed this session (WCAG 2.x formula). No design skill or generator was used; `ui-ux-pro-max` was inspected at README level only (`research.md` §4) and is an adopt-candidate once approved. Architecture is in `TRD.md`; requirements in `PRD.md`.

## 1. Direction

**"Precision ledger, tactile speed"** (V1 direction kept, since it fits the product). Two personalities in one system:
- **Cashier HUD:** quiet, dense, predictable, large numerals, zero decoration, no animation that waits for the user.
- **Owner/Manager Command:** calm hierarchy, purposeful charts, honest labelling of verified/estimated/forecast figures, small tasteful motion.

Visual motifs (original): ruled-ledger alignment (right-aligned tabular numbers, hairline row rules), a single teal brand colour with saffron used sparingly for emphasis, warm paper-like light theme and an ink-dark theme. Avoid card-grid sameness: dashboards use one dominant "state of the business" band, then ranked lists, not equal tiles. No competitor logos, layouts or assets are reproduced.

## 2. Design tokens

Single source: `design/design-tokens.json`, built by `tools/build_tokens.py` into CSS variables, **which fails if any of 52 contrast checks (26 pairs × 2 themes, including status tints) drop below their minimum** (all pass as of WP0.7). Planned: also generating Tailwind v4 theme variables for web/desktop and a Dart theme for mobile (generator to be confirmed in S-01; Tailwind's current CSS-first theme syntax must be checked against its docs at implementation).

### 2.1 Colour (all ratios computed; "on bg/surface/surface-2" columns)
Light: bg `#F8F7F4`, surface `#FFFFFF`, surface-2 `#EFEDE7`, border `#DAD6CE`.
Dark: bg `#0D1117`, surface `#161B22`, surface-2 `#1F2630`, border `#30363D`.

| Role | Light value | Contrast on bg / surface / surface-2 | Dark value | Contrast on bg / surface / surface-2 |
|---|---|---|---|---|
| Text | `#161A22` | 16.27 / 17.43 / 14.89 | `#E6EDF3` | 16.02 / 14.64 / 12.90 |
| Text muted | `#4A5565` | 7.05 / 7.56 / 6.46 | `#9AA7B4` | 7.71 / 7.05 / 6.21 |
| Brand (teal) | `#0F766E` | 5.11 / 5.47 / 4.68 | `#2DD4BF` | 10.17 / 9.29 / 8.19 |
| Accent text (saffron) | `#B45309` | 4.69 / 5.02 / **4.29** | `#F59E0B` | 8.81 / 8.05 / 7.09 |
| Danger | `#B42318` | 6.14 / 6.57 / 5.62 | `#FF8A80` | 8.29 / 7.58 / 6.67 |
| Success | `#17703A` | 5.74 / 6.15 / 5.25 | `#4ADE80` | 10.86 / 9.93 / 8.74 |
| Warning text | `#8A4B08` | 6.34 / 6.79 / 5.80 | `#FBBF24` | 11.34 / 10.36 / 9.13 |
| Info | `#1D4ED8` | 6.26 / 6.70 / 5.72 | `#7DB4FF` | 8.87 / 8.11 / 7.14 |

Rules: saffron text `#B45309` is **not allowed on surface-2** (4.29:1); use warning-text there. White on brand `#0F766E` is 5.47:1 (primary buttons); dark `#1A1100` on saffron fill `#F59E0B` is 8.70:1 (accent buttons). V1's `#D97706` is rejected for text (2.97:1 on light; white on it 3.19:1). Colour is never the only signal: statuses pair colour with an icon and a word. Focus ring: 2 px brand colour (5.11:1 light, 10.17:1 dark) with 2 px offset. Windows forced-colours/high-contrast mode must be tested (WebView2 support to be verified in S-02).

### 2.2 Typography
- **Decision (WP0.7, verified 2026-12-27 with fontTools on the Fontsource 400-weight files):** Plus Jakarta Sans has ₹ but **no Devanagari**; JetBrains Mono has **no ₹ glyph** and no tabular-figure feature; Noto Sans covers Latin, Devanagari and ₹ and has `tnum`. KoshOS uses **one family, Noto Sans (Latin + Devanagari subsets), with tabular figures for all amounts**; JetBrains Mono and Plus Jakarta Sans are dropped. Fonts are bundled (OFL licence in `design/mockups/fonts/`). Rendering of Devanagari and ₹ was checked in Chromium screenshots; Windows WebView2 rendering is still unverified (S-02).
- **Superseded note:** V1 chose Plus Jakarta Sans; its Devanagari coverage was unverified. Proposal: a family with both Latin and Devanagari under an open licence, bundled with the app (no CDN, the product is offline-first). Candidate: Noto Sans + Noto Sans Devanagari; final pick after a rendering test of ₹, Devanagari digits, and 11 px–48 px sizes (S-05 receipts, UI test on pilot PC).
- **Numerals:** tabular figures everywhere money appears. JetBrains Mono (V1) is kept as a candidate for POS totals and ledger columns only if it tests well beside the UI face; otherwise use the UI face with `tabular-nums`.
- Scale (px): Cashier cart 20, cart total 48 (bold), tender amounts 32; Backoffice body 14, table 13, headings 16/20/28; Mobile body 16, minimum 12 for tertiary text. Line height 1.4 body, 1.1 numerals.
- Amounts: `₹` prefix, lakh/crore grouping (`₹1,23,456.00`), negative in parentheses plus a sign in text exports. Locale-aware (English now, Hindi-ready).

### 2.3 Space, shape, depth, motion
- 4 px base grid; control height 40 px Backoffice, **48 px POS**, 48 dp mobile; touch targets ≥ 44 px wherever touch is supported.
- Radius 6 px controls, 10 px panels; borders over shadows in light theme; shadow only on overlays.
- Icons: Lucide (ISC), stroke 1.75.
- **Motion rules:** Cashier HUD: none that delays input; state feedback ≤ 120 ms (row highlight, total tick), never awaited. Owner/Manager: Motion (`motion/react`) for chart transitions, panel reveal, checklist progress, 150–300 ms ease-out; always honour `prefers-reduced-motion` (replace with instant/opacity). No animation on data tables with > 50 rows.

## 3. Information architecture and platform behaviour

| Platform | Primary jobs | Navigation | Layout notes |
|---|---|---|---|
| **Windows POS** (full screen) | Bill, hold/recall, return, shift | No sidebar. Status bar + function-key strip. Backoffice reached by Alt+B (permission) | Min 1366×768 at 100–150% DPI; keyboard-first, touch-capable |
| **Windows Backoffice** | Purchase, stock, ledgers, setup, reports | Left rail (modules) + command palette `Ctrl+K`; tabs for open documents | Data grids with keyboard editing; split panes; dense 13–14 px |
| **Web Admin** | Bulk master data, reports, settings, user admin | Top bar + left rail; responsive 360 / 768 / 1024 / 1440 | Same components as Backoffice, lighter density, no hardware features |
| **Android phone** | Glance, alerts, approvals, lookups | Bottom bar: Today · Alerts · Approvals · Reports · More | One column; swipe-free critical actions; offline shows last data with age |
| **Android tablet** | Manager floor tool: stock lookup, receiving/counting with camera scan | Navigation rail + list-detail panes | Two-pane; landscape-first for counting |
| **iPhone** | As Android phone | Tab bar (system conventions), large title, sheets | Safe areas, Dynamic Type, VoiceOver labels |
| **iPad** | As Android tablet | Sidebar + split view | Pointer and keyboard support |

Mobile and tablet are **different task sets, not scaled desktops**: no ledger entry grids on phones; approvals and alerts are first-class there. Mobile POS is out of scope for P0/P1.

Global shell elements (Windows apps): status strip with store · counter · user · shift timer; **sync chip** (Online / LAN only / Island / Syncing n / Attention); printer chip; scale chip; hub chip. Chips are always visible and never modal.

## 4. Keyboard map (single source of truth; proposal to validate with cashiers)

Reserved/avoided: F1 is the only function key with a system meaning (help). F5 (reload), F10 (system menu), F11, F12 and browser/Tauri shortcuts are disabled or unused in release builds. Letter keys never trigger actions while a text/number field has focus.

**POS**
| Key | Action | Notes |
|---|---|---|
| (scan) | Add item | Scanner input detected by timing; always works unless a modal is open |
| F1 | Shortcut help overlay | |
| F2 | Attach/search customer | |
| F3 | Find item by name/code | Results list; ↑↓ Enter |
| F4 | Edit quantity of selected line | |
| F6 | Discount on selected line / bill | Opens PIN prompt only above the user's limit |
| F7 | Hold bill | Optional note |
| F8 | Recall held bill | |
| F9 | Pay (tender screen) | |
| Enter | Confirm / next | |
| Esc | Back/cancel one level | Esc on an empty cart does nothing |
| Del | Remove selected line | Reason required above a configured value |
| ↑ / ↓ | Move line selection | |
| Alt+R | Return/exchange mode | |
| Alt+V | Void/cancel bill | Permission + reason |
| Alt+N | No-sale (open drawer) | Permission + reason |
| Alt+P | Reprint last receipt | Marked duplicate |
| Alt+S | Shift menu (open/close/count) | |
| Alt+L | Lock screen | |
| Alt+B | Open Backoffice | Permission |
**Tender screen:** C cash · U UPI · D card · K customer credit (focus that tender row, then type the amount); Enter adds the tender; when the remaining amount is 0, Enter completes the sale; Esc returns to cart; `=` fills remaining amount.
**Backoffice / grids:** Ctrl+K command palette · Ctrl+N new · Ctrl+S save · Ctrl+P print · Ctrl+F filter · Alt+1…9 modules · ↑↓←→ cell · Enter edit/commit · Tab next field · Ctrl+Enter post document.

## 5. Interaction patterns

- **Approval overlay (SCR-36):** the only modal on the sale path besides tender. Shows the action, amount, reason picker, PIN field with 6-digit entry, lockout notice. Works offline (caps from TRD §10); result logged.
- **Errors:** every error states what happened, what is safe, and what to do next, with a retry. Example: "Sale S-C1-2627-000124 was **not** saved: the disk is full. Nothing was charged. [Retry] [Call manager]". Hardware failures never block the sale: "Printer offline. Bill saved. [Reprint] [Skip]".
- **Offline:** amber, not red; shows pending count and age of the oldest unsynced event. Blocked actions say why ("needs an online approval above ₹x").
- **Empty/loading:** POS never shows spinners on the checkout path. Backoffice grids use skeleton rows after 200 ms. Every empty state suggests one next action.
- **Permission denied:** show the action as unavailable with the permission name, not hidden, so staff can ask a manager.
- **Destructive actions:** reversals not deletions; confirmation names consequences.
- **Gamification (Owner/Manager only, optional, off switch):** setup-progress checklist, data-quality score (items with HSN, expiry on flagged items, counts up to date), "books closed on time" indicator. Nothing is tied to cashier speed or comparison between staff.

## 6. Screen specifications

Each spec lists regions, states (E empty, L loading, Er error, Off offline, P permission), main interactions and the PRD requirements it serves. Platform: W = Windows POS/Backoffice, A = Web Admin, M = mobile/tablet.

### SCR-05 POS (W) — POS-001…024
Layout (1366×768): top status strip (48 px). **Left 62%:** cart grid (columns: #, item name + unit, qty, price, discount, amount; selected row highlighted; weighed lines show weight and stability). **Bottom of the left pane:** scan/search input, always focused after any action, with the last scanned item shown in 28 px beneath it. **Right 38%:** customer chip; item count; subtotal; discount; tax (collapsible); round-off; **TOTAL (48 px)**; bill number; action strip showing F2 F4 F6 F7 F8 F9 labels.
States: E (empty cart: "Scan an item to begin", recent held bills count); weighing in progress (live weight with stable tick, Enter accepts); unknown barcode (inline row, not a modal: "No product for 890…. F3 search · Alt+A request quick-add"); expired batch (inline warning; Enter requires approval to override with reason; FEFO alternative offered); price changed since scan (line flagged, no interruption); credit limit hit (at tender); Er disk write failure (blocking banner, sale not saved, Retry); Off (chip only, no change to behaviour).
Touch variant (P1): item grid of favourites, on-screen numpad, 56 px targets.

### SCR-07 Tender (W) — POS-007
Modal-less panel replacing the right pane: remaining amount large; four tender rows (Cash, UPI, Card, Credit) each with amount and reference; quick cash buttons (exact, next ₹10/50/100/500 notes); change due displayed in 40 px. UPI: reference or "mark received"; card: last 4 + approval code optional. Credit: requires customer, shows balance, limit, headroom; override via SCR-36. Completion: Enter at zero remaining → saved → "Printing…" non-blocking → new bill.
States: split mismatch (Complete disabled with exact reason); payment pending (UPI line flagged "unconfirmed" until marked); Er save failure as SCR-05.

### SCR-06 Held bills (W) — POS-006
List (time, counter, cashier, items, amount, note) with search; Enter recalls; recalled bill re-validates prices and shows differences before continuing. Holds older than the shift show a badge; E "No held bills".

### SCR-08 Receipt (W) — POS-011
Preview of the CA-validated layout (58/80 mm, language per tenant); reprint labelled DUPLICATE; digital receipt (P1). States: printer offline (job queued, banner), Devanagari raster fallback.

### SCR-09 Return / refund (W) — POS-013/014
Step 1 find invoice (scan receipt barcode, invoice number, phone, date); Step 2 pick lines and quantities (shows original price, tax, batch); Step 3 reason, refund method (cash or customer credit), approval if above limit; Step 4 confirm: shows the credit note, tax reversal and stock effect in plain words; print. States: already returned quantity, return window policy, original price differs from current, no invoice (P1, approval).

### SCR-23 Cash shifts and SCR-24 Day close (W) — POS-019/020, FIN-008
Shift open: opening float count by denomination. Shift close: enter counts per denomination, expected cash (from sales/refunds/receipts/drops) vs counted, variance coloured and worded, reason required beyond tolerance, X-report/Z-report print. Day close (manager): checklist of counters (open shifts, unposted holds, pending prints, unsynced events, open variance cases), tender totals, UPI/card expected settlement, cash to bank, confirm → locks the business date. States: blocked with named blockers, reopen requires permission and reason (P1 for periods).

### SCR-14 Stocktake (W/M) — INV-008/009
Create count (scope: location/category/all, blind yes/no); count entry by scan or manual with running totals (blind hides system qty); review screen of variances with value, reason and approve/recount; posting creates adjustment (SCR-12). Mobile/tablet: camera scan, offline capable counts that merge on return. States: count during trading warning, duplicate scan prompts, items not on sheet.

### SCR-35 Variance cases (W/M) — SYN-004
Inbox of cases ranked by value/age. Case detail: product, expected vs observed, timeline of the movements and bills involved (both bills for the last-unit case), recount request button, resolution picker (adjustment, explained, supplier short, suspected theft), required note, approval for value above limit; resolved cases stay readable. Owner alert on creation (chip, mobile push in P1).

### SCR-32 Sync centre (W) — SYN-006
Shows hub/cloud status, last successful sync, pending events with age, quarantined events (with reason and owner actions), conflicts, device list with seq numbers, clock-skew warning, and an export of diagnostics. Actions: retry, view event, escalate. States: all good (calm), island mode (explains consequences), quarantined (count in red with explanation).

### SCR-04 Owner dashboard (W/A/M) — RPT-006
Top band "Today": Sales (verified), Gross profit (verified, method shown), Estimated operating profit (estimate chip, tooltip with assumptions), Cash position (counted vs expected), UPI/card pending settlement. Second band: Customer dues and supplier dues (with ageing split), Stock risks (expiry within N days value, low-stock count, open variance cases). Third: "Needs attention" list ranked by value (variance cases, shift variances, pending approvals, failed prints). Fourth: sales by hour vs same weekday average (line), top categories (bars), data-table toggle for every chart. Insight panel (P2) structure: claim, evidence, date range, metrics, limitations, suggested action. Every number has a label chip: Verified, Estimate, or Forecast; sales are never labelled profit. States: E (no sales yet today), Off (last updated time), partial data banner when sync is behind.
Mobile phone version: single column in the same priority order; tapping a figure opens its explanation.

### SCR-31 Hardware setup (W) — HW-005
Device list with status chips; per-device wizard (Scanner: scan test and prefix/suffix detection; Printer: choose transport, test print, code page/raster test, drawer pulse; Scale: port settings, live reading, stability; Display). Diagnostics log with export. Compatibility notice: "Tested devices" list; untested devices show "Not verified — test before use".

### SCR-01…03 Onboarding, login, device selection
Onboarding (guided, resumable): store profile, tax mode and GSTIN, invoice series, tenders, roles and staff, devices and hub/pairing, import data, opening balances, print test, backup setup with recovery key ceremony, go-live checklist. Login: user picker + PIN pad (keyboard and touch), lockout messaging, offline indicator, language switch. Device selection/pairing: choose counter identity, one-time pairing code, hub discovery, revocation status; a revoked or expired device shows what to do.

### Remaining screens (concise)
| ID | Screen | Platform | Key states and interactions | PRD |
|---|---|---|---|---|
| SCR-10 | Product catalogue | W/A | Grid with filters (category, brand, stock, flagged expiry), bulk edit, import; E: "Import products" | INV-001 |
| SCR-11 | Product detail | W/A | Tabs: Basics, Units & conversion, Barcodes (many), Pricing & tax (effective-dated), Stock by location/lot, History; validation of conversion factors | INV-001/002 |
| SCR-12 | Inventory | W/M | Balances by location, movements ledger, adjustments with reasons and approval | INV-003/007 |
| SCR-13 | Batch/expiry | W/M | Lots near expiry with value, actions (markdown, return to supplier, write-off) | INV-004–006 |
| SCR-15 | Transfers | W/M | Floor↔stockroom moves (P0); racks/bins (P1); inter-store (P2) | INV-012/013 |
| SCR-16 | Purchase orders | W/A | Draft→approved→partially received→closed (P1) | PUR-006/007 |
| SCR-17 | GRN | W/M | Receive against PO or direct: lines, batch/expiry, cost, free qty, damage; keyboard grid; post with Ctrl+Enter | PUR-002 |
| SCR-18 | Purchase matching | W/A | PO vs GRN vs invoice side-by-side with tolerance and variance reasons (P1) | PUR-008 |
| SCR-19 | Supplier master and ledger | W/A | Supplier details (GSTIN, terms), invoices, payments, allocation, ageing; E: "Add your first supplier" | PUR-001/003/004/014 |
| SCR-20 | Customer ledger | W/A | Entries, balance, statements | CUS-003 |
| SCR-21 | Customers and Khata | W | Customer create/edit with consent checkbox, purpose and retention shown; fast receipt entry, overdue list, limit and lock-days settings, reminders (P1); export/erase actions (P1) | CUS-001–006, CUS-008 |
| SCR-22 | Loyalty | W/A | Rules, ledger, tiers (P1/P2) | LOY-001–003 |
| SCR-25 | Expenses | W/M | Voucher entry, receipt photo (mobile), categories (P1) | FIN-010 |
| SCR-26 | Accounting | W/A | Chart of accounts, day book, ledger, trial balance; P&L/BS (P1); source-document drill-down on every line | FIN-001–008 |
| SCR-27 | GST | W/A | Rates by HSN with effective dates, profile, exports (P1), validation messages | GST-001–007 |
| SCR-28 | Reports | W/A/M | Report catalogue with labels (verified/estimate/forecast), period picker, export | RPT-001–005 |
| SCR-29 | Staff | A/W | Users, PINs, devices, session history | STF-001/005/006 |
| SCR-30 | Roles | A/W | Permission matrix with approval limits and "profit visibility" toggle | STF-001/003/007 |
| SCR-33 | Backup and restore | W | Schedule, destinations, last verified restore, restore wizard with pre-checks (integrity, ledger balance), recovery key entry | SEC-005 |
| SCR-34 | Tenant settings | A/W | Store profile, policies (costing shown read-only after go-live), rounding, series, offline-trust window, languages, data retention | various |
| SCR-36 | Manager approval overlay | W/M | As §5 | STF-002 |
| SCR-37 | Audit log | W/A | Filter by user, action, document, date; shows reason and device; read-only for Auditor and Owner; hash-chain verification status; export | STF-004 |

## 7. Accessibility and quality gates

- Target WCAG 2.2 AA. Full keyboard operation of every Windows screen, visible focus, no keyboard traps, logical tab order. Text contrast per §2.1; non-text contrast ≥ 3:1. Touch targets ≥ 44 px. Reduced-motion honoured. Screen-reader labels on web and mobile; amounts read as "rupees". Language attribute per locale.
- Automated checks planned: contrast tests on tokens in CI, an accessibility scan in Playwright (tool choice at implementation), visual-regression screenshots.
- **Usability protocol (not yet run):** ≥ 5 cashiers on pilot hardware, scripted five-item basket, timing and error counts, plus a think-aloud on returns and shift close. Owner/accountant walkthrough of the dashboard and posting drill-down.
- Pass criteria: no checkout step needs a mouse; no unrecoverable error states; every error has a next action.

## 8. Open items
- U-09 languages and U-04 hardware drive fonts, receipt layout and the hardware wizard.
- Final typeface pair and ₹ glyph check; icon set audit.
- Shortcut map review with real cashiers (current map is a proposal).
- Visual mock-ups and a clickable prototype of SCR-05, 07, 09, 24, 32, 04 are the next design deliverable after approval.
