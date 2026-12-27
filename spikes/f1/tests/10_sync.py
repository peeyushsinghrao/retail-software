exec(open('/home/user/f1-spike/tests/lib.py').read())
import copy
s1 = open_session('cfg1'); s2 = open_session('cfg2'); PO = env['pos.order']
def cnt(u): 
    o = PO.search([('uuid', '=', u)]); return len(o), o
# B1 repeated delivery of same UUID
before = onhand(P('salt')); o = ui_order(s1, [(P('salt'), 3, 0)], None)
for _ in range(3): PO.sync_from_ui([copy.deepcopy(o)])
n, rec = cnt(o['uuid'])
record('B1', 'same order UUID delivered 3 times -> one order, one picking, stock decremented once',
       'PASS' if (n == 1 and len(rec.picking_ids) == 1 and len(rec.payment_ids) == 1 and onhand(P('salt')) == before - 3) else 'FAIL',
       f'orders={n} pickings={len(rec.picking_ids)} payments={len(rec.payment_ids)} onhand {before}->{onhand(P("salt"))}')
# B2 retry after server saved but client lost response: client rebuilds payload with fresh line/payment ids
o2 = ui_order(s1, [(P('salt'), 2, 0)], None); PO.sync_from_ui([copy.deepcopy(o2)])
retry = copy.deepcopy(o2)
for l in retry['lines']: l[2]['id'] = l[2]['id'] + 1
retry['payment_ids'] = [(0, 0, dict(p[2], name=fields.Datetime.now())) for p in retry['payment_ids']]
PO.sync_from_ui([retry]); n, rec = cnt(o2['uuid'])
record('B2', 'retry after saved-but-no-response (client regenerated line/payment ids)', 'PASS' if (n == 1 and len(rec.payment_ids) == 1 and len(rec.lines) == 1) else 'FAIL', f'orders={n} payments={len(rec.payment_ids)} lines={len(rec.lines)}')
# B3 duplicate payment line on retry of a paid order
o3 = ui_order(s1, [(P('salt'), 1, 0)], None); PO.sync_from_ui([copy.deepcopy(o3)])
dup = copy.deepcopy(o3); dup['payment_ids'].append((0, 0, dict(dup['payment_ids'][0][2]))); dup['amount_paid'] *= 2
PO.sync_from_ui([dup]); n, rec = cnt(o3['uuid'])
record('B3', 'retry carrying an extra payment line for an already paid order', 'PASS' if (len(rec.payment_ids) == 1 and rec.amount_paid == rec.amount_total) else 'FAIL', f'payments={len(rec.payment_ids)} amount_paid={rec.amount_paid} total={rec.amount_total}')
# B5 two counters sell the last unit
l1 = onhand(P('last')); a = ui_order(s1, [(P('last'), 1, 0)], None); b = ui_order(s2, [(P('last'), 1, 0)], None)
PO.sync_from_ui([a]); PO.sync_from_ui([b])
na, ra = cnt(a['uuid']); nb, rb = cnt(b['uuid']); q = onhand(P('last'))
record('B5a', 'two counters both sell the last unit: both sales preserved', 'PASS' if (na == 1 and nb == 1 and ra.state == 'paid' and rb.state == 'paid') else 'FAIL', f'orderA={ra.name}/{ra.state} orderB={rb.name}/{rb.state}')
record('B5b', 'resulting negative stock is recorded', 'PASS' if q == l1 - 2 else 'FAIL', f'on hand {l1} -> {q}')
quants = env['stock.quant'].search([('product_id', '=', P('last').id), ('quantity', '<', 0)])
acts = env['mail.activity'].search_count([('res_model', '=', 'stock.quant')]) if 'mail.activity' in env else -1
record('B5c', 'negative stock raises an alert / investigation case automatically', 'FAIL' if not acts else 'INFO',
       f'negative quants={len(quants)} (visible in Inventory > Reporting); activities/alerts created on quant={acts}; no case/workflow object exists in stock or POS modules')
env.cr.commit()
