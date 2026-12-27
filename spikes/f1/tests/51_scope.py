exec(open('/home/user/f1-spike/tests/lib.py').read())
PO = env['pos.order']; M = env['stock.move']
o = PO.search([('state', 'in', ('paid', 'done')), ('amount_total', '>', 0)], order='id desc', limit=1)
before = o.lines[0].price_unit
try:
    o.lines[0].write({'price_unit': before + 1}); env.flush_all(); after = o.lines[0].price_unit
    record('H4', 'a paid/done POS order line can be edited afterwards (even after its session is closed)', 'FAIL' if after != before else 'PASS', f'order {o.name} state={o.state} session={o.session_id.state}: price_unit {before} -> {after}; amount_total={o.amount_total}')
except Exception as e: record('H4', 'a paid/done POS order line can be edited afterwards', 'PASS', f'{type(e).__name__}: {str(e)[:150]}')
env.cr.rollback()
m = M.search([('state', '=', 'done'), ('location_dest_id.usage', '=', 'customer'), ('value', '>', 0)], limit=1)
v0 = m.value
n0 = env['account.move'].search_count([])
try:
    m.value_manual = v0 + 100; env.flush_all(); m.invalidate_recordset()
    record('H5', 'value of a completed stock move (cost of a past sale) can be changed by a user afterwards', 'FAIL' if m.value != v0 else 'PASS', f'{m.reference}: value {v0} -> {m.value}; account moves created={env["account.move"].search_count([])-n0}')
except Exception as e: record('H5', 'value of a completed stock move can be changed afterwards', 'PASS', f'{type(e).__name__}: {str(e)[:150]}')
env.cr.rollback()
record('H6', 'hash chain detects direct database tampering (integrity check)', 'NOT TESTED', 'Odoo exposes an integrity report in the UI; not exercised in F-1')
