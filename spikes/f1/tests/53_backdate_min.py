# Minimal reproducible backdating scenario (Odoo 19.0, FIFO, real-time valuation, POS sale)
exec(open('/home/user/f1-spike/tests/lib.py').read())
import datetime
AML = env['account.move.line']; M = env['stock.move']
cat = env['product.category'].search([('name', '=', 'F1 FIFO')], limit=1)
prod = env['product.template'].create({'name': 'Backdate Demo', 'list_price': 150.0, 'type': 'consu', 'is_storable': True, 'categ_id': cat.id, 'available_in_pos': True,
        'taxes_id': [(6, 0, env['account.tax'].search([('name', '=', '0% Exempt'), ('type_tax_use', '=', 'sale')], limit=1).ids)]}).product_variant_id
def inv(): return round(sum(AML.search([('account_id.code', '=', '100310'), ('parent_state', '=', 'posted')]).mapped('balance')), 2)
def cogs(): return round(sum(AML.search([('account_id.code', '=', '210700'), ('parent_state', '=', 'posted')]).mapped('balance')), 2)
def rem(): return round(sum(M.search([('product_id', '=', prod.id), ('state', '=', 'done')]).mapped('remaining_value')), 2)
i0, c0 = inv(), cogs()
receive(prod, 10, 100)                                   # Day 1: 10 units @ 100
s = open_session('cfg1'); o = ui_order(s, [(prod, 5, 0)], None); env['pos.order'].sync_from_ui([o])   # Day 10: sell 5
exp = sum(s.order_ids.payment_ids.filtered(lambda p: p.payment_method_id.is_cash_count).mapped('amount'))
s.post_closing_cash_details(round(exp, 2)); s.update_closing_control_state_session('x'); s.close_session_from_ui(); env.cr.commit()
sale = M.search([('product_id', '=', prod.id), ('location_dest_id.usage', '=', 'customer')], limit=1)
print('STEP1 after sale  : sale move value', sale.value, '| ledger COGS +', round(cogs() - c0, 2), '| ledger inventory +', round(inv() - i0, 2), '| stock valuation (remaining)', rem())
d_sale = sale.date
receive(prod, 10, 80, when=d_sale - datetime.timedelta(days=5))   # backdated: 10 @ 80, dated 5 days BEFORE the sale
env.invalidate_all(); sale = M.search([('product_id', '=', prod.id), ('location_dest_id.usage', '=', 'customer')], limit=1)
print('STEP2 after backdated receipt: sale move value', sale.value, '| ledger COGS +', round(cogs() - c0, 2), '| ledger inventory +', round(inv() - i0, 2), '| stock valuation (remaining)', rem())
print('STEP2 gap ledger-inventory minus valuation =', round((inv() - i0) - rem(), 2))
print('STEP2 FIFO-by-date expectation: sale would have used 5 @ 80 = 400; remaining 5@80 + 10@100 = 1400')
env.cr.commit()
