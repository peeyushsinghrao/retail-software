#!/usr/bin/env python3
"""Foundation scorecard after F-1. Scores 1-5. Rule: 5 only when demonstrated by an executed test; a design that is not built is capped at 4
and an option judged only from reading code is marked (read). Options: A ERPNext, B Odoo primary, C custom KoshOS, D hybrid (KoshOS counter + Odoo back office)."""
OPT = ['A ERPNext', 'B Odoo', 'C Custom', 'D Hybrid']
# ---- matrix 1: the original 10 criteria and weights
M1 = [
 ('Functional coverage', 15, [4, 5, 1, 4]),
 ('Reusable code', 15, [3, 4, 3, 4]),
 ('Indian retail suitability', 15, [3, 4, 2, 4]),
 ('Financial maturity vs owner invariants', 15, [2, 3, 3, 3]),
 ('Offline and multi-counter', 10, [1, 2, 4, 4]),
 ('Hardware', 10, [2, 3, 4, 4]),
 ('UX / customisation', 5, [2, 2, 4, 3]),
 ('Cross-platform', 5, [2, 3, 4, 4]),
 ('Licensing flexibility', 5, [2, 4, 5, 4]),
 ('Long-term maintenance', 5, [3, 3, 2, 2]),
]
# ---- matrix 2: extended criteria requested after F-1
M2 = [
 ('Functional coverage', 10, [4, 5, 1, 4]),
 ('Reusable code', 10, [3, 4, 3, 4]),
 ('Indian retail workflows', 10, [3, 3, 3, 4]),
 ('GST (rates, IGST/CGST, credit notes, returns data)', 8, [3, 3, 2, 3]),
 ('Accounting and owner invariants', 12, [2, 3, 3, 3]),
 ('Offline reliability', 10, [1, 2, 4, 4]),
 ('Hardware support', 8, [2, 3, 4, 4]),
 ('UX / customisation', 4, [2, 2, 4, 3]),
 ('Cross-platform', 3, [2, 3, 4, 4]),
 ('Licensing', 5, [2, 4, 5, 4]),
 ('Multi-tenant architecture', 5, [3, 3, 4, 3]),
 ('Integration effort (5 = least)', 5, [4, 4, 3, 2]),
 ('Hosting and operations', 5, [3, 3, 3, 2]),
 ('Upgrades and long-term maintenance', 5, [3, 3, 2, 2]),
]
def total(M, w=None):
    ws = w or [x[1] for x in M]; s = sum(ws); return [round(sum(wi * m[2][i] for wi, m in zip(ws, M)) / s * 20, 1) for i in range(4)]
assert sum(x[1] for x in M1) == 100 and sum(x[1] for x in M2) == 100
def table(M):
    out = ['| Criterion | Weight | ' + ' | '.join(OPT) + ' |', '|---|---|' + '---|' * 4]
    for n, w, s in M: out.append(f'| {n} | {w} | ' + ' | '.join(map(str, s)) + ' |')
    t = total(M); out.append('| **Total (of 100)** | 100 | ' + ' | '.join(f'**{x}**' for x in t) + ' |'); return '\n'.join(out)
print('MATRIX1\n' + table(M1)); print('\nMATRIX2\n' + table(M2))
# ---- sensitivity on matrix 2 (names -> multiplier)
def scen(M, mult):
    w = [x[1] * mult.get(x[0], 1) for x in M]; return total(M, w)
S = {
 'baseline (matrix 2 weights)': {},
 'offline and hardware x2': {'Offline reliability': 2, 'Hardware support': 2},
 'accounting invariants and licensing x2': {'Accounting and owner invariants': 2, 'Licensing': 2},
 'functional coverage, reuse and integration effort x2': {'Functional coverage': 2, 'Reusable code': 2, 'Integration effort (5 = least)': 2},
 'operations (hosting, upgrades, maintenance, multi-tenant) x2': {'Hosting and operations': 2, 'Upgrades and long-term maintenance': 2, 'Multi-tenant architecture': 2},
 'equal weights': {x[0]: 100 / x[1] / len(M2) * 1 for x in M2},
}
print('\nSENSITIVITY\n| Weighting | ' + ' | '.join(OPT) + ' | Winner |\n|---|---|---|---|---|---|')
for name, m in S.items():
    t = scen(M2, m); print(f'| {name} | ' + ' | '.join(map(str, t)) + f' | {OPT[t.index(max(t))]} |')
# ---- what would change the ranking: score D and C offline = 5 if proven; B offline +1 if offline restart fixed
alt = [list(x[2]) for x in M2]
def with_changes(ch):
    M = [(n, w, list(s)) for n, w, s in M2]
    for crit, i, v in ch:
        for k, (n, w, s) in enumerate(M):
            if n == crit: s[i] = v
    return total(M)
print('\nIF-PROVEN CASES')
print('C and D offline reliability proven in a build (5, 5):', with_changes([('Offline reliability', 2, 5), ('Offline reliability', 3, 5)]))
print('D integration effort turns out 3 (thin ingest only):', with_changes([('Integration effort (5 = least)', 3, 3)]))
print('B offline restart fixed by a custom service worker (offline 3):', with_changes([('Offline reliability', 1, 3)]))
