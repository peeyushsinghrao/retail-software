# KoshOS Counter

The till. A Tauri (Rust) shell around a React screen; the Rust side owns the database, the
rules and the hardware, and the screen only draws what it is given.

## What is verified, and where

| Part | Verified | How |
|---|---|---|
| Billing screen behaviour | **Yes, here** | 12 end-to-end tests in a real browser (`npx playwright test`), against the mock bridge |
| Money, tax, costing | **Yes, here** | `kosh-core` golden vectors (457) and `kosh-store` tests; the UI never computes money |
| Crash safety | **Yes, here** | 1,000 SIGKILL runs in `kosh-store` |
| Tauri shell (`src-tauri`) | **No** | needs GTK/WebKit on Linux, which this environment lacks. Built and linted by the Windows CI job. **Treat it as unverified until that job has run.** |
| Windows installer, WebView2 | **No** | spike S-02 |
| Real printer, scale, drawer | **No** | spikes S-05, S-06; `kosh-hw` is tested against byte streams and a virtual printer only |

## Running it

```bash
npm install
npm run dev          # the screen alone, with the mock bridge (no database)
npx playwright test  # the end-to-end suite
npm run build        # production bundle
```

The desktop app is built on Windows:

```bash
cargo build --manifest-path src-tauri/Cargo.toml --release
```

`KOSH_DATA_DIR`, `KOSH_TENANT` and `KOSH_DEVICE` override where the database lives and which
tenant and counter this machine is.

## The mock bridge

`src/lib/mockBackend.ts` stands in for the Rust side in a browser. It is **not** a second
implementation of the rules: its prices and tax are rough and exist only to drive the screens.
Nothing it produces is evidence about the product's arithmetic.
