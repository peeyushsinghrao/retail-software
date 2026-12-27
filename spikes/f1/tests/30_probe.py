exec(open('/home/user/f1-spike/tests/lib.py').read())
M = env['stock.move']
print('MOVE valuation fields', [f for f in M._fields if f in ('value','price_unit','remaining_qty','remaining_value','is_in','is_out','standard_price','value_manual','cost_share')])
rice = P('rice')
for m in M.search([('product_id', '=', rice.id), ('state', '=', 'done')], order='id'): print('RICEMOVE', m.reference, m.location_id.usage, '->', m.location_dest_id.usage, 'qty', m.quantity, 'value', getattr(m, 'value', None), 'price_unit', m.price_unit, 'remaining', getattr(m, 'remaining_qty', None), getattr(m, 'remaining_value', None), 'date', m.date)
print('rice standard_price', rice.standard_price, 'avco oil', P('oil').standard_price)
print('PRODUCT.VALUE rows', env['product.value'].search_count([]), [(v.product_id.name, v.value, v.description) for v in env['product.value'].search([], limit=5)])
