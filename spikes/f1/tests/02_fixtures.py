import json
c = env.company
def tax(name): 
    t = env['account.tax'].search([('name','=',name),('type_tax_use','=','sale'),('company_id','=',c.id)], limit=1); assert t, name; return t
print('has 5% GST S', bool(env['account.tax'].search([('name','=','5% GST S')])), '| 40% GST S', bool(env['account.tax'].search([('name','=','40% GST S')])), '| 18% GST S', bool(env['account.tax'].search([('name','=','18% GST S')])))
# categories
inv_acc = env['account.account'].search([('code', '=', '100310')], limit=1)
pdiff_acc = env['account.account'].search([('name', '=', 'Purchase Expense')], limit=1)
stj = env['account.journal'].search([('code', '=', 'STJ')], limit=1)
out_acc = env['account.account'].search([('code', '=', '100203')], limit=1)
acct = {'property_valuation': 'real_time', 'property_stock_journal': stj.id, 'property_stock_valuation_account_id': inv_acc.id, 'property_price_difference_account_id': pdiff_acc.id}
cat_fifo = env['product.category'].create(dict(acct, name='F1 FIFO', property_cost_method='fifo'))
cat_avg = env['product.category'].create(dict(acct, name='F1 AVCO', property_cost_method='average'))
def prod(name, price, taxname, cat, uom=None):
    return env['product.template'].create({'name': name, 'list_price': price, 'type': 'consu', 'is_storable': True, 'categ_id': cat.id,
        'taxes_id': [(6,0,[tax(taxname).id])], 'available_in_pos': True, 'standard_price': 0}).product_variant_id
rice = prod('Rice 5kg', 520.0, '5% GST S', cat_fifo)
oil = prod('Sunflower Oil 1L', 148.0, '5% GST S', cat_avg)
biscuit = prod('Biscuits 800g', 80.0, '18% GST S', cat_fifo)
salt = prod('Salt 1kg', 28.0, '0% Exempt', cat_fifo)
last = prod('Last Unit Item', 100.0, '18% GST S', cat_fifo)
# customers
cust_rj = env['res.partner'].create({'name': 'Cust Rajasthan', 'country_id': env.ref('base.in').id, 'state_id': env.ref('base.state_in_rj').id, 'vat': '08AAACC1234A1Z5'})
cust_gj = env['res.partner'].create({'name': 'Cust Gujarat', 'country_id': env.ref('base.in').id, 'state_id': env.ref('base.state_in_gj').id, 'vat': '24AAACC1234A1Z5'})
vendor = env['res.partner'].create({'name': 'Vendor One', 'country_id': env.ref('base.in').id, 'state_id': env.ref('base.state_in_rj').id, 'vat': '08AAACV1234A1Z5', 'supplier_rank': 1})
# journals & payment methods
bank = env['account.journal'].search([('code','=','BNK1')], limit=1)
pm_upi = env['pos.payment.method'].create({'name': 'UPI', 'journal_id': bank.id, 'type': 'bank', 'outstanding_account_id': out_acc.id})
pm_card = env['pos.payment.method'].create({'name': 'Card', 'journal_id': bank.id, 'type': 'bank', 'outstanding_account_id': out_acc.id})
cfgs = []; pm_cash_ids = []
for i, n in enumerate(('Counter 1', 'Counter 2'), 1):
    cj = env['account.journal'].create({'name': f'F1 Cash {i}', 'code': f'CSH{i}', 'type': 'cash', 'company_id': c.id})
    pmc = env['pos.payment.method'].create({'name': f'Cash {i}', 'journal_id': cj.id, 'type': 'cash', 'outstanding_account_id': out_acc.id}); pm_cash_ids.append(pmc.id)
    cfg = env['pos.config'].create({'name': n, 'payment_method_ids': [(6,0,[pmc.id, pm_upi.id, pm_card.id])]})
    cfgs.append(cfg.id)
env.cr.commit()
fx = {'rice': rice.id, 'oil': oil.id, 'biscuit': biscuit.id, 'salt': salt.id, 'last': last.id, 'cust_rj': cust_rj.id, 'cust_gj': cust_gj.id, 'vendor': vendor.id,
      'pm_cash1': pm_cash_ids[0], 'pm_cash2': pm_cash_ids[1], 'pm_upi': pm_upi.id, 'pm_card': pm_card.id, 'cfg1': cfgs[0], 'cfg2': cfgs[1], 'wh': env['stock.warehouse'].search([], limit=1).id}
json.dump(fx, open('/home/user/f1-spike/tests/fixtures.json','w')); print('FIXTURES', fx)
for cfg in env['pos.config'].browse(cfgs): print(cfg.name, 'picking_type', cfg.picking_type_id.name, '| ship_later' , cfg.ship_later if 'ship_later' in cfg._fields else '-', '| pm', cfg.payment_method_ids.mapped('name'))
