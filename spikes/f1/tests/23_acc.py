exec(open('/home/user/f1-spike/tests/lib.py').read())
c = env['product.category'].search([('name', '=', 'F1 FIFO')])
print('CATFIELDS', {f: (c[f].display_name if hasattr(c[f], 'display_name') and c[f] else c[f]) for f in c._fields if f.startswith('property_')})
for a in env['account.account'].search([('account_type', 'in', ('expense_direct_cost', 'liability_current', 'asset_current'))], order='code'): 
    if any(k in a.name.lower() for k in ('purchase', 'cost', 'stock', 'inventor', 'valuation', 'goods', 'interim', 'received', 'delivered')): print('ACC', a.code, a.account_type, a.name[:60])
