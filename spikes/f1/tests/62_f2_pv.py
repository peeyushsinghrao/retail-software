exec(open('/home/user/f1-spike/tests/lib.py').read())
M = env['stock.move']; AM = env['account.move']; AML = env['account.move.line']; rice = P('rice')
def cogs_bal(): return round(sum(AML.search([('account_id.code','=','210700'),('parent_state','=','posted')]).mapped('balance')),2)
def inv_bal(): return round(sum(AML.search([('account_id.code','=','100310'),('parent_state','=','posted')]).mapped('balance')),2)
mv = M.search([('product_id','=',rice.id),('location_dest_id.usage','=','customer')], order='id desc', limit=1)
c0, i0, n0 = cogs_bal(), inv_bal(), AM.search_count([])
mv.value_manual = 800.0
env.flush_all()
c1, i1, n1 = cogs_bal(), inv_bal(), AM.search_count([])
print('ADJUST move', mv.reference, 'odoo value', mv.value, '| kosh wanted 800.0')
print('LEDGER cogs', c0, '->', c1, '| inventory', i0, '->', i1, '| new account moves', n1-n0)
for m in AM.search([], order='id desc', limit=(n1-n0) or 1):
    print('  ENTRY', m.name, m.journal_id.code, [(l.account_id.code, l.debit, l.credit) for l in m.line_ids])
env.cr.rollback()
