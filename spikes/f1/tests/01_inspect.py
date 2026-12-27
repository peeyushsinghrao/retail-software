c = env.company
print('chart', c.chart_template, '| accounts', env['account.account'].search_count([]), '| journals', env['account.journal'].search([]).mapped('code'))
st = env['account.tax'].search([('type_tax_use','=','sale')])
print('sale taxes:', sorted(set(st.mapped('name')))[:20])
print('fiscal positions:', env['account.fiscal.position'].search([]).mapped('name'))
print('pos configs:', env['pos.config'].search([]).mapped('name'), '| payment methods:', env['pos.payment.method'].search([]).mapped('name'))
print('warehouses:', env['stock.warehouse'].search([]).mapped('name'))
print('uom:', env['uom.uom'].search([]).mapped('name')[:12])
