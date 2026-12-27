exec(open('/home/user/f1-spike/tests/lib.py').read())
import datetime
AM = env['account.move']; M = env['stock.move']; rice = P('rice')
print('STJ moves by state', [(m.name, m.state, m.amount_total) for m in AM.search([('journal_id.code', '=', 'STJ')])][:8], 'count', AM.search_count([('journal_id.code', '=', 'STJ')]))
for m in M.search([('product_id', '=', rice.id), ('state', '=', 'done'), ('location_id.usage', '=', 'supplier')], order='date'): print('RICE_IN', m.reference, 'date', m.date, 'qty', m.quantity, 'value', m.value, 'account_move', m.account_move_id.name, m.account_move_id.state)
sc = env['stock.scrap'].search([], limit=1); print('SCRAP move', sc.move_ids.reference, 'account_move', sc.move_ids.account_move_id.name, sc.move_ids.value)
print('stock.move accounting fields', [f for f in M._fields if 'account' in f])
print('crons', env['ir.cron'].search([('model_id.model', 'in', ('stock.move', 'product.product', 'stock.quant'))]).mapped('name'))
print('Inventories (100310) balance', sum(env['account.move.line'].search([('account_id.code', '=', '100310'), ('parent_state', '=', 'posted')]).mapped('balance')), '| stock valuation report total', round(sum(M.search([('state','=','done')]).mapped('remaining_value')), 2))
