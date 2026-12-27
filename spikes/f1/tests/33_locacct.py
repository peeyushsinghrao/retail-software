exec(open('/home/user/f1-spike/tests/lib.py').read())
AM = env['account.move']; AA = env['account.account']; L = env['stock.location']
print('LOCS', [(l.complete_name, l.usage, l.valuation_account_id.code) for l in L.search([('usage', 'in', ('supplier', 'customer', 'inventory', 'production', 'transit'))])])
grni = AA.search([('code', '=', '200901')], limit=1) or AA.create({'code': '200901', 'name': 'Stock Received Not Billed (F1)', 'account_type': 'liability_current', 'reconcile': True})
loss = AA.search([('code', '=', '999100')], limit=1) or AA.create({'code': '999100', 'name': 'Inventory Loss (F1)', 'account_type': 'expense'})
cogs = AA.search([('name', '=', 'Purchase Expense')], limit=1)
for l in L.search([('usage', '=', 'supplier')]): l.valuation_account_id = grni
for l in L.search([('usage', '=', 'customer')]): l.valuation_account_id = cogs
for l in L.search([('usage', '=', 'inventory')]): l.valuation_account_id = loss
env.company.account_stock_journal_id = env['account.journal'].search([('code', '=', 'STJ')], limit=1)
env.cr.commit()
def inv_bal(): return round(sum(env['account.move.line'].search([('account_id.code', '=', '100310'), ('parent_state', '=', 'posted')]).mapped('balance')), 2)
rice = P('rice'); n0 = AM.search_count([]); b0 = inv_bal()
receive(rice, 20, 410); n1 = AM.search_count([]); b1 = inv_bal()
print('RECEIPT entries', n1 - n0, 'inventory balance', b0, '->', b1, [(m.name, m.journal_id.code, m.amount_total) for m in AM.search([], order='id desc', limit=n1 - n0)])
s = open_session('cfg1'); o = ui_order(s, [(rice, 2, 0)], None); env['pos.order'].sync_from_ui([o]); n2 = AM.search_count([]); b2 = inv_bal()
print('POS SALE (session open) entries', n2 - n1, 'inventory balance', b1, '->', b2, [(m.name, m.journal_id.code, m.amount_total) for m in AM.search([], order='id desc', limit=n2 - n1)])
exp = sum(s.order_ids.payment_ids.filtered(lambda p: p.payment_method_id.is_cash_count).mapped('amount'))
s.post_closing_cash_details(exp); s.update_closing_control_state_session('x'); s.close_session_from_ui(); env.cr.commit()
m = s.move_id; print('SESSION CLOSE move', m.name, [(l.account_id.code, l.account_id.name[:24], l.debit, l.credit) for l in m.line_ids if l.account_id.code in ('100310', '210700') or 'Purchase' in l.account_id.name])
n3 = AM.search_count([]); b3 = inv_bal(); print('after close entries', n3 - n2, 'inventory balance', b2, '->', b3)
sc = env['stock.scrap'].create({'product_id': P('biscuit').id, 'scrap_qty': 1, 'product_uom_id': P('biscuit').uom_id.id, 'location_id': env['stock.warehouse'].browse(FX['wh']).lot_stock_id.id}); sc.action_validate()
print('SCRAP entry', sc.move_ids.account_move_id.name, [(l.account_id.code, l.debit, l.credit) for l in sc.move_ids.account_move_id.line_ids])
env.cr.commit()
