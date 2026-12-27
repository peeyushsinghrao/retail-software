const L = require('./lib'); const fs = require('fs'); const { execSync } = require('child_process');
const log = (k, v) => console.log(k.padEnd(10), typeof v === 'string' ? v : JSON.stringify(v));
(async () => {
  fs.rmSync('/tmp/f1-profile', { recursive: true, force: true });
  let { ctx, p } = await L.launch('/tmp/f1-profile'); await L.login(p); await L.openPos(p); await L.ensureOpen(p);
  const base = +L.q('select count(*) from pos_order'); log('BASE', 'server orders before test: ' + base);
  // online order to prove baseline sync
  await L.addProduct(p, 'Salt 1kg'); await L.payCash(p); log('ONLINE1', 'text: ' + (await L.txt(p)).slice(0, 120)); await L.nextOrder(p); await p.waitForTimeout(4000);
  log('ONLINE1', 'server orders: ' + (+L.q('select count(*) from pos_order') - base) + ' (expect 1)');
  // go offline, sell two orders
  await ctx.setOffline(true); await p.waitForTimeout(2000);
  for (const name of ['Rice 5kg', 'Sunflower Oil 1L']) { await L.addProduct(p, name); await L.payCash(p); const t = await L.txt(p); log('OFFLINE', name + ' -> ' + t.slice(0, 110)); await p.screenshot({ path: '../shots/a3_offline_' + name.split(' ')[0] + '.png' }); await L.nextOrder(p); }
  await p.waitForTimeout(3000); log('OFFLINE', 'server orders: ' + (+L.q('select count(*) from pos_order') - base) + ' (expect still 1: two offline sales unsynced)');
  log('IDB', await L.idb(p));
  const idbKeysBefore = await L.idb(p);
  // reload while offline
  let reloadOk = true; try { await p.reload({ waitUntil: 'load', timeout: 40000 }); await p.waitForTimeout(12000); } catch (e) { reloadOk = false; log('RELOAD', 'error: ' + e.message.slice(0, 120)); }
  const tr = reloadOk ? await L.txt(p) : ''; log('RELOAD', 'offline reload ok=' + reloadOk + ' text=' + tr.slice(0, 160)); await p.screenshot({ path: '../shots/a3_reload_offline.png' });
  log('IDB', await L.idb(p));
  // crash: kill -9 the browser
  try { execSync("pkill -9 -f 'f1-profile'"); } catch (e) {} await new Promise(r => setTimeout(r, 2500)); log('CRASH', 'browser killed with SIGKILL while offline');
  await ctx.close().catch(() => {});
  // reopen same profile, still offline
  ({ ctx, p } = await L.launch('/tmp/f1-profile')); await ctx.setOffline(true);
  let reopenOk = true; try { await p.goto('http://127.0.0.1:8069/pos/ui?config_id=1', { waitUntil: 'load', timeout: 40000 }); await p.waitForTimeout(12000); } catch (e) { reopenOk = false; log('REOPEN', 'error: ' + e.message.slice(0, 120)); }
  log('REOPEN', 'offline reopen ok=' + reopenOk + ' text=' + (reopenOk ? (await L.txt(p)).slice(0, 200) : '')); await p.screenshot({ path: '../shots/a3_reopen_offline.png' });
  if (reopenOk) log('IDB', await L.idb(p));
  // reconnect
  await ctx.setOffline(false); await p.waitForTimeout(500);
  try { await p.goto('http://127.0.0.1:8069/pos/ui?config_id=1', { waitUntil: 'load', timeout: 120000 }); await p.waitForTimeout(25000); } catch (e) { log('RECONNECT', 'error ' + e.message.slice(0, 100)); }
  log('RECONNECT', 'text: ' + (await L.txt(p)).slice(0, 200)); await p.screenshot({ path: '../shots/a3_reconnect.png' });
  await p.waitForTimeout(20000);
  log('FINAL', 'server orders created during test: ' + (+L.q('select count(*) from pos_order') - base) + ' (expect 3 if nothing lost)');
  log('FINAL', L.q("select string_agg(name || ':' || state || ':' || amount_total, ' | ' order by id) from pos_order where id > (select coalesce(max(id),0)-6 from pos_order)"));
  log('FINAL', 'uuid duplicates: ' + L.q("select count(*) from (select uuid from pos_order group by uuid having count(*) > 1) x"));
  await ctx.close().catch(() => {});
})();
