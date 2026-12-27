exec(open('/home/user/f1-spike/tests/lib.py').read())
goods = env['product.category'].browse(1)
print('GOODS', {f: (goods[f].display_name if goods[f] else None) for f in ('property_stock_journal', 'property_stock_valuation_account_id', 'property_price_difference_account_id')})
inv = env['account.account'].search([('code', '=', '100310')], limit=1)
pdiff = env['account.account'].search([('name', '=', 'Purchase Expense')], limit=1)
stj = env['account.journal'].search([('code', '=', 'STJ')], limit=1)
out = env['account.account'].search([('code', '=', '100203')], limit=1)
for c in env['product.category'].search([('name', 'in', ('F1 FIFO', 'F1 AVCO'))]):
    c.write({'property_stock_journal': stj.id, 'property_stock_valuation_account_id': inv.id, 'property_price_difference_account_id': pdiff.id})
for pm in env['pos.payment.method'].search([]): pm.outstanding_account_id = out
record('SETUP2', 'Programmatically created product categories/payment methods need stock journal, valuation, price-difference and outstanding-receipts accounts', 'INFO', 'session close failed with CheckViolation (ledger line without account) until these were set; the Odoo UI/chart data normally supplies them. Setup requirement, not an Odoo defect')
env.cr.commit(); print('FIXED')
