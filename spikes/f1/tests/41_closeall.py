exec(open('/home/user/f1-spike/tests/lib.py').read())
for s in env['pos.session'].search([('state', '!=', 'closed')]):
    exp = sum(s.order_ids.payment_ids.filtered(lambda p: p.payment_method_id.is_cash_count).mapped('amount'))
    s.post_closing_cash_details(round(exp, 2)); s.update_closing_control_state_session('f1'); r = s.close_session_from_ui(); print('CLOSED', s.name, s.state, r)
env.cr.commit()
