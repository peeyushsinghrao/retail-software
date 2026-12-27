#!/usr/bin/env python3
"""Backdated-purchase scenario under three valuation behaviours. CLEAN-ROOM MODEL: written from what the ERPNext source was READ to do
(erpnext/stock/valuation.py FIFOValuation; erpnext/accounts/utils.py repost_gle_for_stock_vouchers deleting and recreating GL entries).
ERPNext was NOT executed. The Odoo column is the observed result of spikes/f1/tests/53_backdate_min.py on Odoo 19.0 @ 8cbf39884b28.
Scenario: Day 8 buy 10 @ 100. Day 10 sell 5. Day 12 enter a purchase of 10 @ 80 dated Day 5 (earlier than the first receipt, so FIFO-by-date now puts it first)."""
def fifo_by_date(receipts, sale_qty):
    """receipts: list of (date, qty, rate). Consume sale_qty oldest-date first. Returns (cogs, remaining_value)."""
    lots = sorted([list(r) for r in receipts], key=lambda r: r[0]); cogs = 0; q = sale_qty
    for lot in lots:
        take = min(q, lot[1]); cogs += take * lot[2]; lot[1] -= take; q -= take
    return cogs, sum(l[1] * l[2] for l in lots)
before = [(8, 10, 100)]; after = before + [(5, 10, 80)]
cogs0, rem0 = fifo_by_date(before, 5)
cogs1, rem1 = fifo_by_date(after, 5)
rows = []
# ERPNext (as read): later vouchers are reposted, so history is recomputed in place
rows.append(("ERPNext (model of code as read)", cogs1, rem1, "sale COGS posted 500 -> deleted and recreated as 400", "inventory ledger = " + str(1000 + 800 - cogs1) + " = valuation"))
# Odoo 19 (observed)
rows.append(("Odoo 19.0 (observed)", 500, 1400, "sale COGS stays 500; remaining stock re-valued to 1400", "inventory ledger = 1300 (gap -100, no entry)"))
# KoshOS design (TRD 3.5): lot chosen at sale time, never re-sequenced
rows.append(("KoshOS design (TRD 3.5)", 500, 1300, "sale COGS stays 500; remaining = 5@100 + 10@80", "inventory ledger = 1300 (no gap)"))
print(f"Before backdating: sale COGS {cogs0}, remaining stock {rem0}\n")
print(f"{'Behaviour':34s} {'Sale COGS':>9s} {'Remaining':>9s}  History / ledger")
for n, c, r, h, l in rows: print(f"{n:34s} {c:9d} {r:9d}  {h}; {l}")
