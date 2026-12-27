exec(open('/home/user/f1-spike/tests/lib.py').read())
M = env['stock.move']; AML = env['account.move.line']
rets = M.search([('state', '=', 'done'), ('location_id.usage', '=', 'customer')])
print('RETURN MOVES', [(m.reference, m.product_id.name, m.quantity, m.value, m.account_move_id.name) for m in rets])
print('RETURN total value', sum(rets.mapped('value')))
for mv in env['account.move'].search([('journal_id.code', '=', 'POSS')], order='id'):
    inv = [(l.debit, l.credit) for l in mv.line_ids if l.account_id.code == '100310']; print('POSS', mv.name, mv.state, 'inventory lines', inv, 'cogs lines', [(l.debit, l.credit) for l in mv.line_ids if l.account_id.code == '210700'])
sess = env['pos.session'].search([]); 
for s in sess: print('SESSION', s.name, s.state, 'move', s.move_id.name, 'refund orders', len(s.order_ids.filtered(lambda o: o.amount_total < 0)), 'orders', len(s.order_ids))
