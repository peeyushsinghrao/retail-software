exec(open('/home/user/f1-spike/tests/lib.py').read())
import datetime
def run():
    fefo = env.ref('product_expiry.removal_fefo', raise_if_not_found=False) or env['product.removal'].search([('method', '=', 'fefo')], limit=1)
    cat = env['product.category'].search([('name', '=', 'F1 FIFO')], limit=1); cat.removal_strategy_id = fefo
    prod = env['product.template'].create({'name': 'Milk (lot, expiry)', 'type': 'consu', 'is_storable': True, 'tracking': 'lot', 'use_expiration_date': True, 'categ_id': cat.id, 'list_price': 50, 'expiration_time': 10}).product_variant_id
    loc = env['stock.warehouse'].browse(FX['wh']).lot_stock_id; now = datetime.datetime.now()
    lots = {}
    for nm, days in (('LOT-LATE', 20), ('LOT-SOON', 3), ('LOT-EXPIRED', -2)):
        lot = env['stock.lot'].create({'name': nm, 'product_id': prod.id, 'expiration_date': now + datetime.timedelta(days=days)}); lots[nm] = lot
        env['stock.quant'].with_context(inventory_mode=True).create({'product_id': prod.id, 'location_id': loc.id, 'inventory_quantity': 5, 'lot_id': lot.id}).action_apply_inventory()
    pick = env['stock.picking'].create({'picking_type_id': env['stock.warehouse'].browse(FX['wh']).out_type_id.id, 'location_id': loc.id, 'location_dest_id': env.ref('stock.stock_location_customers').id,
                                        'move_ids': [(0, 0, {'product_id': prod.id, 'product_uom_qty': 1, 'location_id': loc.id, 'location_dest_id': env.ref('stock.stock_location_customers').id})]})
    pick.action_confirm(); pick.action_assign(); used = pick.move_line_ids.lot_id.mapped('name')
    record('D7a', 'FEFO: stock picking reserves the earliest-expiring lot first, expired lot not offered', 'PASS' if used == ['LOT-SOON'] else 'FAIL', f'reserved lot={used} (lots: late +20d, soon +3d, expired -2d); removal strategy={fefo.name if fefo else None}')
    record('D7b', 'POS refuses or warns when selling an expired lot', 'NOT TESTED', 'requires driving the POS lot-selection UI with lot-tracked products; not exercised in F-1')
    env.cr.rollback()
try: run()
except Exception as e: record('D7a', 'FEFO: stock picking reserves the earliest-expiring lot first', 'FAIL', f'{type(e).__name__}: {str(e)[:250]}'); env.cr.rollback()
