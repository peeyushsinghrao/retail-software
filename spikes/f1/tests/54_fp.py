exec(open('/home/user/f1-spike/tests/lib.py').read())
PO = env['pos.order']; gj = env['res.partner'].browse(FX['cust_gj']); rj = env['res.partner'].browse(FX['cust_rj'])
FP = env['account.fiscal.position']
auto_gj = FP._get_fiscal_position(gj); auto_rj = FP._get_fiscal_position(rj)
print('AUTO fiscal position Gujarat customer ->', auto_gj.name, '| Rajasthan customer ->', auto_rj.name)
cfg = env['pos.config'].browse(FX['cfg1']); cfg.fiscal_position_ids = [(6, 0, FP.search([('name', 'in', ('Within Rajasthan', 'Inter State'))]).ids)]
s = open_session('cfg1')
def go(cust, fp):
    o = ui_order(s, [(P('rice'), 1, 0), (P('biscuit'), 1, 0)], None, customer=cust, to_invoice=True)
    o['fiscal_position_id'] = fp.id
    # recompute lines under that fiscal position
    for l in o['lines']:
        prod = env['product.product'].browse(l[2]['product_id']); tx = fp.map_tax(prod.taxes_id.filtered(lambda t: t.company_id == env.company)); l[2]['tax_ids'] = [(6, 0, tx.ids)]
        tv = tx.compute_all(l[2]['price_unit'], s.currency_id, l[2]['qty']); l[2]['price_subtotal'] = tv['total_excluded']; l[2]['price_subtotal_incl'] = tv['total_included']
    o['amount_total'] = sum(l[2]['price_subtotal_incl'] for l in o['lines']); o['amount_tax'] = o['amount_total'] - sum(l[2]['price_subtotal'] for l in o['lines'])
    for p_ in o['payment_ids']: p_[2]['amount'] = o['amount_total']
    o['amount_paid'] = o['amount_total']; PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])]); m = r.account_move
    return r, m, sorted(set(m.line_ids.filtered(lambda l: l.tax_line_id).mapped('tax_line_id.name')))
r, m, t = go(gj, auto_gj or FP.search([('name', '=', 'Inter State')], limit=1))
record('C3a', 'inter-state sale to a Gujarat customer, invoiced, with the Inter State fiscal position: IGST applied', 'PASS' if m.state == 'posted' and t and all('IGST' in x for x in t) else 'FAIL', f'invoice={m.name} fp={r.fiscal_position_id.name} tax lines={t} total={m.amount_total}; Odoo backend auto-detects "{auto_gj.name}" for this partner, but the POS order only used it because the test set it; in the POS UI it applies only if listed in the counter configuration and the partner carries it (UI behaviour not exercised)')
r2, m2, t2 = go(rj, auto_rj or FP.search([('name', '=', 'Within Rajasthan')], limit=1))
record('C3b', 'intra-state sale to a Rajasthan customer, invoiced, with Within Rajasthan fiscal position: CGST+SGST', 'PASS' if m2.state == 'posted' and t2 and all('IGST' not in x for x in t2) else 'FAIL', f'invoice={m2.name} fp={r2.fiscal_position_id.name} tax lines={t2}')
env.cr.commit()
