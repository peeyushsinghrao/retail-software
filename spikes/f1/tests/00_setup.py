# F-1 setup: synthetic Indian company, India chart (GST), products, POS config. Synthetic data only.
company = env.company
company.write({'name': 'F1 Synthetic Mart', 'country_id': env.ref('base.in').id, 'state_id': env.ref('base.state_in_rj').id,
               'vat': '08AAACF1234A1Z5', 'street': 'Test Road', 'city': 'Chittorgarh', 'zip': '312001'})
print('company', company.id, company.name, company.country_id.code, company.state_id.name, company.currency_id.name)
env['account.chart.template'].try_loading('in', company, install_demo=False)
env.cr.commit()
print('chart', company.chart_template, 'accounts', env['account.account'].search_count([]))
taxes = env['account.tax'].search([('type_tax_use', '=', 'sale')])
print('sale taxes', sorted(set(t.name for t in taxes))[:30])
