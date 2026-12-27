// The one place the UI talks to the counter's Rust side.
//
// In the desktop app these calls go to Tauri commands over IPC. In a browser (development and
// the end-to-end tests) a mock implements the same interface against an in-memory shop, so the
// screens can be exercised without Windows. Nothing else in the UI knows which is in use.

export type Chip = 'ok' | 'warn' | 'bad';

export interface CartLineView {
  lineNo: number;
  productId: string;
  name: string;
  hindi?: string;
  qtyBase: number;
  factor: number;
  unitPrice: number;
  discount: number;
  taxable: number;
  tax: number;
  total: number;
  batch?: string;
  expiresInDays?: number;
  shortBy?: number;
}

export interface CartView {
  lines: CartLineView[];
  itemCount: number;
  unitCount: number;
  discount: number;
  tax: number;
  roundOff: number;
  total: number;
  customer?: { id: string; name: string; owes: number; limit: number };
}

export interface SaleResult {
  saleId: string;
  invoiceNo: string;
  total: number;
  change: number;
  printQueued: boolean;
}

export interface HeldBill {
  id: string;
  at: string;
  items: number;
  total: number;
  note?: string;
}

export interface Status {
  store: string;
  counter: string;
  user: string;
  shiftOpenMinutes: number;
  online: boolean;
  pendingEvents: number;
  oldestPendingMinutes: number;
  printer: Chip;
  scale: { state: Chip; reading?: string };
  heldCount: number;
}

export interface ShiftClose {
  expected: number;
  counted: number;
  variance: number;
  byTender: [string, number][];
  blockers: string[];
}

export interface Approval {
  action: string;
  amount?: number;
  reasons: string[];
}

export interface CounterApi {
  status(): Promise<Status>;
  scan(code: string): Promise<{ ok: boolean; message?: string; cart: CartView }>;
  search(term: string): Promise<{ id: string; name: string; price: number }[]>;
  addProduct(productId: string, qtyBase?: number): Promise<CartView>;
  setQty(lineNo: number, qtyBase: number): Promise<CartView>;
  removeLine(lineNo: number): Promise<CartView>;
  setDiscount(lineNo: number | 'bill', amount: number, approvedBy?: string): Promise<CartView>;
  attachCustomer(id: string | null): Promise<CartView>;
  hold(note?: string): Promise<CartView>;
  heldBills(): Promise<HeldBill[]>;
  recall(id: string): Promise<CartView>;
  pay(tenders: { kind: string; amount: number; reference?: string }[]): Promise<SaleResult>;
  cart(): Promise<CartView>;
  shiftClose(counted: number): Promise<ShiftClose>;
  approve(pin: string, approval: Approval): Promise<{ ok: boolean; user?: string; message?: string }>;
  reprintLast(): Promise<{ ok: boolean; message: string }>;
}

declare global {
  interface Window {
    __TAURI__?: { core: { invoke: (cmd: string, args?: unknown) => Promise<unknown> } };
    __KOSH_API__?: CounterApi;
  }
}

/** Tauri-backed implementation: every method is one command on the Rust side. */
function tauriApi(): CounterApi {
  const call = <T,>(cmd: string, args?: unknown) => window.__TAURI__!.core.invoke(cmd, args) as Promise<T>;
  return {
    status: () => call('status'),
    scan: (code) => call('scan', { code }),
    search: (term) => call('search', { term }),
    addProduct: (productId, qtyBase) => call('add_product', { productId, qtyBase }),
    setQty: (lineNo, qtyBase) => call('set_qty', { lineNo, qtyBase }),
    removeLine: (lineNo) => call('remove_line', { lineNo }),
    setDiscount: (lineNo, amount, approvedBy) => call('set_discount', { lineNo, amount, approvedBy }),
    attachCustomer: (id) => call('attach_customer', { id }),
    hold: (note) => call('hold', { note }),
    heldBills: () => call('held_bills'),
    recall: (id) => call('recall', { id }),
    pay: (tenders) => call('pay', { tenders }),
    cart: () => call('cart'),
    shiftClose: (counted) => call('shift_close', { counted }),
    approve: (pin, approval) => call('approve', { pin, approval }),
    reprintLast: () => call('reprint_last'),
  };
}

/** Chosen once at start-up: real app or test double. */
export function api(): CounterApi {
  if (window.__KOSH_API__) return window.__KOSH_API__;
  if (window.__TAURI__) return tauriApi();
  throw new Error('No counter backend available. Open the desktop app, or load the browser mock.');
}

/** Paise to the string a customer reads: ₹ 1,23,456.78 */
export function inr(paise: number): string {
  const neg = paise < 0;
  const a = Math.abs(paise);
  const r = Math.floor(a / 100);
  const p = a % 100;
  let s = String(r);
  if (s.length > 3) {
    const head = s.slice(0, -3);
    const tail = s.slice(-3);
    const parts: string[] = [];
    let i = head.length;
    while (i > 0) {
      const start = Math.max(0, i - 2);
      parts.unshift(head.slice(start, i));
      i = start;
    }
    s = `${parts.join(',')},${tail}`;
  }
  return `${neg ? '-' : ''}₹\u202f${s}.${String(p).padStart(2, '0')}`;
}

/** Quantity for display: 1250 base units with factor 1000 reads "1.250". */
export function qty(qtyBase: number, factor: number): string {
  if (factor <= 1) return String(qtyBase);
  const neg = qtyBase < 0;
  const a = Math.abs(qtyBase);
  const whole = Math.floor(a / factor);
  const frac = String(Math.round(((a % factor) / factor) * 1000)).padStart(3, '0');
  return `${neg ? '-' : ''}${whole}.${frac}`;
}
