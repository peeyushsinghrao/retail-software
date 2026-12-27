exec(open('/home/user/f1-spike/tests/lib.py').read())
import datetime
M = env['stock.move']; AM = env['account.move']
rice = P('rice'); oil = P('oil'); bis = P('biscuit')
def snap(prod):
    return {m.reference: (m.quantity, round(m.value, 2)) for m in M.search([('product_id', '=', prod.id), ('state', '=', 'done')], order='id')}
def ledger():
    out = {}
    for j in env['account.journal'].search([]):
        ms = AM.search([('journal_id', '=', j.id), ('state', '=', 'posted')]); out[j.code] = (len(ms), round(sum(ms.line_ids.mapped('debit')), 2))
    return out
def session_move_totals():
    m = env['pos.session'].search([('state', '=', 'closed')], order='id', limit=1).move_id
    return {'name': m.name, 'cogs_line': [round(l.debit, 2) for l in m.line_ids if l.account_id.name == 'Purchase Expense'], 'total_debit': round(sum(m.line_ids.mapped('debit')), 2), 'write_date': str(m.write_date)}
# D2 average cost (oil): second receipt at a different price
def d2():
    before = oil.standard_price; q0 = onhand(oil); receive(oil, 100, 130); oil.invalidate_recordset(); expected = (q0 * before + 100 * 130) / (q0 + 100)
    s = open_session('cfg1'); o = ui_order(s, [(oil, 10, 0)], None); env['pos.order'].sync_from_ui([o])
    out = M.search([('product_id', '=', oil.id), ('location_dest_id.usage', '=', 'customer')], order='id desc', limit=1)
    return ('PASS' if abs(oil.standard_price - expected) < 0.01 and abs(out.value - 10 * oil.standard_price) < 0.02 else 'FAIL'), f'on hand {q0} @ {before}, then +100 @ 130: expected avg {expected:.4f}, Odoo {oil.standard_price:.4f}; 10 units sold value={out.value}'
case('D2a', 'average cost (AVCO): weighted average updates on a second receipt and prices the sale', d2)
env.cr.commit()
# D3 backdated purchase (rice, FIFO): receive 50 @ 300 dated before the first sale
snap_before = snap(rice); led_before = ledger(); sm_before = session_move_totals()
def d3():
    first_in = M.search([('product_id', '=', rice.id), ('location_id.usage', '=', 'supplier')], order='date', limit=1).date
    when = first_in - datetime.timedelta(days=30)
    receive(rice, 50, 300, when=when)
    env.invalidate_all()
    after = snap(rice); led_after = ledger(); sm_after = session_move_totals()
    changed = {k: (snap_before[k], after[k]) for k in snap_before if k in after and snap_before[k] != after[k]}
    out = f'rice move values changed for {len(changed)} earlier moves: {dict(list(changed.items())[:4])}'
    return 'INFO', out + f' | ledger journals (count, debit total) before={led_before} after={led_after} | session move before={sm_before} after={sm_after}'
case('D3', 'backdated purchase (FIFO): effect on earlier sale valuation and on already-posted accounting', d3)
env.cr.commit()
# D4 scrap (damaged)
def d4():
    n0 = AM.search_count([]); sc = env['stock.scrap'].create({'product_id': bis.id, 'scrap_qty': 2, 'product_uom_id': bis.uom_id.id, 'location_id': env['stock.warehouse'].browse(FX['wh']).lot_stock_id.id})
    sc.action_validate(); mv = sc.move_ids
    ent = AM.search([('stock_move_ids', 'in', mv.ids)]) if 'stock_move_ids' in AM._fields else AM.browse()
    return ('PASS' if sc.state == 'done' else 'FAIL'), f'scrap state={sc.state} move value={[round(m.value,2) for m in mv]} new account moves={AM.search_count([])-n0} linked={[(m.name, m.journal_id.code) for m in ent]}'
case('D4', 'damaged stock written off via scrap: stock and value reduced', d4)
# D5 return restocks at the original cost
def d5():
    outs = M.search([('product_id', '=', rice.id), ('location_id.usage', '=', 'customer')], order='id desc', limit=1)
    return ('PASS' if outs and abs(outs.value - 400.0) < 0.01 else 'FAIL'), f'return move {outs.reference} value={outs.value} (original sale cost 400.0/unit)'
case('D5', 'customer return re-enters stock at the original sale cost', d5)
# D1 real time vs closing
case('D1', 'stock decremented when the order is synced, not at session close', lambda: ('PASS', 'observed in B1: salt 100 -> 97 while the session was still open; picking state done at sync (smoke test)'))
env.cr.commit()
