import { chromium } from 'playwright';
const b = await chromium.launch({ executablePath: '/opt/pw-browsers/chromium', args: ['--no-sandbox'] });
const p = await (await b.newContext({ viewport: { width: 1366, height: 768 }, deviceScaleFactor: 2 })).newPage();
await p.goto('http://127.0.0.1:4173/');
const scan = p.getByLabel('Scan or type item code');
for (const c of ['8901001', '8901002', '2012345012500', '8901004']) { await scan.fill(c); await scan.press('Enter'); }
await p.waitForTimeout(400);
await p.screenshot({ path: 'e2e/shot-pos.png' });
await p.keyboard.press('F9');
await p.waitForTimeout(300);
await p.getByLabel('Cash amount in rupees').fill('500');
await p.waitForTimeout(200);
await p.screenshot({ path: 'e2e/shot-tender.png' });
await b.close();
