import json, uuid as _uuid, datetime
from odoo import fields
env = env(user=env.ref('base.user_admin'))
env.user.group_ids |= env.ref('point_of_sale.group_pos_manager') | env.ref('stock.group_stock_manager') | env.ref('purchase.group_purchase_manager') | env.ref('account.group_account_manager') if 'group_ids' in env.user._fields else env.ref('point_of_sale.group_pos_manager')
FX = json.load(open('/home/user/f1-spike/tests/fixtures.json'))
import os
RESULTS = os.environ.get('F1_RESULTS', '/home/user/f1-spike/tests/results.jsonl')
def record(tid, desc, status, detail):
    assert status in ('PASS', 'FAIL', 'NOT TESTED', 'INFO')
    open(RESULTS, 'a').write(json.dumps({'id': tid, 'desc': desc, 'status': status, 'detail': str(detail)}) + '\n')
    print(f'[{status}] {tid} {desc} :: {detail}')
def P(k): return env['product.product'].browse(FX[k])
def receive(product, qty, cost, when=None):
    po = env['purchase.order'].create({'partner_id': FX['vendor'], 'order_line': [(0, 0, {'product_id': product.id, 'product_qty': qty, 'price_unit': cost})]})
    po.button_confirm(); pk = po.picking_ids; pk.move_ids.quantity = qty; pk.move_ids.picked = True; pk.button_validate()
    if when:
        pk.write({'date_done': when}); pk.move_ids.write({'date': when}); pk.move_line_ids.write({'date': when})
    return po
def open_session(cfg_key):
    cfg = env['pos.config'].browse(FX[cfg_key])
    if not cfg.current_session_id:
        cfg.open_ui()
    s = cfg.current_session_id
    if s.state == 'opening_control': s.set_opening_control(0, '')
    return s
def ui_order(session, lines, payments, customer=None, to_invoice=False, uuid=None, refunded_line=None):
    """lines: [(product, qty, discount_pct)], payments: [(pm_key, amount)] or None for single cash on total."""
    cfg = session.config_id; cur = session.currency_id
    fp = customer.property_account_position_id if customer else cfg.default_fiscal_position_id
    ol = []
    for prod, qty, disc in lines:
        price = prod.lst_price; tx = fp.map_tax(prod.taxes_id.filtered(lambda t: t.company_id == env.company))
        net = price * (1 - disc / 100.0)
        tv = tx.compute_all(net, cur, qty) if tx else {'total_excluded': net * qty, 'total_included': net * qty}
        vals = {'id': _uuid.uuid4().int % 10**7, 'pack_lot_ids': [], 'price_unit': price, 'product_id': prod.id, 'discount': disc,
                'price_subtotal': tv['total_excluded'], 'price_subtotal_incl': tv['total_included'], 'qty': qty, 'tax_ids': [(6, 0, tx.ids)]}
        if refunded_line: vals['refunded_orderline_id'] = refunded_line
        ol.append((0, 0, vals))
    total = sum(l[2]['price_subtotal_incl'] for l in ol); base = sum(l[2]['price_subtotal'] for l in ol)
    cash_pm = cfg.payment_method_ids.filtered(lambda p: p.is_cash_count)[:1]
    if payments is None: pay = [(0, 0, {'amount': total, 'name': fields.Datetime.now(), 'payment_method_id': cash_pm.id})]
    else:
        pmmap = {'cash': cash_pm.id, 'upi': FX['pm_upi'], 'card': FX['pm_card']}
        pay = [(0, 0, {'amount': (total if a is None else a), 'name': fields.Datetime.now(), 'payment_method_id': pmmap[k]}) for k, a in payments]
    u = uuid or str(_uuid.uuid4())
    return {'amount_paid': sum(p[2]['amount'] for p in pay), 'amount_return': 0, 'amount_tax': total - base, 'amount_total': total,
            'date_order': fields.Datetime.to_string(fields.Datetime.now()), 'fiscal_position_id': fp.id, 'pricelist_id': cfg.pricelist_id.id,
            'name': 'Order %s' % u, 'last_order_preparation_change': '{}', 'lines': ol, 'partner_id': customer.id if customer else False,
            'session_id': session.id, 'payment_ids': pay, 'uuid': u, 'user_id': env.uid, 'to_invoice': to_invoice}
def onhand(prod): return env['stock.quant']._get_available_quantity(prod, env['stock.warehouse'].browse(FX['wh']).lot_stock_id, allow_negative=True)
import sys, traceback
sys.path.insert(0, '/home/user/retail-software/tools')
def case(tid, desc, fn):
    try:
        st, d = fn(); record(tid, desc, st, d)
    except Exception as e:
        record(tid, desc, 'FAIL', f'exception {type(e).__name__}: {str(e)[:300]}')
        env.cr.rollback() if False else None
def split_tax(prod, qty, disc, fp=None):
    tx = (fp or env['account.fiscal.position']).map_tax(prod.taxes_id.filtered(lambda t: t.company_id == env.company)) if fp else prod.taxes_id
    r = tx.compute_all(prod.lst_price * (1 - disc / 100.0), env.company.currency_id, qty)
    return r
