exec(open('/home/user/f1-spike/tests/lib.py').read())
M = env['stock.move']
tot = {'in': 0, 'out': 0, 'ret': 0, 'scrap': 0, 'rem': 0}
for k in ('rice', 'oil', 'biscuit', 'salt', 'last'):
    p = P(k); ms = M.search([('product_id', '=', p.id), ('state', '=', 'done')])
    ins = sum(ms.filtered(lambda m: m.location_id.usage == 'supplier').mapped('value')); out = sum(ms.filtered(lambda m: m.location_dest_id.usage == 'customer').mapped('value'))
    ret = sum(ms.filtered(lambda m: m.location_id.usage == 'customer').mapped('value')); scr = sum(ms.filtered(lambda m: m.location_dest_id.usage == 'inventory').mapped('value')); rem = sum(ms.mapped('remaining_value'))
    print('PROD', k, 'in', round(ins, 2), 'out', round(out, 2), 'ret', round(ret, 2), 'scrap', round(scr, 2), 'expected remaining', round(ins - out + ret - scr, 2), 'remaining_value', round(rem, 2), 'diff', round(rem - (ins - out + ret - scr), 2), '| qty on hand', onhand(p), 'std', p.standard_price)
