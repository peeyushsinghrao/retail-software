exec(open('/home/user/f1-spike/tests/lib.py').read())
M = env['stock.move']; rice = P('rice')
mv = M.search([('product_id','=',rice.id),('location_dest_id.usage','=','customer')], order='id desc', limit=1)
print('MOVE', mv.reference, 'is_valued', mv.is_valued, 'is_out', mv.is_out, 'value', mv.value, 'valuation', rice.categ_id.property_valuation)
n0 = env['product.value'].search_count([])
mv.value_manual = 800.0
env.flush_all(); mv.invalidate_recordset()
n1 = env['product.value'].search_count([])
print('AFTER value_manual=800: value', mv.value, '| product.value rows', n0, '->', n1)
for pv in env['product.value'].search([], order='id desc', limit=2): print('  PV', pv.move_id.reference if pv.move_id else None, pv.value, pv.description)
# and with real_time valuation restored?
for c in env['product.category'].search([('name','in',('F1 FIFO','F1 AVCO'))]): c.property_valuation = 'real_time'
env.flush_all(); mv.invalidate_recordset()
print('REALTIME value now', mv.value)
mv.value_manual = 777.0
env.flush_all(); mv.invalidate_recordset()
print('REALTIME after value_manual=777:', mv.value)
env.cr.rollback()
