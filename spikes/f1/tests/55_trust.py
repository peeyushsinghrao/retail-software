exec(open('/home/user/f1-spike/tests/lib.py').read())
PO = env['pos.order']; s = open_session('cfg1')
o = ui_order(s, [(P('salt'), 2, 0)], None)
true_total = o['amount_total']
o['amount_total'] = true_total + 100; o['amount_paid'] = true_total + 100; o['payment_ids'][0][2]['amount'] = true_total + 100
o['lines'][0][2]['price_subtotal'] += 90; o['lines'][0][2]['price_subtotal_incl'] += 100
try:
    PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])])
    record('B6', 'server rejects or corrects client-supplied totals that do not match line prices', 'FAIL' if abs(r.amount_total - true_total) > 0.01 else 'PASS', f'true total {true_total}; payload said {true_total+100}; stored amount_total={r.amount_total} state={r.state}; line subtotal_incl={r.lines[0].price_subtotal_incl}, unit price {r.lines[0].price_unit} x {r.lines[0].qty}')
except Exception as e: record('B6', 'server rejects or corrects client-supplied totals that do not match line prices', 'PASS', f'{type(e).__name__}: {str(e)[:200]}')
env.cr.rollback()
