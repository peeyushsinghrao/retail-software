// Back-office tests, driven through a real browser against the sample shop.
// They prove the screens behave and are honest about what a figure is; the arithmetic itself
// is proved by kosh-store's own tests.

import { expect, test } from '@playwright/test';

const go = (page: import('@playwright/test').Page, tab: string) => page.getByRole('button', { name: new RegExp(`^${tab}`) }).click();

test.beforeEach(async ({ page }) => {
  await page.goto('/');
});

test('today shows sales, profit and tax as separate figures', async ({ page }) => {
  await expect(page.getByTestId('card-sales')).toContainText('₹48,216.50'); // Indian digit grouping
  await expect(page.getByTestId('card-gross-profit')).toBeVisible();
  await expect(page.getByTestId('card-tax-collected')).toBeVisible();
  // gross profit is not takings
  const sales = await page.getByTestId('card-sales').innerText();
  const profit = await page.getByTestId('card-gross-profit').innerText();
  expect(sales).not.toBe(profit);
});

test('every headline figure says how it was arrived at', async ({ page }) => {
  await expect(page.locator('.card .basis').first()).toBeVisible();
  const n = await page.locator('.card').count();
  const labelled = await page.locator('.card .basis').count();
  expect(labelled, 'each card carries a basis label').toBeGreaterThanOrEqual(n);
});

test('unconfirmed UPI is flagged rather than counted as received', async ({ page }) => {
  await expect(page.getByText('Not confirmed')).toBeVisible();
});

test('the needs-you list shows each item with what to do about it', async ({ page }) => {
  await go(page, 'Needs you');
  await expect(page.getByRole('heading', { name: 'Tur Dal is 2.5 kg below zero' }).or(page.getByText('Tur Dal is 2.5 kg below zero'))).toBeVisible();
  await expect(page.getByText(/did not match its own lines/)).toBeVisible();
  // each item says what to do about it, in plain words
  await expect(page.getByText('Count the shelf, then record what you found.')).toBeVisible();
});

test('resolving a variance asks what happened and clears it', async ({ page }) => {
  page.on('dialog', (d) => d.accept('Counted 0; sold before receiving the stock.'));
  await go(page, 'Needs you');
  await page.getByRole('button', { name: 'Resolve' }).click();
  await expect(page.getByText('Tur Dal is 2.5 kg below zero')).toBeHidden();
  // and the badge on the tab goes down with it
  await expect(page.getByRole('button', { name: /^Needs you/ })).toContainText('3');
});

test('stock flags negative and low items and says when there is not enough history', async ({ page }) => {
  await go(page, 'Stock');
  await expect(page.getByText('below zero')).toBeVisible();
  await expect(page.getByText('reorder').first()).toBeVisible();
  await expect(page.getByText('not enough history')).toBeVisible();
  // loose goods read in kilograms, not grams
  await expect(page.getByText('-2.500 kg')).toBeVisible();
});

test('stock search narrows the list', async ({ page }) => {
  await go(page, 'Stock');
  await page.getByLabel('Find an item').fill('rice');
  await expect(page.getByRole('cell', { name: 'Basmati Rice 5 kg' })).toBeVisible();
  await expect(page.getByRole('cell', { name: 'Biscuits 800 g' })).toBeHidden();
  await page.getByLabel('Find an item').fill('zzz');
  await expect(page.getByText('No items match')).toBeVisible();
});

test('khata totals what is owed and marks anyone over their limit', async ({ page }) => {
  await go(page, 'Khata');
  await expect(page.getByText('₹2,195.00 is owed across 3 customers')).toBeVisible();
  await expect(page.getByText('over limit')).toBeVisible();
});

test('the GST page says plainly that it is not certified', async ({ page }) => {
  await go(page, 'GST');
  const notice = page.getByTestId('gst-notice');
  await expect(notice).toContainText('Not reviewed by a qualified accountant');
  await expect(notice).toContainText('not filed with any authority');
});

test('a product with no HSN is called out and blocks the claim of readiness', async ({ page }) => {
  await go(page, 'GST');
  await expect(page.getByText('needs a code')).toBeVisible();
  await expect(page.getByText(/cannot be filed until they do/)).toBeVisible();
  await expect(page.getByText(/will not guess a code/)).toBeVisible();
});

test('the books show a balanced trial balance and no alarm', async ({ page }) => {
  await go(page, 'Books');
  await expect(page.getByTestId('tb-debit')).toHaveText('₹91,107.50');
  await expect(page.getByTestId('tb-credit')).toHaveText('₹91,107.50');
  await expect(page.getByText(/books do not balance/)).toBeHidden();
});

test('an unbalanced trial balance raises a loud warning', async ({ page }) => {
  await page.evaluate(() => {
    const api = window.__KOSH_ADMIN_API__!;
    api.trialBalance = async () => [
      { account: 'cash', name: 'Cash in hand', debit: 100000, credit: 0 },
      { account: 'sales', name: 'Sales', debit: 0, credit: 99000 },
    ];
  });
  await go(page, 'Books');
  const alert = page.getByRole('alert');
  await expect(alert).toContainText('books do not balance');
  await expect(alert).toContainText('Do not file anything');
});

test('a failed load says nothing changed and what to try', async ({ page }) => {
  await page.evaluate(() => {
    window.__KOSH_ADMIN_API__!.khata = async () => {
      throw new Error('the gateway did not answer');
    };
  });
  await go(page, 'Khata');
  await expect(page.getByRole('alert')).toContainText('the gateway did not answer');
  await expect(page.getByRole('alert')).toContainText('Nothing has been changed');
});

test('it is usable on a phone', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 800 });
  await page.goto('/');
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1);
  expect(overflow, 'the page must not scroll sideways on a phone').toBe(false);
  await expect(page.getByTestId('card-sales')).toBeVisible();
});
