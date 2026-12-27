// Screenshots design/mockups/*.html with the pre-installed Chromium. Usage: node tools/shoot_mockups.js <outdir> [scale]
const { chromium } = require('playwright'); const path = require('path'); const fs = require('fs');
(async () => {
  const dir = path.resolve(__dirname, '../design/mockups'); const out = process.argv[2]; const scale = +(process.argv[3] || 1);
  fs.mkdirSync(out, { recursive: true });
  const b = await chromium.launch(); const jobs = [['pos',1366,768],['tender',1366,768],['return',1366,768],['dayclose',1366,768],['sync',1366,768],['dashboard',1440,900]];
  for (const theme of ['light','dark']) for (const [n,w,h] of jobs) {
    if (theme==='dark' && !['pos','dashboard'].includes(n)) continue;
    const p = await b.newPage({ viewport:{width:w,height:h}, deviceScaleFactor: scale });
    await p.goto('file://'+dir+'/'+n+'.html?theme='+theme); await p.evaluate(()=>document.fonts.ready); await p.waitForTimeout(200);
    await p.screenshot({ path: path.join(out, `${n}-${theme}.png`), fullPage: true }); await p.close();
  }
  await b.close();
})();
