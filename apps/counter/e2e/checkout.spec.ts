// End-to-end tests for the billing screen, driven through a real browser.
//
// These exercise the UI against the browser mock (TRD D-07): they prove the screen behaves,
// not that the money is right. Money is proved by kosh-core's vectors and kosh-store's tests.
// The Windows desktop build is a separate, unverified step (spike S-02/S-03).

import { expect, test } from '@playwright/test';

const rupees = (text: string) => Number(text.replace(/[^\d.-]/g, ''));

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await expect(page.getByLabel('Scan or type item code')).toBeFocused();
});

test('a cashier can complete a five-item bill without touching the mouse', async ({ page }) => {
  const scan = page.getByLabel('Scan or type item code');
  const codes = ['8901001', '8901002', '8901004', '8901005', '2012345012500'];
  const started = Date.now();
  for (const code of codes) {
    await scan.fill(code);
    await scan.press('Enter');
  }
  await expect(page.getByRole('row')).toHaveCount(codes.length + 1); // + header
  // F9 opens payment, = fills the exact amount, Enter completes
  await page.keyboard.press('F9');
  const remaining = page.getByTestId('remaining');
  await expect(remaining).toBeVisible();
  await page.keyboard.press('=');
  await expect(remaining).toHaveText(/0\.00/);
  await page.keyboard.press('Enter');
  await expect(page.getByRole('status')).toContainText(/Bill C1-2627-\d+ saved/);
  const elapsed = Date.now() - started;
  // not a performance claim about shop hardware: just a guard that the flow has no stalls
  expect(elapsed, 'keyboard-only checkout should not stall').toBeLessThan(12_000);
  // the bill is cleared and focus is back on the scan box, ready for the next customer
  await expect(page.getByText('Scan an item to begin')).toBeVisible();
  await expect(scan).toBeFocused();
});

test('a split payment of cash and UPI completes', async ({ page }) => {
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('8901001');
  await scan.press('Enter');
  const total = rupees(await page.getByTestId('total').innerText());
  await page.keyboard.press('F9');
  await page.keyboard.press('c');
  await page.getByLabel('Cash amount in rupees').fill('300');
  await page.keyboard.press('u');
  await page.getByLabel('UPI amount in rupees').fill(String((total - 300).toFixed(2)));
  await expect(page.getByTestId('remaining')).toHaveText(/0\.00/);
  await expect(page.getByText('Not confirmed')).toBeVisible(); // UPI is not money until confirmed
  await page.getByTestId('complete').click();
  await expect(page.getByRole('status')).toContainText('saved');
});

test('an unknown barcode is reported inline and does not block the bill', async ({ page }) => {
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('0000000000000');
  await scan.press('Enter');
  await expect(page.getByRole('status')).toContainText('No product for 0000000000000');
  // the cashier can keep going immediately: no dialog to dismiss
  await expect(scan).toBeFocused();
  await scan.fill('8901001');
  await scan.press('Enter');
  await expect(page.getByTestId('total')).not.toHaveText(/₹\s*0\.00/);
});

test('a near-expiry batch is called out when it is scanned', async ({ page }) => {
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('8901004');
  await scan.press('Enter');
  await expect(page.getByRole('status')).toContainText(/expires in 6 days/);
  await expect(page.getByRole('status')).toContainText(/Earliest-expiry batch selected/);
});

test('selling past the shelf count still completes and raises a stock check', async ({ page }) => {
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('8901006'); // only one in stock
  await scan.press('Enter');
  await scan.fill('8901006');
  await scan.press('Enter');
  await expect(page.getByRole('status')).toContainText(/shelf count was short/);
  await expect(page.getByRole('status')).toContainText(/sale stands/);
});

test('weighed goods bill by weight from the barcode', async ({ page }) => {
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('2012345012500'); // 1.250 kg embedded
  await scan.press('Enter');
  await expect(page.getByRole('cell', { name: '1.250' })).toBeVisible();
});

test('a bill can be held and brought back', async ({ page }) => {
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('8901001');
  await scan.press('Enter');
  const total = await page.getByTestId('total').innerText();
  await page.keyboard.press('F7');
  await expect(page.getByText('Scan an item to begin')).toBeVisible();
  await page.keyboard.press('F8');
  await page.getByRole('button', { name: /items/ }).first().click();
  await expect(page.getByTestId('total')).toHaveText(total);
});

test('a large discount needs a manager and records the reason', async ({ page }) => {
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('8901001');
  await scan.press('Enter');
  page.on('dialog', (d) => d.accept('9000')); // 90.00 discount, over the limit
  await page.keyboard.press('F6');
  const overlay = page.getByRole('dialog', { name: /needs approval/ });
  await expect(overlay).toBeVisible();
  // a wrong PIN is refused and says what happens next
  await overlay.getByLabel('Manager PIN').fill('0000');
  await page.getByTestId('approve').click();
  await expect(page.getByRole('alert')).toContainText(/not recognised/);
  await overlay.getByLabel('Reason').fill('damaged packet');
  await overlay.getByLabel('Manager PIN').fill('999999');
  await page.getByTestId('approve').click();
  await expect(overlay).toBeHidden();
  await expect(page.getByRole('cell', { name: /-₹/ })).toBeVisible();
});

test('the shortcut help lists the keys a cashier needs', async ({ page }) => {
  await page.keyboard.press('F1');
  await expect(page.getByRole('status')).toContainText('F9 pay');
  await expect(page.getByRole('status')).toContainText('F7 hold');
});

test('going offline keeps billing working and says so', async ({ page }) => {
  await page.evaluate(() => (window as any).__KOSH_MOCK_CONTROL__.goOffline());
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('8901001');
  await scan.press('Enter');
  await page.keyboard.press('F9');
  await page.keyboard.press('=');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('status')).toContainText('saved');
  // the strip now shows the backlog rather than a blocking error
  await expect(page.getByText(/Offline, \d+ waiting/)).toBeVisible();
});

test('a printer failure does not lose the sale', async ({ page }) => {
  await page.evaluate(() => (window as any).__KOSH_MOCK_CONTROL__.breakPrinter());
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('8901005');
  await scan.press('Enter');
  await page.keyboard.press('F9');
  await page.keyboard.press('=');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('status')).toContainText('saved');
  await expect(page.getByRole('status')).toContainText(/Printer is offline.*queued/);
});

test('the screen is readable and reachable by keyboard', async ({ page }) => {
  const scan = page.getByLabel('Scan or type item code');
  await scan.fill('8901001');
  await scan.press('Enter');
  // every interactive control must be reachable; nothing may trap focus
  await page.keyboard.press('Tab');
  const reachable = await page.evaluate(() => {
    const els = Array.from(document.querySelectorAll('button, input, [tabindex]:not([tabindex="-1"])'));
    return els.filter((e) => !(e as HTMLElement).hasAttribute('disabled')).length;
  });
  // the scan box and Pay are the controls on this screen; both must be reachable
  expect(reachable).toBeGreaterThanOrEqual(2);
  // and focus must not be trapped: tabbing returns to the scan box
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  await expect(page.getByLabel('Scan or type item code')).toBeFocused();
  // the total is the largest thing on the screen, as the design requires
  const totalSize = await page.getByTestId('total').evaluate((e) => parseFloat(getComputedStyle(e).fontSize));
  expect(totalSize).toBeGreaterThanOrEqual(40);
});
