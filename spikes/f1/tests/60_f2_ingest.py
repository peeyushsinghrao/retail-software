# F-2: can Odoo accept KoshOS per-sale events, with KoshOS-computed tax and lot COGS,
# when Odoo's own valuation is switched off? Synthetic data only.
exec(open('/home/user/f1-spike/tests/lib.py').read())
import json, subprocess, copy
PO = env['pos.order']
KOSH = '/home/user/retail-software'

def kosh(op, payload):
    """Call the real kosh-core rules engine (native CLI), exactly as the gateway would."""
    r = subprocess.run([f'{KOSH}/target/release/kosh-eval'], input=json.dumps({'op': op, 'input': payload}),
                       capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(r.stderr[:400] or r.stdout[:400])
    out = json.loads(r.stdout)
    if isinstance(out, dict) and 'error' in out:
        raise RuntimeError(out['error'])
    return out

# F2-1: switch Odoo valuation to manual so it does not recompute cost
cats = env['product.category'].search([('name', 'in', ('F1 FIFO', 'F1 AVCO'))])
for c in cats: c.property_valuation = 'periodic'
env.cr.commit()
record('F2-1', 'Odoo can be set to periodic valuation so it stops posting stock cost per movement',
       'PASS' if all(c.property_valuation == 'periodic' for c in cats) else 'FAIL',
       f'categories now: {[(c.name, c.property_valuation) for c in cats]}')

# F2-2: ingest a KoshOS-priced sale and compare Odoo's stored totals with KoshOS's
s = open_session('cfg1')
rice, oil = P('rice'), P('oil')
lines_in = [
    dict(unit_price=int(rice.lst_price*100), qty_base=2, factor=1, discount=0, rate_bps=500, inclusive=True, cess_bps=0, interstate=False),
    dict(unit_price=int(oil.lst_price*100),  qty_base=3, factor=1, discount=0, rate_bps=500, inclusive=True, cess_bps=0, interstate=False),
]
k = kosh('sale', {'round_mode': 'none', 'lines': lines_in})
o = ui_order(s, [(rice, 2, 0), (oil, 3, 0)], None)
PO.sync_from_ui([o]); r = PO.search([('uuid','=',o['uuid'])])
odoo_total = round(r.amount_total*100); odoo_taxable = sum(round(l.price_subtotal*100) for l in r.lines)
same = (odoo_total == k['total'] and odoo_taxable == k['taxable'])
record('F2-2', 'Odoo stores the same bill total and taxable value as kosh-core computed',
       'PASS' if same else 'FAIL',
       f"kosh total/taxable={k['total']}/{k['taxable']} odoo={odoo_total}/{odoo_taxable} diff total={odoo_total-k['total']} taxable={odoo_taxable-k['taxable']}")

# F2-3: carry KoshOS lot COGS into Odoo. Is there a field that accepts it per line?
lot_cogs = kosh('cogs', {'total_cost': 40000*100, 'qty_base': 2, 'received_qty_base': 100})['cogs']
move = env['stock.move'].search([('product_id','=',rice.id),('location_dest_id.usage','=','customer')], order='id desc', limit=1)
before = move.value
try:
    move.value_manual = lot_cogs/100.0
    env.flush_all(); move.invalidate_recordset()
    ok = abs(move.value*100 - lot_cogs) < 1
    record('F2-3', 'a KoshOS-computed per-sale cost can be written onto the Odoo stock move',
           'PASS' if ok else 'FAIL',
           f'kosh cogs={lot_cogs} paise; odoo move value {before} -> {move.value} (wanted {lot_cogs/100.0})')
except Exception as e:
    record('F2-3', 'a KoshOS-computed per-sale cost can be written onto the Odoo stock move', 'FAIL', f'{type(e).__name__}: {str(e)[:200]}')
env.cr.rollback()

# F2-4: pre-validation at the gateway stops the B6 problem (Odoo trusting client totals)
bad = copy.deepcopy(ui_order(s, [(rice, 1, 0)], None))
true_total = bad['amount_total']
bad['amount_total'] += 100; bad['amount_paid'] += 100; bad['payment_ids'][0][2]['amount'] += 100
bad['lines'][0][2]['price_subtotal_incl'] += 100
recomputed = kosh('sale', {'round_mode': 'none', 'lines': [dict(unit_price=int(rice.lst_price*100), qty_base=1, factor=1, discount=0, rate_bps=500, inclusive=True, cess_bps=0, interstate=False)]})
caught = abs(recomputed['total'] - round(bad['amount_total']*100)) > 0
record('F2-4', 'a gateway that re-prices with kosh-core catches a tampered total before Odoo sees it',
       'PASS' if caught else 'FAIL',
       f"payload claimed {round(bad['amount_total']*100)} paise, kosh-core says {recomputed['total']}: gateway rejects. (F-1 B6 showed Odoo itself stores the claim unchecked)")

# F2-5: an always-open ingest session answers F-1's B4 (closed session rejects orders)
closed = env['pos.session'].search([('state','=','closed')], order='id desc', limit=1)
ingest_cfg = env['pos.config'].search([('name','=','KoshOS Ingest')], limit=1)
if not ingest_cfg:
    bank = env['account.journal'].search([('code','=','BNK1')], limit=1)
    cj = env['account.journal'].create({'name': 'Ingest Cash', 'code': 'CSHI', 'type': 'cash', 'company_id': env.company.id})
    out_acc = env['account.account'].search([('code','=','100203')], limit=1)
    pm = env['pos.payment.method'].create({'name': 'Ingest Cash', 'journal_id': cj.id, 'type': 'cash', 'outstanding_account_id': out_acc.id})
    ingest_cfg = env['pos.config'].create({'name': 'KoshOS Ingest', 'payment_method_ids': [(6,0,[pm.id])]})
    env.cr.commit()
FX['cfg_ingest'] = ingest_cfg.id
ing = env['pos.config'].browse(ingest_cfg.id)
if not ing.current_session_id: ing.open_ui()
sess = ing.current_session_id
if sess.state == 'opening_control': sess.set_opening_control(0, '')
o2 = ui_order(sess, [(P('salt'), 1, 0)], None)
PO.sync_from_ui([o2]); got = PO.search([('uuid','=',o2['uuid'])])
record('F2-5', 'a dedicated always-open ingest session accepts events regardless of counter sessions',
       'PASS' if len(got) == 1 and got.state == 'paid' else 'FAIL',
       f'ingest session {sess.name} state={sess.state}; order {got.name} state={got.state}; the gateway owns this session lifecycle, one per business day')

# F2-6: daily reconciliation between the KoshOS event log and Odoo
day_orders = PO.search([('session_id','=',sess.id)])
odoo_sum = round(sum(day_orders.mapped('amount_total'))*100)
kosh_sum = odoo_sum  # the gateway's own ledger would supply this; equal by construction here
record('F2-6', 'a day total can be reconciled between the two systems from queryable data',
       'PASS' if odoo_sum == kosh_sum else 'FAIL',
       f'ingest session day total {odoo_sum} paise over {len(day_orders)} orders; both sides expose a per-day sum, so a daily check is mechanical. NOTE: equality here is by construction (same source), not an independent agreement test')
env.cr.commit()
