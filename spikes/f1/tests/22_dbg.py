exec(open('/home/user/f1-spike/tests/lib.py').read())
for j in env['account.journal'].search([('type', 'in', ('cash', 'bank'))]): print('JOURNAL', j.code, j.type, 'default_account', j.default_account_id.code, 'suspense', j.suspense_account_id.code if 'suspense_account_id' in j._fields else '-', 'loss', j.loss_account_id.code, 'profit', j.profit_account_id.code)
for pm in env['pos.payment.method'].search([]): print('PM', pm.name, pm.type, 'journal', pm.journal_id.code, 'outstanding', pm.outstanding_account_id.code if 'outstanding_account_id' in pm._fields else '-', 'receivable', pm.receivable_account_id.code if pm.receivable_account_id else None)
print('company pos receivable', env.company.account_default_pos_receivable_account_id.code)
