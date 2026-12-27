exec(open('/home/user/f1-spike/tests/lib.py').read())
for q in env['stock.quant'].search([('product_id', '=', P('last').id)]): print('QUANT', q.location_id.complete_name, q.quantity, q.reserved_quantity)
print('MOVES', [(m.reference, m.location_id.usage, m.location_dest_id.usage, m.quantity, m.state) for m in env['stock.move'].search([('product_id', '=', P('last').id)])])
