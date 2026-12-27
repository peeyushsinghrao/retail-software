// Builds review/KoshOS_accountant_CA_review_pack.docx (WP0.8). Usage: node tools/build_review_pack.js <data.json> <out.docx>
const fs = require('fs');
const { Document, Packer, Paragraph, TextRun, Table, TableRow, TableCell, WidthType, ShadingType, AlignmentType, HeadingLevel, LevelFormat, BorderStyle, Footer, PageNumber } = require('docx');
const d = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const W = 10466; // A4 with 0.75in margins: 11906 - 2*720 = 10466 DXA
const F = 'Arial';
const p = (t, o = {}) => new Paragraph({ spacing: { after: 100, line: 276 }, ...o, children: Array.isArray(t) ? t : [new TextRun({ text: t, font: F, size: 21, ...(o.run || {}) })] });
const b = (t) => new TextRun({ text: t, bold: true, font: F, size: 21 });
const r = (t) => new TextRun({ text: t, font: F, size: 21 });
const h1 = (t) => new Paragraph({ heading: HeadingLevel.HEADING_1, children: [new TextRun(t)] });
const h2 = (t) => new Paragraph({ heading: HeadingLevel.HEADING_2, children: [new TextRun(t)] });
const bullet = (t) => new Paragraph({ numbering: { reference: 'bul', level: 0 }, spacing: { after: 60 }, children: Array.isArray(t) ? t : [r(t)] });
const border = { style: BorderStyle.SINGLE, size: 4, color: 'BBBBBB' };
const borders = { top: border, bottom: border, left: border, right: border };
function table(headers, rows, widths, numCols = []) {
  const sum = widths.reduce((a, c) => a + c, 0); const scale = W / sum; const w = widths.map(x => Math.round(x * scale)); w[w.length - 1] += W - w.reduce((a, c) => a + c, 0);
  const cell = (t, i, head, bold) => new TableCell({ borders, width: { size: w[i], type: WidthType.DXA }, margins: { top: 50, bottom: 50, left: 90, right: 90 },
    shading: head ? { fill: 'E3F3F1', type: ShadingType.CLEAR, color: 'auto' } : undefined,
    children: [new Paragraph({ alignment: numCols.includes(i) ? AlignmentType.RIGHT : AlignmentType.LEFT, spacing: { after: 0 }, children: [new TextRun({ text: String(t), font: F, size: 18, bold: head || bold })] })] });
  return new Table({ width: { size: W, type: WidthType.DXA }, columnWidths: w, rows: [new TableRow({ tableHeader: true, children: headers.map((t, i) => cell(t, i, true)) }), ...rows.map(row => new TableRow({ cantSplit: true, children: row.map((t, i) => cell(t, i, false, row.bold)) }))] });
}
const q = (id, text, why) => new Paragraph({ spacing: { after: 90 }, children: [new TextRun({ text: id + '  ', bold: true, font: F, size: 21 }), r(text), ...(why ? [new TextRun({ text: ' ' + why, italics: true, font: F, size: 19, color: '4A5565' })] : [])] });
const sp = () => new Paragraph({ spacing: { after: 120 }, children: [] });

const ex1 = d.ex1, ex2 = d.ex2, ex3 = d.ex3;
const NAMES = { cash: 'Cash in hand', cogs: 'Cost of goods sold', inventory: 'Inventory', output_cgst: 'Output CGST', output_sgst: 'Output SGST', round_off: 'Round-off', sales: 'Sales' };
ex1.journal = ex1.journal.map(([a, dr, cr]) => [NAMES[a] || a, dr, cr]);
const kids = [
  new Paragraph({ heading: HeadingLevel.TITLE, children: [new TextRun('KoshOS: accounting and GST rules for your review')] }),
  p('Draft for an accountant and a chartered accountant (CA). Prepared 27 December 2026. Nothing described here is built into a shipped product yet; every rule below is a proposal we want you to confirm, correct or reject.'),
  h1('1. What we need from you'),
  bullet([b('Confirm or correct'), r(' the rules in section 3 (rounding, tax, costing, invoice numbers).')]),
  bullet([b('Answer'), r(' the questions in section 2. Short answers are fine; "depends on X" is useful too.')]),
  bullet([b('Review'), r(' the example bills and journal entries in section 4 and the posting table in section 5. Tell us where a debit or credit is wrong.')]),
  bullet([b('Tell us what you would need to see'), r(' on a receipt, in an export and in month-end reports.')]),
  p([b('What we are not asking: '), r('we are not asking you to certify software. We want the rules right before they are coded. KoshOS will make no compliance claim until a CA has validated the invoice layout and the tax logic.')]),
  h1('2. Questions'),
  h2('GST (for the CA)'),
  q('C1', 'Rounding. We round tax per invoice line, half away from zero, to the paisa. Is per-line rounding acceptable, or must tax be computed on the invoice total?'),
  q('C2', 'Prices that include GST. We take taxable value = amount x 100 / (100 + rate), rounded to the paisa, and tax = amount minus taxable value, so the customer pays exactly the shelf price. Acceptable?'),
  q('C3', 'CGST/SGST split. When the tax amount is an odd number of paise we give the extra paisa to CGST. Acceptable, or should it be split another way?'),
  q('C4', 'Bill round-off. Optionally the bill total is rounded to the nearest rupee (or 50 paise) and the difference is shown as a separate "round off" line outside the taxable value. Is this permitted, and how should it appear on the invoice?'),
  q('C5', 'Returns of part of a line. See example 2: returning two bottles one at a time reverses 276.20 of taxable value, while the original line had 276.19. Should a return reverse tax proportionally from the original bill (which can leave fractions of a paisa), or recompute at the original rate on the returned amount (our current rule)?'),
  q('C6', 'Invoice numbers. Each billing counter gets its own series, up to 16 characters, for example C1-2627-000123 (counter, financial year, serial). Cancelled bills keep their number. The pilot store has one counter, but the product will support several. Does a separate series per counter meet the requirement for consecutive numbering?'),
  q('C7', 'Receipt content. For a retail bill to an unregistered customer, which fields are mandatory, and may a shorter format be used below any value limit? (We did not find a verifiable rule and have not assumed one.)'),
  q('C8', 'Which registration type does the pilot store have (regular or composition), and in which turnover band? This sets HSN digits and whether e-invoicing could apply. A composition dealer issues a bill of supply and collects no GST; KoshOS will support this as a tenant setting.'),
  q('C9', 'Rate changes. Rates are stored with effective dates, and every bill keeps the rate it was billed at. A return of goods sold before a rate change is reversed at the original rate. Is that the correct treatment?'),
  q('C10', 'Discounts. We apply item and bill discounts before tax, so tax is on the discounted value. For free quantities and post-sale schemes, what is the GST treatment?'),
  q('C11', 'Records. How long must sales, purchase and stock records remain readable and unaltered? We keep posted records immutable and correct them only by reversal.'),
  h2('Accounting (for the accountant)'),
  q('A1', 'Cost of goods sold. Each purchase creates a "lot" with its own cost. Items with batch/expiry are sold earliest-expiry-first; other items oldest-first (FIFO). Cost of each sale line is fixed at the time of sale and never changes later. Is this acceptable under the standard you apply? Is weighted average preferred?'),
  q('A2', 'Free quantity. We spread the invoice value (after trade discount) over paid plus free units, so the unit cost falls. Agree? See example 3.'),
  q('A3', 'Purchase discounts. Trade discounts reduce inventory cost. Early-payment (cash) discounts are income ("discount received"). Agree?'),
  q('A4', 'Goods received before the invoice. Do you want a goods-received-not-invoiced accrual account, or post purchases only when the invoice arrives?'),
  q('A5', 'UPI and card. Sales go to a clearing account and move to the bank when the settlement arrives, with the fee as bank charges. Is that how you want it, or do you prefer the bank directly?'),
  q('A6', 'Returns. Saleable returns go back into stock at the original cost; damaged or expired returns go to an inventory loss account. Agree?'),
  q('A7', 'Stock losses. Damage, expiry write-offs and count differences post to separate loss accounts. Which accounts do you want?'),
  q('A8', 'Cash differences. A shortage at shift close is an expense ("cash short"), an excess is income ("cash over"). Agree? What tolerance, if any, should need a reason?'),
  q('A9', 'Customer credit (udhaar). Credit sales go to a customer receivable account. Do you need aging buckets, interest, or bad-debt write-off handling?'),
  q('A10', 'Day and period close. A day is locked after all shifts are closed and variances posted. Do you need month locks and an approval to reopen?'),
  q('A11', 'Exports. Which formats and fields do you need (for example Tally import, day book, ledger, GSTR-1 and 3B preparation data)?'),
  q('A12', 'Opening balances for the cut-over: what do you need to reconcile stock, customer dues and supplier dues?'),
  q('A13', 'Chart of accounts. Please review the starting list in section 6 and tell us what to add, remove or rename.'),
  h1('3. Rules we propose'),
  table(['Topic', 'Rule'], [
    ['Money', 'Whole paise only. No decimals or floating-point arithmetic anywhere.'],
    ['Quantity', 'Whole units of the smallest sold unit: grams for loose goods, millilitres for liquids, pieces otherwise. 1.250 kg is stored as 1,250 g.'],
    ['Line amount', 'Rate x quantity, rounded half away from zero to the paisa. A return (negative quantity) mirrors the sale exactly.'],
    ['Tax, price excludes GST', 'Tax = discounted amount x rate, rounded to the paisa, per line. CGST and SGST split equally, odd paisa to CGST.'],
    ['Tax, price includes GST', 'Taxable value = discounted amount x 100 / (100 + rate), rounded; tax = amount - taxable value.'],
    ['Bill total', 'Sum of line totals. Optional round-off to nearest Re 1 or 50 paise, shown as its own line and posted to a round-off account.'],
    ['Cost of a sale', 'Cost of the lot x quantity sold / quantity received in the lot, rounded. Fixed at sale time. Later cost corrections post as separate adjustments and never change past sales.'],
    ['Invoice numbers', 'Series per billing counter, at most 16 characters, unique per financial year; cancelled bills keep their number.'],
    ['Posted records', 'Never edited or deleted. Mistakes are corrected by a reversing entry that points to the original.'],
  ], [2000, 8466]),
  sp(),
  h1('4. Worked examples (computed by the proposed rules)'),
  h2('Example 1: a six-line bill, prices include GST, round-off to the nearest rupee'),
  p('Sample products and rates only; the rates are for illustration, not advice. Amounts in rupees.'),
  table(['Item', 'Qty', 'Rate', 'Discount', 'GST', 'Taxable', 'CGST', 'SGST', 'Line total'], ex1.lines, [3000, 1000, 1000, 1000, 700, 1100, 800, 800, 1100], [2, 3, 4, 5, 6, 7, 8]),
  sp(),
  p([b('Totals: '), r(`taxable ${ex1.totals[0]}, CGST ${ex1.totals[1]}, SGST ${ex1.totals[2]}, sum of lines ${ex1.totals[3]}, round-off ${ex1.totals[4]}, customer pays ${ex1.totals[5]}.`)]),
  p(`Journal for a cash sale, assuming the goods sold had a recorded cost of ${ex1.cogs}:`),
  table(['Account', 'Debit', 'Credit'], ex1.journal, [5000, 2500, 2500], [1, 2]),
  sp(),
  h2('Example 2: returning part of a line (question C5)'),
  p('The oil line was 2 bottles at 148.00 less a 6.00 discount, GST included at 5%. Original line:'),
  table(['', 'Taxable', 'CGST', 'SGST', 'Total'], [['Original, 2 bottles', ...ex2.orig], ['Half of the original (exact)', ...ex2.half], ['Return of 1 bottle at 145.00 (our rule)', ...ex2.ret]], [4200, 1500, 1500, 1500, 1500], [1, 2, 3, 4]),
  sp(),
  p('Returning both bottles separately would reverse taxable value of 276.20 and CGST/SGST of 6.90 each, against 276.19, 6.91 and 6.90 billed. The difference is one paisa. We need your ruling on which method to use.'),
  h2('Example 3: purchase with free quantity and a trade discount'),
  table(['Step', 'Amount'], [
    ['Buy 100 units at 60.00, plus 10 free units (110 received)', ex3.gross],
    ['Less 5% trade discount', '-' + ex3.disc],
    ['Goods value after discount (this becomes the cost of the lot)', ex3.net],
    ['GST at 5% (input tax, shown separately)', ex3.gst],
    ['Supplier payable', ex3.payable],
    ['Cost per unit (value / 110 units)', ex3.per_unit],
    [`Cost of goods sold when ${ex3.sold} units are sold from this lot`, ex3.cogs],
    ['Value of stock left from this lot', ex3.remaining_value],
  ], [7500, 2966], [1]),
  sp(),
  h1('5. Postings we propose'),
  p('Every financial document creates balanced entries at the same moment it is saved. "Clearing" accounts hold UPI and card money until the bank settles.'),
  table(['Event', 'Debit', 'Credit'], [
    ['Cash sale', 'Cash; Cost of goods sold', 'Sales; Output CGST/SGST; Round-off (if positive); Inventory'],
    ['UPI or card sale', 'UPI/Card clearing; Cost of goods sold', 'Sales; Output GST; Inventory'],
    ['Split payment', 'Each payment type for its amount; Cost of goods sold', 'Sales; Output GST; Round-off; Inventory'],
    ['Credit sale (udhaar)', 'Customer receivable; Cost of goods sold', 'Sales; Output GST; Inventory'],
    ['Customer pays dues', 'Cash or Bank', 'Customer receivable'],
    ['UPI/card settlement', 'Bank; Bank charges', 'UPI/Card clearing'],
    ['Purchase invoice', 'Inventory (after trade discount, with freight); Input GST', 'Supplier payable'],
    ['Supplier payment', 'Supplier payable', 'Cash or Bank'],
    ['Early-payment discount', 'Supplier payable', 'Cash or Bank; Discount received'],
    ['Sales return, cash refund', 'Sales returns; Output GST; Inventory', 'Cash; Cost of goods sold'],
    ['Sales return, credited to customer', 'Sales returns; Output GST; Inventory', 'Customer receivable; Cost of goods sold'],
    ['Damaged goods returned by customer', 'Sales returns; Output GST; Inventory loss', 'Cash or receivable; Cost of goods sold'],
    ['Return to supplier (debit note)', 'Supplier payable', 'Inventory; Input GST'],
    ['Stock loss, damage or count shortage', 'Inventory loss', 'Inventory'],
    ['Stock gain at count', 'Inventory', 'Inventory loss'],
    ['Expired stock written off', 'Inventory loss (expired)', 'Inventory'],
    ['Cost difference found after purchase', 'Inventory cost variance or Inventory', 'Supplier payable or Inventory cost variance'],
    ['Cash shortage at shift close', 'Cash short', 'Cash'],
    ['Cash excess at shift close', 'Cash', 'Cash over'],
    ['Cash deposited in bank', 'Bank', 'Cash'],
    ['Opening balances at start', 'Inventory; Receivables; Cash and Bank', 'Payables; Opening balance equity'],
    ['Any reversal', 'The original credits', 'The original debits'],
  ], [2800, 3500, 4166]),
  sp(),
  h1('6. Starting chart of accounts (illustrative, for your edits)'),
  table(['Group', 'Accounts'], [
    ['Assets', 'Cash in hand; Bank; UPI clearing; Card clearing; Customer receivables; Inventory; Input CGST; Input SGST; Input IGST'],
    ['Liabilities', 'Supplier payables; Output CGST; Output SGST; Output IGST; Goods received not invoiced (optional); Credit-note liability'],
    ['Equity', 'Opening balance equity; Retained earnings'],
    ['Income', 'Sales; Sales returns (reduces sales); Discount received; Round-off; Cash over'],
    ['Expenses', 'Cost of goods sold; Inventory loss (damage); Inventory loss (expired); Inventory loss (shrinkage); Inventory cost variance; Inventory rounding; Cash short; Bank charges; Other expenses'],
  ], [1800, 8666]),
  sp(),
  h1('7. How to reply'),
  p('Annotate this document, or reply with the question numbers (C1, A4 and so on). If something is easier to explain by showing your own books, a sample day book or a sample Tally export would help. Questions about the software can go to the project owner.'),
];
const doc = new Document({
  creator: 'KoshOS project', title: 'KoshOS accounting and GST review pack',
  styles: {
    default: { document: { run: { font: F, size: 21 } } },
    paragraphStyles: [
      { id: 'Title', name: 'Title', basedOn: 'Normal', run: { font: F, size: 40, bold: true, color: '0F766E' }, paragraph: { spacing: { before: 0, after: 160 }, keepNext: true } },
      { id: 'Heading1', name: 'Heading 1', basedOn: 'Normal', next: 'Normal', quickFormat: true, run: { font: F, size: 30, bold: true, color: '161A22' }, paragraph: { spacing: { before: 320, after: 120 }, keepNext: true, outlineLevel: 0 } },
      { id: 'Heading2', name: 'Heading 2', basedOn: 'Normal', next: 'Normal', quickFormat: true, run: { font: F, size: 24, bold: true, color: '0F766E' }, paragraph: { spacing: { before: 220, after: 100 }, keepNext: true, outlineLevel: 1 } },
    ],
  },
  numbering: { config: [{ reference: 'bul', levels: [{ level: 0, format: LevelFormat.BULLET, text: '\u2022', alignment: AlignmentType.LEFT, style: { paragraph: { indent: { left: 540, hanging: 270 } } } }] }] },
  sections: [{ properties: { page: { size: { width: 11906, height: 16838 }, margin: { top: 1080, bottom: 1080, left: 720, right: 720 } } },
    footers: { default: new Footer({ children: [new Paragraph({ alignment: AlignmentType.CENTER, children: [new TextRun({ text: 'KoshOS review pack, draft. Page ', font: F, size: 16, color: '4A5565' }), new TextRun({ children: [PageNumber.CURRENT], font: F, size: 16, color: '4A5565' })] })] }) },
    children: kids }],
});
Packer.toBuffer(doc).then(buf => fs.writeFileSync(process.argv[3], buf));
