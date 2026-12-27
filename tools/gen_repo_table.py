#!/usr/bin/env python3
"""Builds the repository inventory/licence table (markdown) from reference-repos/_meta. Decisions are curated below."""
import json, glob, csv, sys
meta = {r["key"]: r for r in (json.load(open(f)) for f in glob.glob("reference-repos/_meta/*.json"))}
gh = {}
for row in csv.reader(open("reference-repos/_meta/github_meta.tsv"), delimiter="\t"):
    if len(row) >= 6: gh[row[0].lower()] = row
# key: (licence as verified by reading files, depth, decision)
D = {
"frappe/erpnext": ("GPL-3.0", "L3", "Foundation candidate A (not selected, not executed); reference only: GPL, no code reuse into proprietary components"),
"odoo/odoo": ("LGPL-3.0 (core and checked addons: point_of_sale, l10n_in, l10n_in_pos, loyalty, pos_loyalty, iot_drivers)", "L3", "Under evaluation: F-1 spike run on 19.0 (research.md Part C); not selected as foundation; open question is whether it can act as back office behind a native counter"),
"opensourcepos/opensourcepos": ("MIT + extra terms: no copyright claim; OSPOS footer must stay visible on every page", "L2", "Reference only: footer clause is incompatible with KoshOS branding"),
"apache/ofbiz-framework": ("Apache-2.0", "L1", "Reference only: Java framework, low fit for this stack"),
"ucraft-com/pos-awesome": ("GPL-3.0", "L2", "Reference only: copyleft, last push 2024-08, no offline layer found"),
"musab1khan/klik_pos": ("AGPL-3.0", "L2", "Reference only: network copyleft"),
"u-gaurav187/dukaansaathi": ("No licence file", "L2", "No reuse: rights not granted"),
"pandutpuu/kiranatrack": ("No licence file", "L2", "No reuse: rights not granted"),
"akshit1018/s.retailbuddy": ("MIT", "L2", "Reference: small (1 star); offline-queue idea only"),
"apoorvanand/openloyalty": ("Custom 'Open Loyalty Licence based on MIT': free only non-commercial or up to 200 customers", "L2", "Rejected: commercial limit; last code 2019"),
"jvillatox/loyaltyos": ("MIT", "L3", "Selected (P1): adapt points ledger model (idempotency keys, reversal links, expiring point lots, tiers, approvals)"),
"binkowskidawid/pointflow": ("MIT", "L2", "Reference: event contracts; only 4 test files"),
"squeakycheese75/open-incentives": ("MIT", "L2", "Reference: Go rule-evaluation design"),
"offerkit/offerkit": ("MIT", "L3", "Selected (P1): adapt promotion/discount stacking (integer minor units, bps, half-away rounding)"),
"automerge/automerge": ("MIT", "L1", "Rejected for sales/stock/ledger: CRDT merge does not preserve accounting semantics"),
"yjs/yjs": ("MIT", "L1", "Rejected for sales/stock/ledger (same reason)"),
"apache/pouchdb": ("Apache-2.0", "L1", "Rejected: CouchDB document-revision model, needs CouchDB server"),
"neondatabase/electric": ("Apache-2.0", "L2", "Not selected: read-path only by its own README; writes remain ours"),
"serialport/node-serialport": ("MIT", "L1", "Not selected: Node; Rust stack uses serialport-rs"),
"serialport/serialport-rs": ("MPL-2.0", "L2", "Selected: direct dependency (scales, serial scanners)"),
"metafloor/bwip-js": ("MIT (bundled Inconsolata font: OFL; canvas-toblob/FileSaver: MIT)", "L2", "Selected (P1): barcode/label image generation in UI and PDFs"),
"zxing-js/library": ("Apache-2.0", "L1", "Rejected: README says maintenance mode only"),
"zxing/zxing": ("Apache-2.0", "L1", "Rejected: README says maintenance mode only"),
"zxing-cpp/zxing-cpp": ("Apache-2.0", "L2", "Selected (P1): camera scanning on mobile/tablet; wrappers incl. android, ios, rust, wasm"),
"tesseract-ocr/tesseract": ("Apache-2.0", "L1", "Fallback OCR engine (P2)"),
"docling-project/docling": ("MIT (code); model licences not yet checked)", "L2", "Selected (P2): supplier-invoice PDF/table extraction as separate service, human verification before posting"),
"paddlepaddle/paddleocr": ("Apache-2.0 (code); model licences not yet checked", "L1", "Alternative (P2) for scanned images"),
"tanstack/table": ("MIT", "L1", "Selected: direct dependency for large grids"),
"recharts/recharts": ("MIT", "L1", "Selected: direct dependency for owner charts"),
"metabase/metabase": ("AGPL-3.0 outside enterprise/; Metabase Commercial Licence inside enterprise/ and for embedding", "L2", "Not selected for P0/P1. Embedding is possible by three routes (AGPL open source, embedding licence, commercial licence), each with conditions; see B2"),
"apache/superset": ("Apache-2.0", "L1", "Deferred (P2): optional separate BI service"),
"lucide-icons/lucide": ("ISC (repo also has brand-logo statement)", "L1", "Selected: direct dependency"),
"motiondivision/motion": ("MIT", "L1", "Selected: owner/manager UI only"),
"tailwindlabs/tailwindcss": ("MIT", "L1", "Selected: direct dependency"),
"microsoft/playwright": ("Apache-2.0", "L1", "Selected: dev/test dependency"),
"valkey-io/valkey": ("BSD-3-Clause", "L1", "Deferred: only if a cache/queue is proven necessary (Redis 8+ licence avoided)"),
"flutter/flutter": ("BSD-3-Clause", "L1", "Selected (P1): owner mobile app"),
"tauri-apps/tauri": ("Apache-2.0 OR MIT", "L1", "Selected: counter desktop shell (Windows spike pending)"),
"colinhacks/zod": ("MIT", "L1", "Selected: TS validation"),
"frappe/erpnext_gst_compliance": ("GPL-3.0 (license.txt); GitHub: archived", "L1", "Rejected: archived 2022; historical reference only"),
"oca/l10n-india": ("AGPL-3.0", "L2", "Not usable: no modules on branches 14.0-19.0 (scaffolding only)"),
"suryaprakash-sp/mybillbook_scrape": ("No licence file", "L3", "No reuse: a client for myBillBook's private web API that exports a logged-in user's own inventory; not myBillBook source"),
"inventree/inventree": ("MIT", "L2", "Reference: stock traceability (StockItem, tracking history, batch, expiry)"),
"openboxes/openboxes": ("EPL-1.0", "L2", "Reference only (weak copyleft; Grails/Java)"),
"oca/stock-logistics-warehouse": ("AGPL-3.0", "L1", "Only relevant if Odoo is adopted; per-module licence check needed then"),
"oca/stock-logistics-barcode": ("AGPL-3.0", "L1", "Same as above"),
"oca/stock-logistics-interfaces": ("AGPL-3.0", "L1", "Same as above"),
"oca/stock-logistics-orderpoint": ("AGPL-3.0", "L1", "Same as above"),
"powersync-ja/powersync-service": ("Apache-2.0 (root, libs, modules, packages checked)", "L2", "Selected (P4/P7): sync service for owner devices; counter keeps its own event outbox in P0"),
"powersync-ja/powersync.dart": ("Apache-2.0 per package (no root licence file)", "L2", "Selected (P7): Flutter owner app sync"),
"powersync-ja/powersync-js": ("Apache-2.0", "L2", "Selected (P4): web owner view; Tauri plugin is alpha (0.0.7), not for the counter"),
"powersync-community/powersync-pos-demo": ("CC0-1.0", "L1", "Reference"),
"saleor/saleor": ("BSD-3-Clause", "L1", "Deferred (P2): online commerce"),
"saleor/saleor-dashboard": ("BSD-3-Clause", "L1", "Deferred (P2)"),
"shadcn-ui/ui": ("MIT", "L1", "Selected: copy-in component source, restyled to KoshOS tokens"),
"radix-ui/primitives": ("MIT", "L1", "Selected: accessible primitives under shadcn components"),
"fastify/fastify": ("MIT", "L1", "Selected if a custom gateway is kept (D-06/D-15)"),
"drizzle-team/drizzle-orm": ("Apache-2.0", "L1", "Candidate (D-06 spike)"),
"python-escpos/python-escpos": ("MIT", "L1", "Reference only (Python)"),
"resilient-tech/india-compliance": ("GPL-3.0", "L2", "Reference only: active ERPNext GST/e-invoice app; GPL"),
"fabienbellanger/escpos-rs": ("MIT", "L3", "Candidate dependency: USB/serial/Windows usbprint drivers (S-05)"),
"luis3132/tauri-plugin-thermal-printer": ("MIT", "L3", "Candidate dependency: Windows spooler printing, queue, raster (S-05)"),
"garletz/escpos-virtual-printer-emulator": ("MIT", "L1", "Dev tool candidate for printer tests"),
"freeopensourcepos/flocafe": ("MIT", "L3", "Reference/adapt: offline-first rules, data-only tax packs, rounding policies"),
}
rows = []
for k, r in sorted(meta.items(), key=lambda x: x[0].lower()):
    full = r["url"].split("github.com/")[1]; g = gh.get(full.lower(), [])
    lic, depth, dec = D.get(full.lower(), ("?", "?", "UNREVIEWED"))
    arch = g[1] if len(g) > 1 else "?"
    rows.append(f"| [{full}]({r['url']}) | {r.get('default_branch','-')} | `{(r.get('head_sha') or '-')[:12]}` | {(r.get('last_commit') or '')[:10]} | {'**yes**' if arch=='true' else 'no'} | {lic} | {depth} | {dec} |")
missing = [k for k in (x.split('github.com/')[1].lower() for x in (m['url'] for m in meta.values())) if k not in D]
if missing: print("UNMAPPED:", missing, file=sys.stderr)
print("| Repository | Branch | Commit inspected | Last commit | Archived | Licence (as read) | Depth | Decision |\n|---|---|---|---|---|---|---|---|")
print("\n".join(rows))
