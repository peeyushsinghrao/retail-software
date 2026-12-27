c = env.company
c.write({'name': 'F1 Synthetic Mart', 'country_id': env.ref('base.in').id, 'state_id': env.ref('base.state_in_rj').id,
         'vat': '08AAACF1234A1Z5', 'street': 'Test Road', 'city': 'Chittorgarh', 'zip': '312001', 'currency_id': env.ref('base.INR').id})
env.cr.commit(); print('company ok', c.name, c.country_id.code, c.currency_id.name)
