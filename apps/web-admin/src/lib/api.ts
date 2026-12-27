// What the back office can ask for, and what it gets back.
//
// Every figure that reaches a screen carries how it was arrived at. An owner deciding
// whether to reorder needs to know whether a number is counted, estimated or guessed at,
// and the interface must never let those look alike.

/** How much weight a figure deserves. Shown next to anything that is not simply counted. */
export type Basis = 'verified' | 'estimate' | 'forecast';

export interface Figure {
  value: number;
  basis: Basis;
  /** Plain words: what this is and where it came from. Shown on request, not hidden. */
  note?: string;
}

export interface DayBook {
  date: string;
  sales: Figure;
  bills: number;
  averageBill: Figure;
  taxCollected: Figure;
  costOfGoodsSold: Figure;
  grossProfit: Figure;
  cashExpected: Figure;
  cashCounted: number | null;
  byTender: { kind: string; amount: number; confirmed: boolean }[];
}

export interface Attention {
  id: string;
  kind: 'variance' | 'held-event' | 'expiry' | 'low-stock' | 'credit' | 'unconfirmed';
  title: string;
  detail: string;
  amount?: number;
  since: string;
  /** What the owner can do about it, in their words. */
  action: string;
}

export interface StockRow {
  productId: string;
  name: string;
  qtyBase: number;
  factor: number;
  unit: string;
  valueAtCost: number;
  reorderPoint: number;
  daysOfCover: Figure | null;
  nearestExpiry: string | null;
}

export interface KhataRow {
  customerId: string;
  name: string;
  phone: string | null;
  owes: number;
  limit: number;
  oldestDays: number;
  lastPaid: string | null;
}

export interface GstReturn {
  from: string;
  to: string;
  gstin: string | null;
  notice: string;
  b2c: { placeOfSupply: string; rateBps: number; taxable: number; cgst: number; sgst: number; igst: number; cess: number; invoices: number }[];
  hsn: { hsn: string; description: string; uqc: string; qtyBase: number; factor: number; taxable: number; cgst: number; sgst: number; igst: number; total: number }[];
  creditNotes: { noteNo: string; noteDate: string; againstInvoice: string; taxable: number; cgst: number; sgst: number }[];
  nilRatedTaxable: number;
  summary3b: { taxable: number; cgst: number; sgst: number; igst: number; cess: number; nilRatedExempt: number };
}

export interface TrialBalanceRow {
  account: string;
  name: string;
  debit: number;
  credit: number;
}

export interface ProfitAndLoss {
  from: string;
  to: string;
  salesExTax: number;
  returnsExTax: number;
  netSales: number;
  costOfGoodsSold: number;
  grossProfit: number;
  expenses: number;
  netProfit: number;
}

export interface AdminApi {
  dayBook(date: string): Promise<DayBook>;
  attention(): Promise<Attention[]>;
  stock(query?: string): Promise<StockRow[]>;
  khata(): Promise<KhataRow[]>;
  gstReturn(from: string, to: string): Promise<GstReturn>;
  trialBalance(asAt: string): Promise<TrialBalanceRow[]>;
  profitAndLoss(from: string, to: string): Promise<ProfitAndLoss>;
  resolveVariance(id: string, resolution: string): Promise<void>;
}

declare global {
  interface Window {
    __KOSH_ADMIN_API__?: AdminApi;
  }
}

/** Talk to the gateway. The tenant is supplied by the signed-in session, not by the page. */
export function httpApi(baseUrl: string, tenantId: string): AdminApi {
  const get = async <T>(path: string): Promise<T> => {
    const r = await fetch(`${baseUrl}${path}`, { headers: { 'x-kosh-tenant': tenantId } });
    if (!r.ok) throw new Error(`${path} failed: ${r.status}`);
    return r.json() as Promise<T>;
  };
  return {
    dayBook: (d) => get(`/v1/daybook?date=${d}`),
    attention: () => get('/v1/attention'),
    stock: (q) => get(`/v1/stock${q ? `?q=${encodeURIComponent(q)}` : ''}`),
    khata: () => get('/v1/khata'),
    gstReturn: (f, t) => get(`/v1/gst?from=${f}&to=${t}`),
    trialBalance: (a) => get(`/v1/trial-balance?asAt=${a}`),
    profitAndLoss: (f, t) => get(`/v1/pl?from=${f}&to=${t}`),
    resolveVariance: async (id, resolution) => {
      const r = await fetch(`${baseUrl}/v1/variance/${id}/resolve`, {
        method: 'POST',
        headers: { 'x-kosh-tenant': tenantId, 'content-type': 'application/json' },
        body: JSON.stringify({ resolution }),
      });
      if (!r.ok) throw new Error(`could not resolve: ${r.status}`);
    },
  };
}

export function api(): AdminApi {
  if (window.__KOSH_ADMIN_API__) return window.__KOSH_ADMIN_API__;
  throw new Error('No back-office data source is configured.');
}

/** Rupees, grouped the Indian way: 12,34,567.00 rather than 1,234,567.00. */
export function inr(paise: number): string {
  const neg = paise < 0;
  const n = Math.abs(paise);
  const rupees = Math.floor(n / 100);
  const p = (n % 100).toString().padStart(2, '0');
  const s = String(rupees);
  let grouped: string;
  if (s.length <= 3) grouped = s;
  else {
    const last3 = s.slice(-3);
    const rest = s.slice(0, -3);
    grouped = rest.replace(/\B(?=(\d{2})+(?!\d))/g, ',') + ',' + last3;
  }
  return `${neg ? '-' : ''}₹${grouped}.${p}`;
}

/** A quantity in its own unit, so 1500 grams reads as 1.500 kg. */
export function qty(base: number, factor: number, unit = ''): string {
  if (factor <= 1) return `${base}${unit ? ` ${unit}` : ''}`;
  const whole = base / factor;
  return `${whole.toFixed(3)}${unit ? ` ${unit}` : ''}`;
}

export function pct(bps: number): string {
  return `${bps / 100}%`;
}
