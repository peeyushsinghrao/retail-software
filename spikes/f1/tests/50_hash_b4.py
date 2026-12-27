exec(open('/home/user/f1-spike/tests/lib.py').read())
PO = env['pos.order']
# B4: sync an order into a session that has already closed
closed = env['pos.session'].search([('config_id', '=', FX['cfg2']), ('state', '=', 'closed')], order='id desc', limit=1)
open_s2 = env['pos.session'].search([('config_id', '=', FX['cfg2']), ('state', '!=', 'closed')])
o = ui_order(closed, [(P('salt'), 1, 0)], None)
n0 = PO.search_count([])
try:
    PO.sync_from_ui([o]); r = PO.search([('uuid', '=', o['uuid'])])
    record('B4', 'sync an order stamped with an already-closed session', 'PASS' if len(r) == 1 and r.session_id.state != 'closed' else 'FAIL', f'orders created={PO.search_count([])-n0}; order session={r.session_id.name}/{r.session_id.state}; original closed session={closed.name}; open sessions for counter before={len(open_s2)}; order state={r.state}')
except Exception as e: record('B4', 'sync an order stamped with an already-closed session', 'FAIL', f'{type(e).__name__}: {str(e)[:250]}  (order rejected; the sale must be re-entered or recovered manually)')
env.cr.rollback()
# Immutability of posted entries without hash mode
sm = env['pos.session'].search([('state', '=', 'closed')], order='id', limit=1).move_id
inv = env['account.move'].search([('move_type', '=', 'out_invoice'), ('state', '=', 'posted')], limit=1)
def try_edit(m, label):
    try:
        m.button_draft(); m.line_ids[:1].write({'name': 'TAMPERED'}); m.action_post(); return f'{label}: reset-to-draft, edited a line and re-posted WITHOUT error'
    except Exception as e: return f'{label}: blocked ({type(e).__name__}: {str(e)[:100]})'
r1 = try_edit(sm, f'POS session move {sm.name}'); env.cr.rollback()
r2 = try_edit(inv, f'customer invoice {inv.name}'); env.cr.rollback()
mut = ('edited' in r1 or 'WITHOUT' in r1) 
record('H1', 'posted POS session accounting entry cannot be altered (hash mode off, default)', 'FAIL' if 'WITHOUT' in r1 else 'PASS', r1)
record('H2', 'posted customer invoice cannot be altered (hash mode off, default)', 'FAIL' if 'WITHOUT' in r2 else 'PASS', r2)
# Enable hash mode and test which journals/entries are protected
for j in env['account.journal'].search([('code', 'in', ('INV', 'POSS', 'STJ', 'CSH1', 'BNK1'))]):
    try: j.restrict_mode_hash_table = True
    except Exception as e: print('HASHSET', j.code, 'cannot enable:', str(e)[:120])
env.cr.commit()
s = open_session('cfg1'); o1 = ui_order(s, [(P('rice'), 1, 0)], None, customer=env['res.partner'].browse(FX['cust_rj']), to_invoice=True); PO.sync_from_ui([o1])
o2 = ui_order(s, [(P('salt'), 2, 0)], None); PO.sync_from_ui([o2])
exp = sum(s.order_ids.payment_ids.filtered(lambda p: p.payment_method_id.is_cash_count).mapped('amount'))
s.post_closing_cash_details(round(exp, 2)); s.update_closing_control_state_session('x'); s.close_session_from_ui()
env.cr.commit()
rows = []
for m in env['account.move'].search([('create_date', '>=', fields.Datetime.subtract(fields.Datetime.now(), minutes=3))], order='id'):
    rows.append((m.name, m.journal_id.code, m.move_type, m.state, bool(m.inalterable_hash)))
print('HASHROWS', rows)
for m in env['account.move'].search([('state', '=', 'posted')], order='id desc', limit=12): print('HASHSTATE', m.name, m.journal_id.code, 'hashed' if m.inalterable_hash else 'NOT hashed')
hm = env['account.move'].search([('journal_id.code', '=', 'INV'), ('inalterable_hash', '!=', False)], limit=1)
if hm:
    try: hm.button_draft(); record('H3', 'hash-protected posted invoice cannot be reset to draft', 'FAIL', 'reset to draft allowed'); env.cr.rollback()
    except Exception as e: record('H3', 'hash-protected posted invoice cannot be reset to draft', 'PASS', f'{type(e).__name__}: {str(e)[:120]}'); env.cr.rollback()
else: record('H3', 'hash-protected posted invoice cannot be reset to draft', 'NOT TESTED', 'no hashed invoice was produced')
