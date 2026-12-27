const L = require('./lib'); const fs = require('fs');
(async () => {
  fs.rmSync('/tmp/f1-profile', { recursive: true, force: true });
  const { ctx, p } = await L.launch('/tmp/f1-profile'); await L.login(p); await L.openPos(p);
  console.log('1', (await L.txt(p)).slice(0, 200));
  const openBtn = p.getByRole('button', { name: /open register/i }).first(); if (await openBtn.count()) { await openBtn.click(); await p.waitForTimeout(6000); }
  console.log('2', (await L.txt(p)).slice(0, 300)); await p.screenshot({ path: '../shots/a1_after_open.png' });
  const btns = await p.evaluate(() => [...document.querySelectorAll('button')].map(b => b.innerText.trim()).filter(Boolean).slice(0, 30)); console.log('BUTTONS', JSON.stringify(btns));
  await ctx.close();
})();
