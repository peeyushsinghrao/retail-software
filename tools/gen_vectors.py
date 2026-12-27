#!/usr/bin/env python3
"""Independent oracle for kosh-core golden vectors (TRD section 3, PROPOSED rules).

Written separately from the Rust code on purpose: it uses exact Fractions, so a
bug in the integer arithmetic of either implementation shows up as a mismatch.
It checks the code, NOT the rules: the rules (half away from zero, CGST gets the
odd paisa, round-off modes) still need CA/accountant approval.
Run: python3 tools/gen_vectors.py   (deterministic output, seeded)
"""
import json, random, sys
from fractions import Fraction as F

def rnd(x):  # round half away from zero, exact
    x = F(x); s = -1 if x < 0 else 1; x = abs(x)
    return s * int(x + F(1, 2))

def line(l):
    amount = rnd(F(l["unit_price"] * l["qty_base"], l["factor"]))
    net = amount - l["discount"]
    assert 0 <= l["discount"] <= abs(amount) if amount >= 0 else True
    if l["inclusive"]:
        taxable = rnd(F(net * 10000, 10000 + l["rate_bps"])); tax = net - taxable; total = net
    else:
        taxable = net; tax = rnd(F(taxable * l["rate_bps"], 10000)); total = taxable + tax
    sgst = int(F(tax, 2)) if tax >= 0 else -int(F(-tax, 2))  # truncate toward zero
    cgst = tax - sgst
    return {"amount": amount, "taxable": taxable, "cgst": cgst, "sgst": sgst, "total": total}

def roundoff(total, mode):
    step = {"none": 1, "rupee": 100, "fifty": 50}[mode]
    r = rnd(F(total, step)) * step
    return r, r - total

def sale(inp):
    res = [line(l) for l in inp["lines"]]
    tot = {k: sum(r[k] for r in res) for k in ("taxable", "cgst", "sgst", "total")}
    rt, ro = roundoff(tot["total"], inp["round_mode"])
    return {"lines": res, "taxable": tot["taxable"], "cgst": tot["cgst"], "sgst": tot["sgst"],
            "total_before_round": tot["total"], "round_off": ro, "total": rt}

def cogs(inp):
    return {"cogs": rnd(F(inp["total_cost"] * inp["qty_base"], inp["received_qty_base"]))}

def post(inp):
    s = sale(inp); c = inp["cogs_total"]; L = []
    def dr(a, v):
        if v: L.append({"account": a, "debit": v, "credit": 0})
    def cr(a, v):
        if v: L.append({"account": a, "debit": 0, "credit": v})
    dr("cash", s["total"]); cr("sales", s["taxable"]); cr("output_cgst", s["cgst"]); cr("output_sgst", s["sgst"])
    if s["round_off"] > 0: cr("round_off", s["round_off"])
    elif s["round_off"] < 0: dr("round_off", -s["round_off"])
    dr("cogs", c); cr("inventory", c)
    return {"sale": s, "journal": L}

def mk_line(rng):
    return {"unit_price": rng.choice([100, 199, 250, 999, 1250, 4550, 9999, 12345, 50000]),
            "qty_base": rng.choice([1, 2, 3, 7, 250, 333, 1250, 5000, -1, -3, -250]),
            "factor": rng.choice([1, 1, 1, 1000, 1000, 25000, 12]),
            "discount": 0, "rate_bps": rng.choice([0, 250, 500, 1200, 1800, 2800, 4000]),
            "inclusive": rng.random() < 0.5}

def fix_discount(l):
    amt = rnd(F(l["unit_price"] * l["qty_base"], l["factor"]))
    if amt > 0 and random.random() < 0.3: l["discount"] = random.randint(0, amt)
    return l

def main():
    rng = random.Random(20261227); random.seed(20261227)
    cases = {"line_and_sale": [], "cogs": [], "post_cash_sale": []}
    # hand-picked edge cases
    edge = [
      ("half paisa up, exclusive 5%", [dict(unit_price=1010, qty_base=1, factor=1, discount=0, rate_bps=500, inclusive=False)]),
      ("inclusive 18% on 118.00", [dict(unit_price=11800, qty_base=1, factor=1, discount=0, rate_bps=1800, inclusive=True)]),
      ("inclusive odd paise 5% on 99.99", [dict(unit_price=9999, qty_base=1, factor=1, discount=0, rate_bps=500, inclusive=True)]),
      ("weighed 1.250 kg at 45.50/kg", [dict(unit_price=4550, qty_base=1250, factor=1000, discount=0, rate_bps=0, inclusive=False)]),
      ("weighed 333 g at 99.99/kg inclusive 5%", [dict(unit_price=9999, qty_base=333, factor=1000, discount=0, rate_bps=500, inclusive=True)]),
      ("return of one item reverses sale", [dict(unit_price=1010, qty_base=-1, factor=1, discount=0, rate_bps=500, inclusive=False)]),
      ("full discount", [dict(unit_price=5000, qty_base=1, factor=1, discount=5000, rate_bps=1800, inclusive=False)]),
      ("zero rate", [dict(unit_price=3333, qty_base=3, factor=1, discount=0, rate_bps=0, inclusive=True)]),
    ]
    for mode in ("none", "rupee", "fifty"):
        for name, lines in edge:
            inp = {"round_mode": mode, "lines": lines}
            cases["line_and_sale"].append({"name": f"{name} [{mode}]", "input": inp, "expected": sale(inp)})
    for i in range(120):
        n = rng.randint(1, 6); lines = [fix_discount(mk_line(rng)) for _ in range(n)]
        # keep discounts valid only for positive amounts
        for l in lines:
            if rnd(F(l["unit_price"] * l["qty_base"], l["factor"])) <= 0: l["discount"] = 0
        inp = {"round_mode": rng.choice(["none", "rupee", "fifty"]), "lines": lines}
        cases["line_and_sale"].append({"name": f"random sale {i}", "input": inp, "expected": sale(inp)})
        c = rng.randint(0, 5000)
        pin = dict(inp, cogs_total=c)
        cases["post_cash_sale"].append({"name": f"random posting {i}", "input": pin, "expected": post(pin)})
    for i in range(80):
        inp = {"total_cost": rng.choice([100000, 123457, 99999, 250000]), "qty_base": rng.choice([1, 7, 333, 1000, -5]),
               "received_qty_base": rng.choice([1000, 25000, 12, 999])}
        cases["cogs"].append({"name": f"cogs {i}", "input": inp, "expected": cogs(inp)})
    for k, v in cases.items():
        with open(f"vectors/{k}.json", "w") as f:
            json.dump({"description": "Generated by tools/gen_vectors.py (independent oracle). Do not edit by hand.", "cases": v}, f, indent=1, sort_keys=True); f.write("\n")
    print({k: len(v) for k, v in cases.items()})
if __name__ == "__main__":
    main()
