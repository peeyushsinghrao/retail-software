# KoshOS back office

The owner's screens: Today, Needs you, Stock, Khata, GST, Books. Works in a browser and on a
phone-width screen.

```bash
npm install
npm run dev            # against the built-in sample shop
npx playwright test    # 14 browser tests (builds first, so never runs a stale bundle)
```

## Honesty rules the screens follow

- **Every figure says how it was arrived at**: counted, estimate, or projection. An owner
  ordering stock must not mistake a forecast for a fact.
- **Gross profit is never shown as takings.** Sales without tax, less cost, is its own figure.
- **Unconfirmed UPI and card payments are flagged**, not counted as received.
- **The GST page says it is not certified**, in the page itself, not a footnote.
- **A missing HSN code is shown, not guessed**, and the page says the return cannot be filed.
- **An unbalanced trial balance raises a loud warning** and tells the owner not to file.

## What is not built

It reads from a data source behind `AdminApi`. The sample shop (`src/lib/mockAdmin.ts`) is
made-up data. The gateway endpoints it calls (`/v1/daybook`, `/v1/stock`, `/v1/khata`,
`/v1/gst`, `/v1/pl`, `/v1/trial-balance`, `/v1/attention`) are **not implemented yet**: the
gateway currently serves `/v1/today`, `/v1/changes` and the device routes. There is no
sign-in. Until both exist this cannot show a real shop's numbers.
