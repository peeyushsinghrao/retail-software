// A sample shop, so the back office can be built and tested without a gateway.
//
// The figures here are made up. They exist to drive the screens and to give the tests
// something with known shape. Nothing this file produces is evidence about the product's
// arithmetic, which lives in kosh-core and kosh-store.

import type { AdminApi, Attention, DayBook, GstReturn, KhataRow, ProfitAndLoss, StockRow, TrialBalanceRow } from './api';

export function installMockAdmin(overrides: Partial<AdminApi> = {}) {
  let attention: Attention[] = [
    {
      id: 'V1',
      kind: 'variance',
      title: 'Tur Dal is 2.5 kg below zero',
      detail: 'More was sold than the shelf count allowed. The sales stand; the count needs checking.',
      since: 'since yesterday 6:40 pm',
      action: 'Count the shelf, then record what you found.',
    },
    {
      id: 'Q1',
      kind: 'held-event',
      title: 'A bill from Counter 1 was held back',
      detail: 'The counter sent a total that did not match its own lines. It has not been added to the books.',
      amount: 204000,
      since: 'since today 11:02 am',
      action: 'Open the bill on the counter and check it against the till roll.',
    },
    {
      id: 'E1',
      kind: 'expiry',
      title: '18 packets of biscuits expire in 6 days',
      detail: 'Batch B2412. At the current rate about 6 will sell before then.',
      amount: 144000,
      since: 'noticed this morning',
      action: 'Move them to the front, or mark them down.',
    },
    {
      id: 'C1',
      kind: 'credit',
      title: 'Suresh is over his khata limit',
      detail: 'Owes ₹1,620.00 against a ₹1,500.00 limit, oldest 34 days.',
      amount: 162000,
      since: 'since 3 days ago',
      action: 'Ask for a payment, or raise his limit.',
    },
  ];

  const api: AdminApi = {
    async dayBook(date) {
      const book: DayBook = {
        date,
        sales: { value: 4821650, basis: 'verified', note: 'Added up from 137 bills rung today.' },
        bills: 137,
        averageBill: { value: Math.round(4821650 / 137), basis: 'verified' },
        taxCollected: { value: 229602, basis: 'verified', note: 'Held for the government, not income.' },
        costOfGoodsSold: { value: 3612000, basis: 'verified', note: 'The cost of each item at the moment it sold.' },
        grossProfit: { value: 4592048 - 3612000, basis: 'verified', note: 'Sales without tax, less what the goods cost.' },
        cashExpected: { value: 2157060, basis: 'verified' },
        cashCounted: null,
        byTender: [
          { kind: 'Cash', amount: 2157060, confirmed: true },
          { kind: 'UPI', amount: 2255590, confirmed: false },
          { kind: 'Card', amount: 409000, confirmed: true },
        ],
      };
      return book;
    },
    async attention() {
      return attention;
    },
    async resolveVariance(id) {
      attention = attention.filter((a) => a.id !== id);
    },
    async stock(query) {
      const rows: StockRow[] = [
        { productId: 'P_RICE', name: 'Basmati Rice 5 kg', qtyBase: 38, factor: 1, unit: 'packs', valueAtCost: 988000, reorderPoint: 10, daysOfCover: { value: 12, basis: 'estimate', note: 'From the last 30 days of sales.' }, nearestExpiry: null },
        { productId: 'P_DAL', name: 'Tur Dal (loose)', qtyBase: -2500, factor: 1000, unit: 'kg', valueAtCost: -177500, reorderPoint: 5000, daysOfCover: null, nearestExpiry: null },
        { productId: 'P_BISC', name: 'Biscuits 800 g', qtyBase: 18, factor: 1, unit: 'packs', valueAtCost: 72000, reorderPoint: 24, daysOfCover: { value: 21, basis: 'estimate' }, nearestExpiry: '2027-01-02' },
        { productId: 'P_SALT', name: 'Iodised Salt 1 kg', qtyBase: 74, factor: 1, unit: 'packs', valueAtCost: 103600, reorderPoint: 20, daysOfCover: { value: 45, basis: 'estimate' }, nearestExpiry: null },
      ];
      if (!query) return rows;
      const q = query.toLowerCase();
      return rows.filter((r) => r.name.toLowerCase().includes(q));
    },
    async khata() {
      const rows: KhataRow[] = [
        { customerId: 'C1', name: 'Suresh', phone: '98xxxxxx21', owes: 162000, limit: 150000, oldestDays: 34, lastPaid: '2026-11-23' },
        { customerId: 'C2', name: 'Meena', phone: '97xxxxxx08', owes: 48000, limit: 200000, oldestDays: 6, lastPaid: '2026-12-21' },
        { customerId: 'C3', name: 'Ravi', phone: null, owes: 9500, limit: 100000, oldestDays: 2, lastPaid: null },
      ];
      return rows;
    },
    async gstReturn(from, to) {
      const g: GstReturn = {
        from,
        to,
        gstin: '08AAACT2727Q1ZW',
        notice:
          'Working papers prepared by KoshOS from posted records. Not reviewed by a qualified accountant and not filed with any authority. Check against the portal before filing.',
        b2c: [
          { placeOfSupply: '08', rateBps: 500, taxable: 2840000, cgst: 71000, sgst: 71000, igst: 0, cess: 0, invoices: 96 },
          { placeOfSupply: '08', rateBps: 1800, taxable: 1752048, cgst: 157684, sgst: 157684, igst: 0, cess: 0, invoices: 41 },
        ],
        hsn: [
          { hsn: '1006', description: 'Basmati Rice 5 kg', uqc: 'packs', qtyBase: 212, factor: 1, taxable: 2840000, cgst: 71000, sgst: 71000, igst: 0, total: 2982000 },
          { hsn: '1905', description: 'Biscuits 800 g', uqc: 'packs', qtyBase: 134, factor: 1, taxable: 1752048, cgst: 157684, sgst: 157684, igst: 0, total: 2067416 },
          { hsn: '(not set)', description: 'Unclassified item', uqc: 'pieces', qtyBase: 7, factor: 1, taxable: 33300, cgst: 1665, sgst: 1665, igst: 0, total: 36630 },
        ],
        creditNotes: [{ noteNo: 'CN-000004', noteDate: '2026-12-19', againstInvoice: 'C1-2627-000118', taxable: 27119, cgst: 2441, sgst: 2441 }],
        nilRatedTaxable: 412000,
        summary3b: { taxable: 4564929, cgst: 226243, sgst: 226243, igst: 0, cess: 0, nilRatedExempt: 412000 },
      };
      return g;
    },
    async trialBalance() {
      const rows: TrialBalanceRow[] = [
        { account: 'cash', name: 'Cash in hand', debit: 2157060, credit: 0 },
        { account: 'upi_clearing', name: 'UPI clearing', debit: 2255590, credit: 0 },
        { account: 'inventory', name: 'Inventory', debit: 1086100, credit: 0 },
        { account: 'cogs', name: 'Cost of goods sold', debit: 3612000, credit: 0 },
        { account: 'sales', name: 'Sales', debit: 0, credit: 4592048 },
        { account: 'output_cgst', name: 'Output CGST', debit: 0, credit: 114801 },
        { account: 'output_sgst', name: 'Output SGST', debit: 0, credit: 114801 },
        { account: 'supplier_payable', name: 'Supplier payables', debit: 0, credit: 4289100 },
      ];
      return rows;
    },
    async profitAndLoss(from, to) {
      const pl: ProfitAndLoss = {
        from,
        to,
        salesExTax: 4592048,
        returnsExTax: 27119,
        netSales: 4564929,
        costOfGoodsSold: 3612000,
        grossProfit: 952929,
        expenses: 185000,
        netProfit: 767929,
      };
      return pl;
    },
    ...overrides,
  };

  window.__KOSH_ADMIN_API__ = api;
  return api;
}
