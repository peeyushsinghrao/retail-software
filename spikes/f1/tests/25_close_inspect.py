exec(open('/home/user/f1-spike/tests/lib.py').read())
loss = env['account.account'].search([('code', 'in', ('999002', '999001'))])
for l in env['account.move.line'].search([('account_id', 'in', loss.ids)]): print('DIFFLINE', l.move_id.name, l.move_id.journal_id.code, l.account_id.code, 'dr', l.debit, 'cr', l.credit, '|', (l.name or '')[:60])
for j in env['account.journal'].search([]): print('JHASH', j.code, j.type, 'restrict_mode_hash_table=', j.restrict_mode_hash_table)
