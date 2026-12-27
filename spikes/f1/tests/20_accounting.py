exec(open('/home/user/f1-spike/tests/lib.py').read())
from gen_vectors import sale as oracle
PO = env['pos.order']; s1 = open_session('cfg1')
rj = env['res.partner'].browse(FX['cust_rj']); gj = env['res.partner'].browse(FX['cust_gj'])
def c1():
    o = ui_order(s1, [(P('rice'), 1, 0), (P('biscuit'), 1, 0)], [('cash', 300.0), ('upi', 200.0), ('card', None)])
    # card amount = None -> whole total; fix: set explicitly
    tot = o['amount_total']; o = ui_order(s1, [(P('rice'), 1, 0), (P('biscuit'), 1, 0)], [('cash', 300.0), ('upi', 200.0), ('card', round(tot - 500.0, 2))])
    PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])])
    return ('PASS' if r.state == 'paid' and len(r.payment_ids) == 3 and abs(sum(r.payment_ids.mapped('amount')) - r.amount_total) < 0.005 else 'FAIL'), f'state={r.state} payments={[(p.payment_method_id.name, p.amount) for p in r.payment_ids]} total={r.amount_total}'
case('C1', 'split payment cash + UPI + card on one order', c1)
def c2():
    # tax-excluded prices (Odoo default for these taxes): mixed rates + 10% discount
    o = ui_order(s1, [(P('rice'), 2, 0), (P('oil'), 1, 10), (P('biscuit'), 3, 0), (P('salt'), 2, 0)], None); PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])])
    return ('PASS' if r.state == 'paid' else 'FAIL'), f'total={r.amount_total} tax={r.amount_tax} lines={[(l.product_id.name, l.price_subtotal, l.price_subtotal_incl) for l in r.lines]}'
case('C2a', 'discounts and mixed GST rates, tax-excluded prices: order accepted', c2)
env.cr.commit()
