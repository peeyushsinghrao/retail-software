// A stand-in for the Rust counter, used in the browser for development and end-to-end tests.
//
// It is deliberately NOT a second implementation of the rules: prices, tax and rounding here
// are simple and only good enough to drive the screens. The real arithmetic lives in
// kosh-core and is proved by its own vectors. Anything this mock asserts about money is not
// evidence about the product.

import type { CartView, CartLineView, CounterApi, HeldBill, SaleResult, Status } from './api';

interface Product {
  id: string;
  name: string;
  hindi?: string;
  barcode: string;
  price: number;
  factor: number;
  rateBps: number;
  stock: number;
  batch?: string;
  expiresInDays?: number;
}

const CATALOGUE: Product[] = [
  { id: 'P_RICE', name: 'Basmati Rice 5 kg', hindi: 'बासमती चावल', barcode: '8901001', price: 52000, factor: 1, rateBps: 500, stock: 40 },
  { id: 'P_OIL', name: 'Sunflower Oil 1 L', hindi: 'सूरजमुखी तेल', barcode: '8901002', price: 14800, factor: 1, rateBps: 500, stock: 60 },
  { id: 'P_DAL', name: 'Tur Dal (loose)', hindi: 'तुअर दाल', barcode: '2012345012500', price: 14200, factor: 1000, rateBps: 0, stock: 50000 },
  { id: 'P_BISC', name: 'Biscuits 800 g', hindi: 'बिस्कुट', barcode: '8901004', price: 8000, factor: 1, rateBps: 1800, stock: 25, batch: 'B2412', expiresInDays: 6 },
  { id: 'P_SALT', name: 'Iodised Salt 1 kg', hindi: 'नमक', barcode: '8901005', price: 2800, factor: 1, rateBps: 0, stock: 80 },
  { id: 'P_LAST', name: 'Last Unit Item', barcode: '8901006', price: 10000, factor: 1, rateBps: 1800, stock: 1 },
];

const roundToRupee = (p: number) => Math.round(p / 100) * 100;

export function installMockBackend(options: { online?: boolean; printer?: 'ok' | 'bad' } = {}) {
  let lines: (CartLineView & { stockLeft: number })[] = [];
  let customer: CartView['customer'] | undefined;
  let held: { id: string; at: string; lines: typeof lines; note?: string }[] = [];
  let online = options.online ?? true;
  let printer: 'ok' | 'bad' = options.printer ?? 'ok';
  let invoiceSeq = 124;
  let pending = 0;
  let lastSale: SaleResult | null = null;

  const inCart = (productId: string, exceptIndex = -1) =>
    lines.reduce((a, l, i) => (l.productId === productId && i !== exceptIndex ? a + l.qtyBase : a), 0);

  const priceLine = (p: Product, qtyBase: number, discount: number, exceptIndex = -1): CartLineView & { stockLeft: number } => {
    const amount = Math.round((p.price * qtyBase) / p.factor);
    const net = amount - discount;
    const taxable = Math.round((net * 10000) / (10000 + p.rateBps));
    return {
      lineNo: 0,
      productId: p.id,
      name: p.name,
      hindi: p.hindi,
      qtyBase,
      factor: p.factor,
      unitPrice: p.price,
      discount,
      taxable,
      tax: net - taxable,
      total: net,
      batch: p.batch,
      expiresInDays: p.expiresInDays,
      stockLeft: p.stock - inCart(p.id, exceptIndex) - qtyBase,
    };
  };

  const renumber = () => lines.forEach((l, i) => (l.lineNo = i + 1));

  const view = (): CartView => {
    renumber();
    const subtotal = lines.reduce((a, l) => a + l.total, 0);
    const total = roundToRupee(subtotal);
    return {
      lines: lines.map(({ stockLeft: _s, ...l }) => l),
      itemCount: lines.length,
      unitCount: lines.reduce((a, l) => a + (l.factor > 1 ? 1 : l.qtyBase), 0),
      discount: lines.reduce((a, l) => a + l.discount, 0),
      tax: lines.reduce((a, l) => a + l.tax, 0),
      roundOff: total - subtotal,
      total,
      customer,
    };
  };

  const api: CounterApi = {
    async status(): Promise<Status> {
      return {
        store: 'Sample Mart',
        counter: 'Counter 1',
        user: 'Ramesh',
        shiftOpenMinutes: 192,
        online,
        pendingEvents: pending,
        oldestPendingMinutes: pending ? 9 : 0,
        printer,
        scale: { state: 'ok', reading: '0.000 kg stable' },
        heldCount: held.length,
      };
    },
    async scan(code) {
      const p = CATALOGUE.find((x) => x.barcode === code || code.startsWith(x.barcode));
      if (!p) return { ok: false, message: `No product for ${code}. Press F3 to search by name.`, cart: view() };
      // a weight-embedded barcode carries the grams in its tail
      let qtyBase = 1;
      if (p.factor > 1 && code.length === 13) qtyBase = Number(code.slice(7, 12));
      const line = priceLine(p, qtyBase, 0);
      if (line.stockLeft < 0) line.shortBy = -line.stockLeft;
      lines.push(line);
      return { ok: true, cart: view() };
    },
    async search(term) {
      const t = term.trim().toLowerCase();
      if (!t) return [];
      return CATALOGUE.filter((p) => p.name.toLowerCase().includes(t)).map((p) => ({ id: p.id, name: p.name, price: p.price }));
    },
    async addProduct(productId, qtyBase = 1) {
      const p = CATALOGUE.find((x) => x.id === productId)!;
      lines.push(priceLine(p, qtyBase, 0));
      return view();
    },
    async setQty(lineNo, qtyBase) {
      const l = lines[lineNo - 1];
      if (l) {
        const p = CATALOGUE.find((x) => x.id === l.productId)!;
        lines[lineNo - 1] = priceLine(p, qtyBase, l.discount, lineNo - 1);
      }
      return view();
    },
    async removeLine(lineNo) {
      lines = lines.filter((_, i) => i !== lineNo - 1);
      return view();
    },
    async setDiscount(lineNo, amount) {
      if (lineNo === 'bill') return view();
      const l = lines[lineNo - 1];
      if (l) {
        const p = CATALOGUE.find((x) => x.id === l.productId)!;
        lines[lineNo - 1] = priceLine(p, l.qtyBase, amount, lineNo - 1);
      }
      return view();
    },
    async attachCustomer(id) {
      customer = id ? { id, name: 'Suresh (Khata)', owes: 120000, limit: 150000 } : undefined;
      return view();
    },
    async hold(note) {
      if (lines.length) {
        held.push({ id: `H${held.length + 1}`, at: new Date().toLocaleTimeString(), lines, note });
        lines = [];
      }
      return view();
    },
    async heldBills(): Promise<HeldBill[]> {
      return held.map((h) => ({ id: h.id, at: h.at, items: h.lines.length, total: h.lines.reduce((a, l) => a + l.total, 0), note: h.note }));
    },
    async recall(id) {
      const h = held.find((x) => x.id === id);
      if (h) {
        lines = h.lines;
        held = held.filter((x) => x.id !== id);
      }
      return view();
    },
    async pay(tenders) {
      const v = view();
      const paid = tenders.reduce((a, t) => a + t.amount, 0);
      if (paid !== v.total) throw new Error(`Tenders come to ${paid} but the bill is ${v.total}.`);
      const result: SaleResult = {
        saleId: `S${invoiceSeq}`,
        invoiceNo: `C1-2627-${String(invoiceSeq++).padStart(6, '0')}`,
        total: v.total,
        change: 0,
        printQueued: printer === 'ok',
      };
      lines = [];
      customer = undefined;
      if (!online) pending += 1;
      lastSale = result;
      return result;
    },
    async cart() {
      return view();
    },
    async shiftClose(counted) {
      const expected = 215706;
      return {
        expected,
        counted,
        variance: counted - expected,
        byTender: [['cash', expected], ['upi', 90900]],
        blockers: pending ? [`${pending} changes have not reached the cloud yet`] : [],
      };
    },
    async approve(pin) {
      if (pin === '999999') return { ok: true, user: 'Owner' };
      return { ok: false, message: 'That PIN was not recognised. Three more tries before the counter locks.' };
    },
    async reprintLast() {
      if (!lastSale) return { ok: false, message: 'Nothing has been billed on this counter yet.' };
      return { ok: true, message: `Reprinted ${lastSale.invoiceNo}, marked DUPLICATE.` };
    },
  };

  window.__KOSH_API__ = api;
  // the end-to-end tests flip these to check the offline and printer-failure paths
  (window as unknown as Record<string, unknown>).__KOSH_MOCK_CONTROL__ = {
    goOffline: () => (online = false),
    goOnline: () => (online = true),
    breakPrinter: () => (printer = 'bad'),
  };
  return api;
}
