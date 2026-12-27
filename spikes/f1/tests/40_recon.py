exec(open('/home/user/f1-spike/tests/lib.py').read())
AML = env['account.move.line']; M = env['stock.move']
def bal(code): return round(sum(AML.search([('account_id.code', '=', code), ('parent_state', '=', 'posted')]).mapped('balance')), 2)
inv = bal('100310'); grni = bal('200901'); cogs = bal('210700'); loss = bal('999100')
valuation = round(sum(M.search([('state', '=', 'done')]).mapped('remaining_value')), 2)
out_value = round(sum(M.search([('state', '=', 'done'), ('location_dest_id.usage', '=', 'customer')]).mapped('value')) - sum(M.search([('state', '=', 'done'), ('location_id.usage', '=', 'customer')]).mapped('value')), 2)
print('RECON inventory ledger', inv, '| stock valuation (remaining_value)', valuation, '| diff', round(inv - valuation, 2))
print('RECON COGS ledger', cogs, '| net value of customer-bound moves', out_value, '| diff', round(cogs - out_value, 2))
print('RECON GRNI', grni, 'inventory loss', loss)
ok_inv = abs(inv - valuation) < 0.01; ok_cogs = abs(cogs - out_value) < 0.01
record('D6a', 'ledger Inventories balance equals stock valuation (no double or missing postings)', 'PASS' if ok_inv else 'FAIL', f'ledger={inv} valuation={valuation} diff={round(inv-valuation,2)}')
record('D6b', 'ledger COGS equals net value of goods delivered to customers', 'PASS' if ok_cogs else 'FAIL', f'ledger={cogs} stock-move value={out_value} diff={round(cogs-out_value,2)}')
