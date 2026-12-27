#!/usr/bin/env python3
"""Generates design/mockups/*.html (WP0.7). All figures are SAMPLE data; money comes from the oracle in gen_vectors.py
so totals follow the proposed rounding/tax rules. Run build_tokens.py first. Not production code."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from gen_vectors import sale
out = pathlib.Path(__file__).resolve().parent.parent / "design/mockups"

def inr(p):
    neg = p < 0; a = abs(p); r, q = divmod(a, 100); s = str(r)
    if len(s) > 3:
        h, t = s[:-3], s[-3:]; parts = []
        while h: parts.insert(0, h[-2:]); h = h[:-2]
        s = ",".join(parts) + "," + t
    return ("-" if neg else "") + "\u20b9\u202f" + s + "." + f"{q:02d}"

ITEMS = [  # name, hindi, qty text, qty_base, factor, unit_price, discount, rate_bps
 ("Basmati Rice 5 kg", "बासमती चावल", "1", 1, 1, 52000, 0, 500),
 ("Sunflower Oil 1 L", "सूरजमुखी तेल", "2", 2, 1, 14800, 600, 500),
 ("Tur Dal (loose)", "तुअर दाल", "1.250 kg", 1250, 1000, 14200, 0, 0),
 ("Biscuits 800 g", "बिस्कुट", "1", 1, 1, 8000, 0, 1800),
 ("Butter 500 g", "मक्खन", "1", 1, 1, 28500, 0, 500),
 ("Iodised Salt 1 kg", "नमक", "2", 2, 1, 2800, 0, 0),
]
S = sale({"round_mode": "rupee", "lines": [dict(unit_price=i[5], qty_base=i[3], factor=i[4], discount=i[6], rate_bps=i[7], inclusive=True) for i in ITEMS]})
TOTAL = S["total"]

HEAD = """<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title><link rel="stylesheet" href="tokens.css"><link rel="stylesheet" href="app.css">
<script>const t=new URLSearchParams(location.search).get('theme');if(t)document.documentElement.dataset.theme=t;</script></head><body class="{cls}">"""
def page(name, title, body, cls=""):
    (out / name).write_text(HEAD.format(title=title, cls=cls) + body + "</body></html>")

def strip(extra="", shift="Shift open 3 h 12 min"):
    return f"""<header class="strip"><div class="who"><b>Sample Mart</b><span>Counter 1</span><span>Cashier: Ramesh</span><span>{shift}</span></div>
<div class="chips"><span class="chip ok">Online, synced</span><span class="chip ok">Printer ready</span><span class="chip ok">Scale 0.000 kg stable</span>{extra}</div></header>"""

def keys(*pairs):
    return "".join(f'<span class="keyhint"><kbd>{k}</kbd>{v}</span>' for k, v in pairs)

# ---------- SCR-05 POS ----------
rows = ""
for n, (it, r) in enumerate(zip(ITEMS, S["lines"]), 1):
    sel = ' class="sel"' if n == 3 else ""
    disc = inr(-it[6]) if it[6] else ""
    rows += f"""<tr{sel}><td class="n">{n}</td><td><div class="nm">{it[0]}</div><div class="hi" lang="hi">{it[1]}</div></td>
<td class="num">{it[2]}</td><td class="num">{inr(it[5])}</td><td class="num dsc">{disc}</td><td class="num amt">{inr(r["total"])}</td></tr>"""
pos = strip('<span class="chip warn">2 bills on hold</span>') + f"""
<main class="pos"><section class="tape">
<table class="cart"><thead><tr><th>#</th><th>Item</th><th class="num">Qty</th><th class="num">Rate</th><th class="num">Discount</th><th class="num">Amount</th></tr></thead><tbody>{rows}</tbody></table>
<div class="note warn" role="status"><b>Biscuits 800 g:</b> batch B2412 expires in 6 days. FEFO batch selected.</div>
<div class="scan"><label for="s">Scan or type item code</label><input id="s" placeholder="Scan an item" autofocus>
<div class="last"><b>Last scanned</b> Iodised Salt 1 kg, {inr(2800)} each</div></div></section>
<aside class="sum"><div class="cust"><span>Customer</span><b>Walk-in</b><kbd>F2</kbd></div>
<dl class="lines"><div><dt>Items</dt><dd>{len(ITEMS)} lines, 8 units</dd></div><div><dt>Discount</dt><dd>{inr(-sum(i[6] for i in ITEMS))}</dd></div>
<div><dt>GST included</dt><dd>{inr(S["cgst"]+S["sgst"])}</dd></div><div><dt>Round off</dt><dd>{inr(S["round_off"])}</dd></div></dl>
<div class="total"><span>To pay</span><b>{inr(TOTAL)}</b></div>
<button class="pay"><kbd>F9</kbd> Pay</button>
<div class="keys">{keys(("F2","Customer"),("F3","Find item"),("F4","Quantity"),("F6","Discount"),("F7","Hold"),("F8","Recall"))}</div>
<p class="bill">Bill C1-2627-000124</p></aside></main>"""
page("pos.html", "KoshOS mock-up: POS (SCR-05)", pos, "w1366")

# ---------- SCR-07 Tender ----------
cash = 50000; upi = TOTAL - cash
tender = strip() + f"""<main class="pos"><section class="tape dim"><table class="cart"><tbody>
<tr><td>Bill C1-2627-000124</td><td class="num">{len(ITEMS)} lines</td><td class="num amt">{inr(TOTAL)}</td></tr></tbody></table></section>
<aside class="sum tend"><div class="total"><span>Remaining</span><b>{inr(0)}</b></div>
<ul class="tl"><li class="on"><span><kbd>C</kbd> Cash</span><b>{inr(cash)}</b></li><li class="on"><span><kbd>U</kbd> UPI</span><b>{inr(upi)}</b><em class="chip warn">Not confirmed</em></li>
<li><span><kbd>D</kbd> Card</span><b>{inr(0)}</b></li><li><span><kbd>K</kbd> Customer credit</span><b>{inr(0)}</b></li></ul>
<div class="quick"><button>Exact</button><button>{inr(50000)}</button><button>{inr(100000)}</button><button>{inr(200000)}</button></div>
<dl class="lines"><div><dt>Change due</dt><dd>{inr(0)}</dd></div></dl>
<button class="pay"><kbd>Enter</kbd> Complete sale</button>
<p class="hint">UPI stays listed at shift close until you mark it received or failed.</p></aside></main>"""
page("tender.html", "KoshOS mock-up: Tender (SCR-07)", tender, "w1366")

# ---------- SCR-09 Return ----------
ret = strip() + f"""<main class="wide"><h1>Return or exchange</h1><p class="sub">Find the bill, choose what is coming back, then choose how to refund.</p>
<ol class="steps"><li class="done">Find bill</li><li class="cur">Choose items</li><li>Refund</li><li>Confirm</li></ol>
<div class="card-less"><p class="meta"><b>Bill C1-2627-000118</b> on 27 Dec 2026, 11:42, paid by cash</p>
<table class="cart"><thead><tr><th></th><th>Item</th><th class="num">Sold</th><th class="num">Returned before</th><th class="num">Return now</th><th class="num">Refund</th></tr></thead><tbody>
<tr class="sel"><td><input type="checkbox" checked aria-label="Select"></td><td><div class="nm">Sunflower Oil 1 L</div><div class="hi">Batch B2409, price {inr(14800)}, tax as billed</div></td><td class="num">2</td><td class="num">0</td><td class="num">1</td><td class="num amt">{inr(14800-300)}</td></tr>
<tr><td><input type="checkbox" aria-label="Select"></td><td><div class="nm">Biscuits 800 g</div><div class="hi">Batch B2412</div></td><td class="num">1</td><td class="num">0</td><td class="num">0</td><td class="num">{inr(0)}</td></tr></tbody></table>
<div class="note info"><b>What will happen:</b> stock goes back to batch B2409, the tax on this item is reversed at the rate on the original bill, and a credit note is printed. No manager approval is needed under {inr(50000)}.</div>
<div class="actions"><button class="ghost"><kbd>Esc</kbd> Back</button><button class="pay narrow"><kbd>Enter</kbd> Continue to refund</button></div></div></main>"""
page("return.html", "KoshOS mock-up: Return (SCR-09)", ret, "w1366")

# ---------- SCR-24 Day close ----------
den = [(2000, 3), (500, 18), (200, 12), (100, 40), (50, 22), (20, 30), (10, 25)]
counted = sum(d * c for d, c in den) * 100; expected = counted + 4000
drows = "".join(f'<tr><td class="num">{inr(d*100)}</td><td class="num"><input value="{c}" aria-label="Count of {d} notes"></td><td class="num">{inr(d*c*100)}</td></tr>' for d, c in den)
close = strip(shift="Shift closed at 18:05") + f"""<main class="two"><section><h1>Close the day</h1><p class="sub">27 Dec 2026, Counter 1. Count the drawer, then clear the checks on the right.</p>
<table class="cart den"><thead><tr><th class="num">Note</th><th class="num">Count</th><th class="num">Value</th></tr></thead><tbody>{drows}</tbody>
<tfoot><tr><td></td><td class="num">Counted</td><td class="num amt">{inr(counted)}</td></tr><tr><td></td><td class="num">Expected</td><td class="num">{inr(expected)}</td></tr>
<tr class="var"><td></td><td class="num">Short by</td><td class="num amt">{inr(counted-expected)}</td></tr></tfoot></table>
<label class="reason">Reason for the difference (needed above {inr(1000)})<input placeholder="For example: change given for a damaged note"></label></section>
<section><h2>Checks before closing</h2><ul class="checks">
<li class="ok"><b>Shifts</b>All shifts are closed.</li><li class="ok"><b>Held bills</b>None left.</li>
<li class="bad"><b>UPI not confirmed</b>1 payment of {inr(upi)} is still unconfirmed. Mark it received or failed.</li>
<li class="ok"><b>Printing</b>No receipts waiting.</li><li class="warn"><b>Sync</b>3 events not yet sent to the cloud. Closing is allowed; they will send when online.</li></ul>
<button class="pay" disabled>Close the day</button><p class="hint">Blocked: clear the UPI check first. Closing locks today's date for editing.</p></section></main>"""
page("dayclose.html", "KoshOS mock-up: Day close (SCR-24)", close, "w1366")

# ---------- SCR-32 Sync centre ----------
ev = [("sale.completed", "C1-2627-000124", "2 min", "Waiting"), ("sale.completed", "C1-2627-000123", "6 min", "Waiting"), ("stock.adjusted", "ADJ-000031", "9 min", "Waiting")]
er = "".join(f'<tr><td>{a}</td><td>{b}</td><td class="num">{c}</td><td>{d}</td></tr>' for a, b, c, d in ev)
sync = strip('<span class="chip warn">Offline for 9 min</span>') + f"""<main class="wide"><h1>Sync</h1>
<div class="state warn"><b>Working offline.</b> Billing, printing and stock keep working. 3 changes are waiting and send automatically when the internet returns. The oldest is 9 minutes old.</div>
<h2>Waiting to send</h2><table class="cart"><thead><tr><th>Change</th><th>Document</th><th class="num">Age</th><th>Status</th></tr></thead><tbody>{er}</tbody></table>
<h2>Needs your decision</h2><div class="note bad"><b>1 change was held back.</b> Sale C1-2627-000097 did not match its totals when the server checked it. Nothing was lost or applied. <button class="ghost sm">Review</button></div>
<h2>Devices</h2><table class="cart"><thead><tr><th>Device</th><th>Last contact</th><th class="num">Changes sent</th><th>State</th></tr></thead><tbody>
<tr><td>Counter 1 (this PC)</td><td>9 min ago</td><td class="num">1,284</td><td><span class="chip warn">Offline</span></td></tr>
<tr><td>Owner phone (browser)</td><td>2 min ago</td><td class="num">0</td><td><span class="chip ok">Online</span></td></tr></tbody></table></main>"""
page("sync.html", "KoshOS mock-up: Sync centre (SCR-32)", sync, "w1366")

# ---------- SCR-04 Dashboard ----------
pts = [3, 5, 9, 14, 11, 8, 12, 18, 22, 16, 10, 6]
W, H = 560, 150; mx = max(pts)
poly = " ".join(f"{20+i*(W-40)/(len(pts)-1):.0f},{H-20-(v/mx)*(H-40):.0f}" for i, v in enumerate(pts))
dash = f"""<header class="strip"><div class="who"><b>Sample Mart</b><span>Owner view</span><span>Updated 2 min ago</span></div><div class="chips"><span class="chip ok">All counters synced</span></div></header>
<main class="dash"><section class="ledger"><h1>Today's books</h1>
<table class="cart"><tbody>
<tr><td>Sales before GST</td><td class="num amt">{inr(3900000)}</td><td><span class="chip ok">Verified</span></td></tr>
<tr><td>Returns and cancelled bills</td><td class="num">{inr(-170000)}</td><td><span class="chip ok">Verified</span></td></tr>
<tr class="rule"><td>Net sales before GST</td><td class="num amt">{inr(3730000)}</td><td></td></tr>
<tr><td>Cost of goods sold (batch cost at time of sale)</td><td class="num">{inr(-3000000)}</td><td><span class="chip ok">Verified</span></td></tr>
<tr class="rule"><td>Gross profit</td><td class="num amt">{inr(730000)}</td><td><span class="chip ok">Verified</span></td></tr>
<tr><td>Estimated operating profit</td><td class="num">{inr(410000)}</td><td><span class="chip info">Estimate</span></td></tr>
<tr class="memo"><td>GST collected today (owed to the government, not income)</td><td class="num">{inr(186500)}</td><td><span class="chip ok">Verified</span></td></tr></tbody></table>
<p class="hint">Sales are not profit. Estimates use last month's average running costs and are shown separately.</p></section>
<section class="attn"><h2>Needs attention</h2><ol class="rank">
<li><span class="chip bad">Stock</span><div><b>Sunflower Oil 1 L is at -1</b>Two sales after the last count. Count the shelf and the store room.</div><button class="ghost sm">Investigate</button></li>
<li><span class="chip bad">Cash</span><div><b>Yesterday's drawer was short by {inr(4000)}</b>Reason is not recorded yet.</div><button class="ghost sm">Add reason</button></li>
<li><span class="chip warn">Expiry</span><div><b>{inr(1860000)} of stock expires in 14 days</b>26 batches. Biscuits 800 g is the largest.</div><button class="ghost sm">View batches</button></li>
<li><span class="chip warn">Money owed</span><div><b>Customers owe {inr(7420000)}; you owe suppliers {inr(11890000)}</b>4 customers are past their lock days.</div><button class="ghost sm">View dues</button></li></ol></section>
<section class="chart"><h2>Sales by hour, today and a typical Saturday</h2>
<p class="legend"><span><i></i>Today</span><span><i class="d"></i>Usual Saturday</span></p>
<svg viewBox="0 0 {W} {H}" role="img" aria-label="Line chart of sales by hour. Peak at 5 pm."><line x1="20" y1="{H-20}" x2="{W-20}" y2="{H-20}" stroke="var(--border)"/>
<polyline points="{poly}" fill="none" stroke="var(--brand)" stroke-width="2.5"/>
<polyline points="{' '.join(f'{20+i*(W-40)/(len(pts)-1):.0f},{H-20-(max(v-3,1)/mx)*(H-40):.0f}' for i,v in enumerate(pts))}" fill="none" stroke="var(--muted)" stroke-width="1.5" stroke-dasharray="4 4"/>
</svg>
<button class="ghost sm">Show as table</button></section></main>"""
page("dashboard.html", "KoshOS mock-up: Owner dashboard (SCR-04)", dash, "w1440")
print("TOTAL", inr(TOTAL), "round_off", S["round_off"], "gst", S["cgst"]+S["sgst"])
