const L = require('./lib'); const fs = require('fs');
(async () => {
  fs.rmSync('/tmp/f1-profile', { recursive: true, force: true });
  const { ctx, p } = await L.launch('/tmp/f1-profile'); await L.login(p); await L.openPos(p); await L.ensureOpen(p);
  console.log('A', (await L.txt(p)).slice(0, 160)); await L.addProduct(p, 'Rice 5kg'); await p.screenshot({ path: '../shots/a2_cart.png' });
  console.log('B', (await L.txt(p)).slice(0, 260));
  await p.getByRole('button', { name: /^payment$/i }).first().click(); await p.waitForTimeout(1500); await p.screenshot({ path: '../shots/a2_pay.png' });
  console.log('C', (await L.txt(p)).slice(0, 300)); await ctx.close();
})();
