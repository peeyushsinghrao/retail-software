# Required stock-accounting configuration NOT supplied by the l10n_in chart (found during F-1): location valuation accounts + company stock journal
exec(open('/home/user/f1-spike/tests/lib.py').read())
AA = env['account.account']; L = env['stock.location']
grni = AA.create({'code': '200901', 'name': 'Stock Received Not Billed (F1)', 'account_type': 'liability_current', 'reconcile': True})
loss = AA.create({'code': '999100', 'name': 'Inventory Loss (F1)', 'account_type': 'expense'})
cogs = AA.search([('name', '=', 'Purchase Expense')], limit=1)
L.search([('usage', '=', 'supplier')]).write({'valuation_account_id': grni.id})
import os
if os.environ.get('F1_CUSTOMER_VALUATION', '1') == '1': L.search([('usage', '=', 'customer')]).write({'valuation_account_id': cogs.id})
print('customer location valued:', os.environ.get('F1_CUSTOMER_VALUATION', '1'))
L.search([('usage', '=', 'inventory')]).write({'valuation_account_id': loss.id})
env.company.account_stock_journal_id = env['account.journal'].search([('code', '=', 'STJ')], limit=1)
env.cr.commit(); print('STOCKCFG done')
