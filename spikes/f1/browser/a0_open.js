const { chromium } = require('playwright');
(async () => {
  const b = await chromium.launch(); const ctx = await b.newContext({ viewport: { width: 1366, height: 768 } }); const p = await ctx.newPage();
  await p.goto('http://127.0.0.1:8069/web/login'); await p.fill('input[name=login]', 'admin'); await p.fill('input[name=password]', 'admin'); await p.click('button[type=submit]');
  await p.waitForTimeout(4000); console.log('after login url', p.url());
  await p.goto('http://127.0.0.1:8069/pos/ui?config_id=1', { waitUntil: 'load', timeout: 180000 }).catch(e => console.log('goto', e.message));
  await p.waitForTimeout(25000); console.log('pos url', p.url(), 'title', await p.title());
  await p.screenshot({ path: 'shots/a0.png' });
  console.log('BODY', (await p.evaluate(() => document.body.innerText)).replace(/\s+/g, ' ').slice(0, 400));
  const sw = await p.evaluate(async () => (await navigator.serviceWorker?.getRegistrations?.() || []).map(r => r.scope));
  console.log('service workers', JSON.stringify(sw));
  const dbs = await p.evaluate(async () => (indexedDB.databases ? (await indexedDB.databases()).map(d => d.name) : 'n/a')); console.log('indexedDB', JSON.stringify(dbs));
  await b.close();
})();
