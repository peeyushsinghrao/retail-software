exec(open('/home/user/f1-spike/tests/lib.py').read())
from gen_vectors import sale as oracle
PO = env['pos.order']; s1 = open_session('cfg1')
rj = env['res.partner'].browse(FX['cust_rj']); gj = env['res.partner'].browse(FX['cust_gj'])
# Switch the sale taxes to price-included (Indian shelf prices are MRP incl. GST)
for t in env['account.tax'].search([('type_tax_use', '=', 'sale'), ('company_id', '=', env.company.id)]):
    t.price_include_override = 'tax_included'
    for ch in t.children_tax_ids: ch.price_include_override = 'tax_included'
chk = env['account.tax'].search([('name', '=', '5% GST S')], limit=1).compute_all(105.0, env.company.currency_id, 1)
print('INCL CHECK 5% on 105.00 ->', chk['total_excluded'], chk['total_included'], [(t['name'], t['amount']) for t in chk['taxes']])
def c2b():
    items = [(P('rice'), 2, 0, 500), (P('oil'), 1, 10, 500), (P('biscuit'), 3, 0, 1800), (P('salt'), 2, 0, 0)]
    o = ui_order(s1, [(p, q, d) for p, q, d, _ in items], None); PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])])
    lines = []
    for p, q, d, bps in items:
        amt = round(p.lst_price * q * 100); disc = round(p.lst_price * q * 100 * d / 100)
        lines.append(dict(unit_price=round(p.lst_price * 100), qty_base=q, factor=1, discount=disc, rate_bps=bps, inclusive=True))
    orc = oracle({'round_mode': 'none', 'lines': lines})
    odoo_total = round(r.amount_total * 100); odoo_tax = round(r.amount_tax * 100); odoo_taxable = sum(round(l.price_subtotal * 100) for l in r.lines)
    ok = (odoo_total == orc['total'] and odoo_taxable == orc['taxable'])
    # CGST/SGST split per line as Odoo computes it
    split = []
    for l in r.lines:
        comp = l.tax_ids.compute_all(l.price_unit * (1 - l.discount / 100.0), env.company.currency_id, l.qty)['taxes'] if l.tax_ids else []
    odoo_split = {}
    for l in r.lines:
        for t in l.tax_ids.compute_all(l.price_unit * (1 - l.discount / 100.0), env.company.currency_id, l.qty)['taxes']:
            odoo_split[t['name']] = odoo_split.get(t['name'], 0) + round(t['amount'] * 100)
    return ('PASS' if ok else 'FAIL'), f'odoo total/taxable/tax={odoo_total}/{odoo_taxable}/{odoo_tax} oracle total/taxable/tax={orc["total"]}/{orc["taxable"]}/{orc["cgst"]+orc["sgst"]} | oracle cgst={orc["cgst"]} sgst={orc["sgst"]} | odoo components(paise)={odoo_split}'
case('C2b', 'GST-inclusive prices: Odoo totals/taxable value vs KoshOS oracle (rounding)', c2b)
env.cr.commit()
def c3():
    o = ui_order(s1, [(P('rice'), 1, 0), (P('biscuit'), 1, 0)], None, customer=gj, to_invoice=True); PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])])
    mv = r.account_move
    taxes = sorted(set(mv.line_ids.filtered(lambda l: l.tax_line_id).mapped('tax_line_id.name'))) if mv else None
    return ('PASS' if mv and mv.state == 'posted' and any('IGST' in t for t in taxes) and not any('GST S' in t and 'IGST' not in t for t in taxes) else 'FAIL'), f'move={mv.name if mv else None} state={mv.state if mv else None} fp={r.fiscal_position_id.name} tax lines={taxes} total={mv.amount_total if mv else None}'
case('C3a', 'inter-state sale (Gujarat customer) invoiced: IGST applied', c3)
def c3b():
    o = ui_order(s1, [(P('rice'), 1, 0), (P('biscuit'), 1, 0)], None, customer=rj, to_invoice=True); PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])]); mv = r.account_move
    taxes = sorted(set(mv.line_ids.filtered(lambda l: l.tax_line_id).mapped('tax_line_id.name')))
    return ('PASS' if mv.state == 'posted' and not any(t.startswith(('5% IGST', '18% IGST')) for t in taxes) else 'FAIL'), f'move={mv.name} fp={r.fiscal_position_id.name} tax lines={taxes}'
case('C3b', 'intra-state sale (Rajasthan customer) invoiced: CGST+SGST', c3b)
env.cr.commit()
def c3_names():
    mvs = env['account.move'].search([('move_type', '=', 'out_invoice'), ('pos_order_ids', '!=', False)]) if 'pos_order_ids' in env['account.move']._fields else env['account.move'].search([('move_type', '=', 'out_invoice')])
    names = [(m.name, len(m.name)) for m in mvs]
    return ('PASS' if names and all(n <= 16 for _, n in names) else 'FAIL'), f'invoice names (len)={names}; pilot-review-pack assumption: <=16 chars alnum + "-" "/" (to be confirmed by CA)'
case('C7a', 'invoice number format fits 16-char limit (CGST Rule 46 per our summary of S10)', c3_names)
# C4 returns
def c4a():
    o = ui_order(s1, [(P('rice'), 2, 0)], None); PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])]); line = r.lines[0]
    ref = ui_order(s1, [(P('rice'), -1, 0)], None, refunded_line=line.id); PO.sync_from_ui([ref]); rr = PO.search([('uuid', '=', ref['uuid'])])
    rice = P('rice'); 
    return ('PASS' if rr.state == 'paid' and rr.amount_total < 0 and rr.lines[0].refunded_orderline_id == line else 'FAIL'), f'orig={r.name} total={r.amount_total} refund={rr.name} total={rr.amount_total} state={rr.state} refunded_line_link={rr.lines[0].refunded_orderline_id.id==line.id} picking_in={rr.picking_ids.mapped("name")}/{rr.picking_ids.mapped("picking_type_id.code")}'
case('C4a', 'partial return (1 of 2) of a non-invoiced order', c4a)
def c4b():
    o = ui_order(s1, [(P('biscuit'), 2, 0)], None, customer=rj, to_invoice=True); PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])]); line = r.lines[0]
    ref = ui_order(s1, [(P('biscuit'), -1, 0)], None, customer=rj, to_invoice=True, refunded_line=line.id); PO.sync_from_ui([ref]); rr = PO.search([('uuid', '=', ref['uuid'])])
    m = rr.account_move
    return ('PASS' if m and m.move_type == 'out_refund' and m.state == 'posted' else 'FAIL'), f'invoice={r.account_move.name} refund_move={m.name if m else None} type={m.move_type if m else None} state={m.state if m else None} total={m.amount_total if m else None} reversed_entry={m.reversed_entry_id.name if m and m.reversed_entry_id else None}'
case('C4b', 'partial return of an invoiced order creates a posted credit note', c4b)
# C5 unpaid / cancelled
def c5():
    o = ui_order(s1, [(P('salt'), 1, 0)], None); o['payment_ids'] = []; o['amount_paid'] = 0; o['state'] = 'draft'
    PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])]); st1 = r.state; pk = len(r.picking_ids)
    r.action_pos_order_cancel(); st2 = r.state
    return ('PASS' if st1 == 'draft' and pk == 0 and st2 == 'cancel' else 'FAIL'), f'unpaid order state={st1} pickings={pk}; after cancel state={st2}'
case('C5a', 'unpaid (draft) order creates no stock/accounting and can be cancelled', c5)
def c5b():
    o = ui_order(s1, [(P('salt'), 1, 0)], None); PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])])
    try:
        r.action_pos_order_cancel()
    except Exception as e: return 'PASS', f'paid order cannot be cancelled: {type(e).__name__}: {str(e)[:120]}'
    return ('PASS' if r.state == 'paid' else 'FAIL'), f'cancel call returned without error; order state afterwards={r.state} (no-op if still paid)'
case('C5b', 'a paid order cannot be silently cancelled (must be refunded)', c5b)
env.cr.commit()
