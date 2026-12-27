#!/usr/bin/env python3
"""Independent oracle for kosh-core golden vectors (TRD section 3, PROPOSED rules).

Written separately from the Rust code on purpose: it uses exact Fractions, so a bug in the
integer arithmetic of either implementation shows up as a mismatch. It checks the CODE, NOT
the RULES: the rules (half away from zero, CGST gets the odd paisa, round-off modes, return
rounding policy, costing) still need CA/accountant approval -- see review/ pack questions.

Run: python3 tools/gen_vectors.py   (deterministic, seeded; regenerating must not change files)
"""
import json
import random
from fractions import Fraction as F

# ---------------------------------------------------------------- primitives


def rnd(x):
    """Round half away from zero, exact."""
    x = F(x)
    s = -1 if x < 0 else 1
    x = abs(x)
    return s * int(x + F(1, 2))


def split_half(tax):
    """Split a tax amount into (cgst, sgst); the odd paisa goes to CGST (TRD 3.2)."""
    sgst = int(F(tax, 2)) if tax >= 0 else -int(F(-tax, 2))  # truncate toward zero
    return tax - sgst, sgst


# ---------------------------------------------------------------- units


def to_base(qty_num, qty_den, factor_to_base):
    """Convert a selling-unit quantity (given as an exact fraction) to integer base units.

    Rejects quantities that are not a whole number of base units: the caller must handle it.
    """
    v = F(qty_num, qty_den) * factor_to_base
    if v.denominator != 1:
        return None
    return int(v)


# ---------------------------------------------------------------- tax and lines


def line(l):
    """One invoice line. Keys: unit_price, qty_base, factor, discount, rate_bps, inclusive,
    optional cess_bps and interstate."""
    amount = rnd(F(l["unit_price"] * l["qty_base"], l["factor"]))
    disc = l.get("discount", 0)
    assert disc >= 0, "discount is a magnitude, never signed"
    assert disc <= abs(amount), "discount exceeds the line"
    sign = -1 if amount < 0 else 1
    net = amount - disc * sign
    rate = l["rate_bps"]
    cess = l.get("cess_bps", 0)
    if l["inclusive"]:
        taxable = rnd(F(net * 10000, 10000 + rate + cess))
        tax = rnd(F(taxable * rate, 10000))
        cess_amt = net - taxable - tax
        total = net
    else:
        taxable = net
        tax = rnd(F(taxable * rate, 10000))
        cess_amt = rnd(F(taxable * cess, 10000))
        total = taxable + tax + cess_amt
    if l.get("interstate"):
        out = {"igst": tax, "cgst": 0, "sgst": 0}
    else:
        c, s = split_half(tax)
        out = {"igst": 0, "cgst": c, "sgst": s}
    return {"amount": amount, "taxable": taxable, **out, "cess": cess_amt, "total": total}


def roundoff(total, mode):
    step = {"none": 1, "rupee": 100, "fifty": 50}[mode]
    r = rnd(F(total, step)) * step
    return r, r - total


def sale(inp):
    res = [line(l) for l in inp["lines"]]
    keys = ("taxable", "cgst", "sgst", "igst", "cess", "total")
    tot = {k: sum(r[k] for r in res) for k in keys}
    rt, ro = roundoff(tot["total"], inp["round_mode"])
    return {
        "lines": res,
        "taxable": tot["taxable"],
        "cgst": tot["cgst"],
        "sgst": tot["sgst"],
        "igst": tot["igst"],
        "cess": tot["cess"],
        "total_before_round": tot["total"],
        "round_off": ro,
        "total": rt,
    }


# ---------------------------------------------------------------- returns (CA question C5)


def return_line(inp):
    """Reverse part of an original line under one of two policies.

    recompute  -- price the returned quantity afresh at the original rate (KoshOS default)
    proportional -- take the original line's own amounts pro rata, remainder to the last return
    """
    orig = inp["original"]
    o = line(orig)
    q = inp["return_qty_base"]
    assert 0 < q <= orig["qty_base"]
    if inp["policy"] == "recompute":
        # the discount belongs to the whole line: reverse only the returned share of it
        share_disc = rnd(F(orig.get("discount", 0) * q, orig["qty_base"]))
        r = line(dict(orig, qty_base=-q, discount=share_disc))
        return {k: r[k] for k in ("amount", "taxable", "cgst", "sgst", "igst", "cess", "total")}
    already = inp.get("already_returned_base", 0)
    def share(v, upto):
        return rnd(F(v * upto, orig["qty_base"]))
    out = {}
    for k in ("amount", "taxable", "cgst", "sgst", "igst", "cess", "total"):
        upto_now = share(o[k], already + q)
        upto_prev = share(o[k], already)
        out[k] = -(upto_now - upto_prev)
    return out


# ---------------------------------------------------------------- costing


def cogs(inp):
    """Cost of consuming qty_base from one lot (TRD 3.5)."""
    return {"cogs": rnd(F(inp["total_cost"] * inp["qty_base"], inp["received_qty_base"]))}


def consume_lots(inp):
    """Consume qty_base from ordered lots (already sorted FEFO or FIFO by the caller).

    lots: [{id, remaining_base, total_cost, received_qty_base}]. Allows the balance to go
    negative: the shortfall is costed at the last lot's unit cost (or 0 when no lot exists).
    """
    lots = [dict(x) for x in inp["lots"]]
    need = inp["qty_base"]
    picks = []
    total = 0
    for lot in lots:
        if need <= 0:
            break
        take = min(need, lot["remaining_base"])
        if take <= 0:
            continue
        c = rnd(F(lot["total_cost"] * take, lot["received_qty_base"]))
        picks.append({"lot": lot["id"], "qty_base": take, "cogs": c})
        total += c
        lot["remaining_base"] -= take
        need -= take
    if need > 0:
        last = lots[-1] if lots else None
        c = rnd(F(last["total_cost"] * need, last["received_qty_base"])) if last else 0
        picks.append({"lot": last["id"] if last else None, "qty_base": need, "cogs": c, "short": True})
        total += c
    return {"picks": picks, "cogs": total, "shortfall_base": max(need, 0)}


def free_qty_lot(inp):
    """Lot cost when free units are received (TRD 3.5, review pack A2)."""
    gross = inp["paid_qty"] * inp["rate"]
    disc = rnd(F(gross * inp["trade_discount_bps"], 10000))
    net = gross - disc
    recv = inp["paid_qty"] + inp["free_qty"]
    return {"gross": gross, "discount": disc, "lot_total_cost": net, "received_qty_base": recv}


# ---------------------------------------------------------------- promotions


def promotions(inp):
    """Apply promotions to a cart. Integer paise throughout, percentages in bps.

    Independently implemented; the stacking behaviour (ordered application on the running
    amount, per-line caps, exclusions) follows the approach described in OfferKit's MIT core
    (packages/core/src/discount/index.ts, redemption/stack.ts) -- no code was copied.
    """
    lines = [dict(l, discount=0) for l in inp["lines"]]
    applied = []
    skipped = []
    for promo in inp["promos"]:
        kind = promo["kind"]
        eligible = [l for l in lines if l["sku"] not in promo.get("exclude", [])]
        if promo.get("min_amount"):
            base = sum(l["unit_price"] * l["qty"] - l["discount"] for l in eligible)
            if base < promo["min_amount"]:
                skipped.append({"id": promo["id"], "reason": "min_amount"})
                continue
        if not eligible:
            skipped.append({"id": promo["id"], "reason": "no_eligible_lines"})
            continue
        if kind == "percent":
            amount = 0
            for l in eligible:
                base = l["unit_price"] * l["qty"] - l["discount"]
                d = rnd(F(base * promo["bps"], 10000))
                if promo.get("cap") is not None:
                    d = min(d, promo["cap"] - amount if promo["cap"] - amount > 0 else 0)
                l["discount"] += d
                amount += d
        elif kind == "amount":
            # spread over eligible lines by value, remainder to the largest line
            base_total = sum(l["unit_price"] * l["qty"] - l["discount"] for l in eligible)
            amount = min(promo["amount"], base_total)
            given = 0
            order = sorted(eligible, key=lambda l: -(l["unit_price"] * l["qty"] - l["discount"]))
            for l in order[1:]:
                base = l["unit_price"] * l["qty"] - l["discount"]
                d = rnd(F(amount * base, base_total)) if base_total else 0
                l["discount"] += d
                given += d
            order[0]["discount"] += amount - given
        elif kind == "bogo":
            # buy n get m free on the same sku, cheapest-unit pricing
            for l in eligible:
                if l["sku"] != promo["sku"]:
                    continue
                group = promo["buy"] + promo["get"]
                free = (l["qty"] // group) * promo["get"]
                d = free * l["unit_price"]
                l["discount"] += d
            amount = sum(l["discount"] for l in eligible)
        else:
            skipped.append({"id": promo["id"], "reason": "unknown_kind"})
            continue
        applied.append({"id": promo["id"], "amount": amount})
    for l in lines:
        base = l["unit_price"] * l["qty"]
        if l["discount"] > base:
            l["discount"] = base
    return {
        "lines": [{"sku": l["sku"], "discount": l["discount"]} for l in lines],
        "applied": applied,
        "skipped": skipped,
        "total_discount": sum(l["discount"] for l in lines),
    }


# ---------------------------------------------------------------- loyalty


def loyalty(inp):
    """Earn/redeem against expiring point lots.

    Independently implemented; the ledger shape (idempotency key, reversal links, expiring
    lots, balance_after) follows LoyaltyOS's MIT schema -- no code was copied.
    """
    lots = [dict(x) for x in inp["lots"]]  # {id, points, expires_day}
    today = inp["today"]
    live = [l for l in lots if l["expires_day"] is None or l["expires_day"] >= today]
    expired = sum(l["points"] for l in lots if l not in live)
    balance = sum(l["points"] for l in live)
    out = {"expired": expired, "opening_balance": balance, "events": []}
    for ev in inp["events"]:
        if ev["type"] == "earn":
            pts = rnd(F(ev["amount"] * inp["earn_bps"], 10000))
            live.append({"id": ev["id"], "points": pts, "expires_day": ev.get("expires_day")})
            balance += pts
            out["events"].append({"id": ev["id"], "type": "earn", "points": pts, "balance_after": balance})
        elif ev["type"] == "redeem":
            want = ev["points"]
            cap = inp.get("offline_cap")
            if ev.get("offline") and cap is not None and want > cap:
                out["events"].append({"id": ev["id"], "type": "redeem", "rejected": "offline_cap", "balance_after": balance})
                continue
            if want > balance:
                out["events"].append({"id": ev["id"], "type": "redeem", "rejected": "insufficient", "balance_after": balance})
                continue
            need = want
            live.sort(key=lambda l: (l["expires_day"] is None, l["expires_day"] or 0))
            for l in live:
                if need <= 0:
                    break
                take = min(need, l["points"])
                l["points"] -= take
                need -= take
            balance -= want
            out["events"].append({"id": ev["id"], "type": "redeem", "points": want, "balance_after": balance})
        elif ev["type"] == "reverse":
            src = next((e for e in out["events"] if e["id"] == ev["of"]), None)
            if not src or src.get("rejected"):
                out["events"].append({"id": ev["id"], "type": "reverse", "rejected": "no_source", "balance_after": balance})
                continue
            delta = -src["points"] if src["type"] == "earn" else src["points"]
            balance += delta
            live.append({"id": ev["id"], "points": delta, "expires_day": None})
            out["events"].append({"id": ev["id"], "type": "reverse", "of": ev["of"], "points": delta, "balance_after": balance})
    out["closing_balance"] = balance
    return out


# ---------------------------------------------------------------- posting


ACC = {
    "cash": "cash",
    "bank": "bank",
    "upi": "upi_clearing",
    "card": "card_clearing",
    "credit": "customer_receivable",
}


def post(inp):
    """Journal for one document. kind: cash_sale (default), credit_sale, split_sale,
    purchase, supplier_payment, customer_receipt, sales_return, stock_loss, expense, cash_diff."""
    kind = inp.get("kind", "cash_sale")
    lines = []

    def dr(a, v):
        # a negative debit is a credit: never emit a negative amount on a journal line
        if v > 0:
            lines.append({"account": a, "debit": v, "credit": 0})
        elif v < 0:
            lines.append({"account": a, "debit": 0, "credit": -v})

    def cr(a, v):
        if v > 0:
            lines.append({"account": a, "debit": 0, "credit": v})
        elif v < 0:
            lines.append({"account": a, "debit": v * -1 * -1 * -1 * -1, "credit": 0}) if False else lines.append({"account": a, "debit": -v, "credit": 0})

    if kind in ("cash_sale", "credit_sale", "split_sale"):
        s = sale(inp)
        tenders = inp.get("tenders") or [{"type": "cash", "amount": s["total"]}]
        for t in tenders:
            dr(ACC[t["type"]], t["amount"])
        cr("sales", s["taxable"])
        cr("output_cgst", s["cgst"])
        cr("output_sgst", s["sgst"])
        cr("output_igst", s["igst"])
        cr("output_cess", s["cess"])
        if s["round_off"] > 0:
            cr("round_off", s["round_off"])
        elif s["round_off"] < 0:
            dr("round_off", -s["round_off"])
        c = inp.get("cogs_total", 0)
        dr("cogs", c)
        cr("inventory", c)
        return {"sale": s, "journal": lines}
    if kind == "purchase":
        dr("inventory", inp["goods_value"])
        dr("input_cgst", inp.get("input_cgst", 0))
        dr("input_sgst", inp.get("input_sgst", 0))
        dr("input_igst", inp.get("input_igst", 0))
        cr("supplier_payable", inp["goods_value"] + inp.get("input_cgst", 0) + inp.get("input_sgst", 0) + inp.get("input_igst", 0))
    elif kind == "supplier_payment":
        dr("supplier_payable", inp["amount"] + inp.get("discount_received", 0))
        cr(ACC[inp.get("via", "cash")], inp["amount"])
        cr("discount_received", inp.get("discount_received", 0))
    elif kind == "customer_receipt":
        dr(ACC[inp.get("via", "cash")], inp["amount"])
        cr("customer_receivable", inp["amount"])
    elif kind == "sales_return":
        dr("sales_returns", inp["taxable"])
        dr("output_cgst", inp.get("cgst", 0))
        dr("output_sgst", inp.get("sgst", 0))
        dr("output_igst", inp.get("igst", 0))
        dr("inventory" if not inp.get("damaged") else "inventory_loss", inp["cogs"])
        cr(ACC[inp.get("refund_via", "cash")], inp["taxable"] + inp.get("cgst", 0) + inp.get("sgst", 0) + inp.get("igst", 0))
        cr("cogs", inp["cogs"])
    elif kind == "stock_loss":
        dr("inventory_loss", inp["amount"])
        cr("inventory", inp["amount"])
    elif kind == "expense":
        dr("operating_expense", inp["amount"])
        cr(ACC[inp.get("via", "cash")], inp["amount"])
    elif kind == "cash_diff":
        d = inp["counted"] - inp["expected"]
        if d < 0:
            dr("cash_short", -d)
            cr("cash", -d)
        else:
            dr("cash", d)
            cr("cash_over", d)
    else:
        raise ValueError(kind)
    return {"journal": lines}


# ---------------------------------------------------------------- series


def series(inp):
    """Invoice numbers for a device series (TRD 3.4). Format: <prefix>-<fy>-<seq:6>."""
    out = []
    seq = inp["next_seq"]
    for _ in range(inp["count"]):
        n = f"{inp['prefix']}-{inp['fy']}-{seq:06d}"
        out.append(n)
        seq += 1
    return {"numbers": out, "next_seq": seq, "max_len": max(len(x) for x in out)}


# ---------------------------------------------------------------- generation

def mk_line(rng, interstate=False):
    return {
        "unit_price": rng.choice([100, 199, 250, 999, 1250, 4550, 9999, 12345, 50000]),
        "qty_base": rng.choice([1, 2, 3, 7, 250, 333, 1250, 5000, -1, -3, -250]),
        "factor": rng.choice([1, 1, 1, 1000, 1000, 25000, 12]),
        "discount": 0,
        "rate_bps": rng.choice([0, 250, 500, 1200, 1800, 2800, 4000]),
        "inclusive": rng.random() < 0.5,
        "interstate": interstate,
        "cess_bps": rng.choice([0, 0, 0, 1200]),
    }


def main():
    rng = random.Random(20261227)
    cases = {k: [] for k in ("line_and_sale", "cogs", "post_cash_sale", "units", "lots", "returns", "promotions", "loyalty", "posting", "series", "free_qty")}

    edge = [
        ("half paisa up, exclusive 5%", [dict(unit_price=1010, qty_base=1, factor=1, discount=0, rate_bps=500, inclusive=False)]),
        ("inclusive 18% on 118.00", [dict(unit_price=11800, qty_base=1, factor=1, discount=0, rate_bps=1800, inclusive=True)]),
        ("inclusive odd paise 5% on 99.99", [dict(unit_price=9999, qty_base=1, factor=1, discount=0, rate_bps=500, inclusive=True)]),
        ("weighed 1.250 kg at 45.50/kg", [dict(unit_price=4550, qty_base=1250, factor=1000, discount=0, rate_bps=0, inclusive=False)]),
        ("weighed 333 g at 99.99/kg inclusive 5%", [dict(unit_price=9999, qty_base=333, factor=1000, discount=0, rate_bps=500, inclusive=True)]),
        ("return of one item reverses sale", [dict(unit_price=1010, qty_base=-1, factor=1, discount=0, rate_bps=500, inclusive=False)]),
        ("full discount", [dict(unit_price=5000, qty_base=1, factor=1, discount=5000, rate_bps=1800, inclusive=False)]),
        ("zero rate", [dict(unit_price=3333, qty_base=3, factor=1, discount=0, rate_bps=0, inclusive=True)]),
        ("interstate 18% IGST", [dict(unit_price=11800, qty_base=1, factor=1, discount=0, rate_bps=1800, inclusive=True, interstate=True)]),
        ("40% plus 12% cess, inclusive", [dict(unit_price=20000, qty_base=1, factor=1, discount=0, rate_bps=4000, inclusive=True, cess_bps=1200)]),
        ("40% plus 12% cess, exclusive", [dict(unit_price=20000, qty_base=1, factor=1, discount=0, rate_bps=4000, inclusive=False, cess_bps=1200)]),
    ]
    for mode in ("none", "rupee", "fifty"):
        for name, lines in edge:
            inp = {"round_mode": mode, "lines": lines}
            cases["line_and_sale"].append({"name": f"{name} [{mode}]", "input": inp, "expected": sale(inp)})
    for i in range(150):
        n = rng.randint(1, 6)
        inter = rng.random() < 0.2
        lines = [mk_line(rng, inter) for _ in range(n)]
        for l in lines:
            amt = rnd(F(l["unit_price"] * l["qty_base"], l["factor"]))
            if amt > 0 and rng.random() < 0.3:
                l["discount"] = rng.randint(0, amt)
        inp = {"round_mode": rng.choice(["none", "rupee", "fifty"]), "lines": lines}
        cases["line_and_sale"].append({"name": f"random sale {i}", "input": inp, "expected": sale(inp)})
        pin = dict(inp, kind="cash_sale", cogs_total=rng.randint(0, 5000))
        cases["post_cash_sale"].append({"name": f"random posting {i}", "input": pin, "expected": post(pin)})

    for i in range(80):
        inp = {
            "total_cost": rng.choice([100000, 123457, 99999, 250000]),
            "qty_base": rng.choice([1, 7, 333, 1000, -5]),
            "received_qty_base": rng.choice([1000, 25000, 12, 999]),
        }
        cases["cogs"].append({"name": f"cogs {i}", "input": inp, "expected": cogs(inp)})

    # units
    unit_cases = [
        ("1 bag of 25 kg to grams", 1, 1, 25000),
        ("0.5 kg to grams", 1, 2, 1000),
        ("one third of a kg is not whole grams", 1, 3, 1000),
        ("12 pieces", 12, 1, 1),
        ("1.25 L to ml", 5, 4, 1000),
        ("one seventh of a litre", 1, 7, 1000),
    ]
    for name, num, den, f in unit_cases:
        inp = {"qty_num": num, "qty_den": den, "factor_to_base": f}
        q = to_base(num, den, f)
        exp = {"qty_base": q} if q is not None else {"error": "bad input: quantity is not a whole number of base units"}
        cases["units"].append({"name": name, "input": inp, "expected": exp})

    # lots
    lot_sets = [
        ("FEFO two lots, exact", [{"id": "A", "remaining_base": 5, "total_cost": 50000, "received_qty_base": 10}, {"id": "B", "remaining_base": 10, "total_cost": 90000, "received_qty_base": 10}], 5),
        ("spans two lots", [{"id": "A", "remaining_base": 3, "total_cost": 50000, "received_qty_base": 10}, {"id": "B", "remaining_base": 10, "total_cost": 90000, "received_qty_base": 10}], 7),
        ("short: goes negative on last lot", [{"id": "A", "remaining_base": 2, "total_cost": 50000, "received_qty_base": 10}], 5),
        ("no lots at all", [], 3),
        ("weighed grams from a 25 kg lot", [{"id": "A", "remaining_base": 25000, "total_cost": 112500, "received_qty_base": 25000}], 1250),
    ]
    for name, lots, q in lot_sets:
        inp = {"lots": lots, "qty_base": q}
        cases["lots"].append({"name": name, "input": inp, "expected": consume_lots(inp)})

    # returns, both policies
    orig = dict(unit_price=14800, qty_base=2, factor=1, discount=600, rate_bps=500, inclusive=True)
    for pol in ("recompute", "proportional"):
        for already, q in ((0, 1), (1, 1), (0, 2)):
            inp = {"original": orig, "return_qty_base": q, "already_returned_base": already, "policy": pol}
            cases["returns"].append({"name": f"{pol}: return {q} after {already}", "input": inp, "expected": return_line(inp)})

    # promotions
    cart = [
        {"sku": "RICE", "unit_price": 52000, "qty": 2},
        {"sku": "OIL", "unit_price": 14800, "qty": 3},
        {"sku": "SALT", "unit_price": 2800, "qty": 4},
    ]
    promo_sets = [
        ("10% off everything", [{"id": "P1", "kind": "percent", "bps": 1000}]),
        ("10% capped at 50.00", [{"id": "P2", "kind": "percent", "bps": 1000, "cap": 5000}]),
        ("100.00 off the bill", [{"id": "P3", "kind": "amount", "amount": 10000}]),
        ("buy 2 get 1 salt", [{"id": "P4", "kind": "bogo", "sku": "SALT", "buy": 2, "get": 1}]),
        ("stacked percent then amount", [{"id": "P5", "kind": "percent", "bps": 500}, {"id": "P6", "kind": "amount", "amount": 5000}]),
        ("excluded sku", [{"id": "P7", "kind": "percent", "bps": 2000, "exclude": ["RICE"]}]),
        ("min amount not met", [{"id": "P8", "kind": "percent", "bps": 1000, "min_amount": 10_000_00}]),
        ("amount larger than cart", [{"id": "P9", "kind": "amount", "amount": 99_999_00}]),
    ]
    for name, promos in promo_sets:
        inp = {"lines": cart, "promos": promos}
        cases["promotions"].append({"name": name, "input": inp, "expected": promotions(inp)})

    # loyalty
    loy = [
        ("earn then redeem", {"today": 100, "earn_bps": 100, "lots": [], "events": [{"id": "e1", "type": "earn", "amount": 100000, "expires_day": 200}, {"id": "r1", "type": "redeem", "points": 500}]}),
        ("expired lot is not spendable", {"today": 100, "earn_bps": 100, "lots": [{"id": "old", "points": 900, "expires_day": 99}], "events": [{"id": "r1", "type": "redeem", "points": 100}]}),
        ("earliest expiry spent first", {"today": 10, "earn_bps": 100, "lots": [{"id": "a", "points": 300, "expires_day": 50}, {"id": "b", "points": 300, "expires_day": 20}], "events": [{"id": "r1", "type": "redeem", "points": 400}]}),
        ("offline cap blocks a large redemption", {"today": 10, "earn_bps": 100, "offline_cap": 20000, "lots": [{"id": "a", "points": 90000, "expires_day": None}], "events": [{"id": "r1", "type": "redeem", "points": 50000, "offline": True}]}),
        ("return reverses the earn", {"today": 10, "earn_bps": 100, "lots": [], "events": [{"id": "e1", "type": "earn", "amount": 50000}, {"id": "x1", "type": "reverse", "of": "e1"}]}),
    ]
    for name, inp in loy:
        cases["loyalty"].append({"name": name, "input": inp, "expected": loyalty(inp)})

    # posting matrix
    posts = [
        ("credit sale", {"kind": "credit_sale", "round_mode": "none", "lines": [dict(unit_price=52000, qty_base=1, factor=1, discount=0, rate_bps=500, inclusive=True)], "tenders": [{"type": "credit", "amount": 52000}], "cogs_total": 40000}),
        ("split cash + upi + card", {"kind": "split_sale", "round_mode": "rupee", "lines": [dict(unit_price=52000, qty_base=1, factor=1, discount=0, rate_bps=500, inclusive=True), dict(unit_price=8000, qty_base=1, factor=1, discount=0, rate_bps=1800, inclusive=True)], "tenders": [{"type": "cash", "amount": 30000}, {"type": "upi", "amount": 20000}, {"type": "card", "amount": 10000}], "cogs_total": 45000}),
        ("purchase with input GST", {"kind": "purchase", "goods_value": 570000, "input_cgst": 14250, "input_sgst": 14250}),
        ("supplier payment with cash discount", {"kind": "supplier_payment", "amount": 500000, "discount_received": 5000, "via": "bank"}),
        ("customer receipt", {"kind": "customer_receipt", "amount": 25000, "via": "cash"}),
        ("sales return, cash refund", {"kind": "sales_return", "taxable": 13810, "cgst": 345, "sgst": 345, "cogs": 10000}),
        ("damaged return goes to loss", {"kind": "sales_return", "taxable": 13810, "cgst": 345, "sgst": 345, "cogs": 10000, "damaged": True}),
        ("stock write-off", {"kind": "stock_loss", "amount": 12000}),
        ("rent paid from bank", {"kind": "expense", "amount": 1200000, "via": "bank"}),
        ("small expense paid in cash", {"kind": "expense", "amount": 35000}),
        ("cash short", {"kind": "cash_diff", "counted": 215206, "expected": 215706}),
        ("cash over", {"kind": "cash_diff", "counted": 215806, "expected": 215706}),
    ]
    for name, inp in posts:
        cases["posting"].append({"name": name, "input": inp, "expected": post(inp)})

    # series
    for name, inp in (
        ("counter 1 first bills", {"prefix": "C1", "fy": "2627", "next_seq": 1, "count": 3}),
        ("rollover to 6 digits", {"prefix": "C2", "fy": "2627", "next_seq": 999998, "count": 3}),
    ):
        cases["series"].append({"name": name, "input": inp, "expected": series(inp)})

    # free quantity
    for name, inp in (
        ("100 paid + 10 free at 5% trade discount", {"paid_qty": 100, "rate": 6000, "free_qty": 10, "trade_discount_bps": 500}),
        ("no free units", {"paid_qty": 50, "rate": 1999, "free_qty": 0, "trade_discount_bps": 0}),
    ):
        cases["free_qty"].append({"name": name, "input": inp, "expected": free_qty_lot(inp)})

    for k, v in cases.items():
        with open(f"vectors/{k}.json", "w") as f:
            json.dump({"description": "Generated by tools/gen_vectors.py (independent oracle). Do not edit by hand.", "cases": v}, f, indent=1, sort_keys=True)
            f.write("\n")
    print({k: len(v) for k, v in cases.items()}, "total", sum(len(v) for v in cases.values()))


if __name__ == "__main__":
    main()
