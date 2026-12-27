const { chromium } = require('playwright');
exports.launch = async (userDir) => {
  const ctx = await chromium.launchPersistentContext(userDir, { viewport: { width: 1366, height: 768 }, headless: true });
  const p = ctx.pages()[0] || await ctx.newPage(); return { ctx, p };
};
exports.login = async (p) => {
  await p.goto('http://127.0.0.1:8069/web/login'); await p.fill('input[name=login]', 'admin'); await p.fill('input[name=password]', 'admin'); await p.click('button[type=submit]'); await p.waitForTimeout(4000);
};
exports.openPos = async (p) => { await p.goto('http://127.0.0.1:8069/pos/ui?config_id=1', { waitUntil: 'load', timeout: 180000 }); await p.waitForTimeout(15000); };
exports.txt = async (p) => (await p.evaluate(() => document.body.innerText)).replace(/\s+/g, ' ');
exports.ensureOpen = async (p) => {
  const t = await exports.txt(p);
  if (/Opening Control/i.test(t)) { await p.getByRole('button', { name: /open register/i }).last().click(); await p.waitForTimeout(5000); }
  else if (/Open Register/.test(t) && !/Payment/.test(t)) { await p.getByRole('button', { name: /open register/i }).first().click(); await p.waitForTimeout(4000); if (/Opening Control/i.test(await exports.txt(p))) { await p.getByRole('button', { name: /open register/i }).last().click(); await p.waitForTimeout(5000); } }
};
exports.addProduct = async (p, name) => { await p.locator('article, .product', { hasText: name }).first().click({ timeout: 15000 }); await p.waitForTimeout(700); };
exports.payCash = async (p, pmName = /Cash/) => {
  await p.getByRole('button', { name: /^payment$/i }).first().click(); await p.waitForTimeout(1500);
  await p.locator('.paymentmethod, button', { hasText: pmName }).first().click(); await p.waitForTimeout(800);
  await p.getByRole('button', { name: /validate/i }).first().click(); await p.waitForTimeout(3000);
};
const { execSync } = require('child_process');
exports.q = (sql) => execSync(`PGPASSWORD=f1spike psql -h localhost -U odoo_f1 -d f1_d -tAc "${sql}"`).toString().trim();
exports.dismiss = async (p) => { const b = p.getByRole('button', { name: /continue with limited functionality/i }).first(); if (await b.count()) { await b.click().catch(()=>{}); await p.waitForTimeout(800); } };
exports.nextOrder = async (p) => { await exports.dismiss(p); const b = p.getByRole('button', { name: /new order/i }).first(); if (await b.count()) { await b.click(); await p.waitForTimeout(1500); } };
exports.idb = async (p) => p.evaluate(async () => { const out = {}; const dbs = (await indexedDB.databases()).filter(d => d.name.startsWith('point-of-sale')); for (const d of dbs) { await new Promise(res => { const r = indexedDB.open(d.name); r.onsuccess = () => { const db = r.result; const names = [...db.objectStoreNames]; const o = {}; let n = names.length; if (!n) { res(); return; } names.forEach(nm => { const t = db.transaction(nm).objectStore(nm).count(); t.onsuccess = () => { o[nm] = t.result; if (--n === 0) { out[d.name] = o; db.close(); res(); } }; }); }; r.onerror = () => res(); }); } return out; }).then(o => Object.fromEntries(Object.entries(o).map(([k, v]) => [k, { 'pos.order': v['pos.order'], 'pos.payment': v['pos.payment'], 'pos.order.line': v['pos.order.line'] }]))).catch(e => 'IDB unavailable: ' + e.message.slice(0, 80));
