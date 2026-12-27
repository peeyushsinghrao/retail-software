exec(open('/home/user/f1-spike/tests/lib.py').read())
s1 = open_session('cfg1'); s2 = open_session('cfg2')
def show(tag, s): s.invalidate_recordset(); print('CASH', tag, s.name, 'start', s.cash_register_balance_start, 'theoretical_end', s.cash_register_balance_end, 'real_end', s.cash_register_balance_end_real, 'difference', s.cash_register_difference, 'cash_control', s.cash_control)
def run(s, short):
    exp = sum(s.order_ids.payment_ids.filtered(lambda p: p.payment_method_id.is_cash_count).mapped('amount'))
    show('before', s); counted = round(exp - short, 2)
    r1 = s.post_closing_cash_details(counted); show('after post_closing_cash_details(%s)' % counted, s)
    if hasattr(s, 'update_closing_control_state_session'): s.update_closing_control_state_session('f1 closing notes')
    r2 = s.close_session_from_ui(); show('after close', s); return r1, r2
r = run(s1, 5.0); record('C6a', 'close session with cash 5.00 short', 'PASS' if s1.state == 'closed' else 'FAIL', f'state={s1.state} results={r}')
r = run(s2, 0.0); record('C6b', 'close second counter session with exact cash', 'PASS' if s2.state == 'closed' else 'FAIL', f'state={s2.state}')
env.cr.commit()
loss = env['account.account'].search([('code', 'in', ('999002', '999001'))])
for l in env['account.move.line'].search([('account_id', 'in', loss.ids)]): print('DIFFLINE', l.move_id.name, l.account_id.code, 'dr', l.debit, 'cr', l.credit, '|', (l.name or '')[:60])
m = s1.move_id
print('SESSION MOVE', m.name, m.journal_id.code, m.state, 'hash', bool(m.inalterable_hash), 'lines', len(m.line_ids))
for l in m.line_ids: print('   ', l.account_id.code, l.account_id.name[:30], 'dr', l.debit, 'cr', l.credit, '|', (l.name or '')[:55])
