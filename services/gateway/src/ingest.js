// Taking events from a counter.
//
// Three things make this safe to retry from a till that lost its connection mid-request:
//  - events are identified by the counter, not the server, so a resend is recognised
//  - a device's events must arrive in order, with no gaps
//  - what the counter says a sale costs is re-computed here before it is believed
//
// The last one matters because a till is a machine in a shop that anyone can reach. The
// F-1 spike showed what happens without it: a payload claiming a larger total was stored
// unquestioned.

import { z } from 'zod';
import { evalRules } from './rules.js';

export const EventSchema = z.object({
  id: z.string().uuid(),
  deviceId: z.string().uuid(),
  deviceSeq: z.number().int().positive(),
  type: z.enum([
    'sale.completed',
    'sale.cancelled',
    'return.completed',
    'shift.opened',
    'shift.closed',
    'goods.received',
    'stock.adjusted',
  ]),
  payload: z.record(z.string(), z.unknown()),
});

export const BatchSchema = z.object({ events: z.array(EventSchema).min(1).max(500) });

/** What a sale event must contain for the server to be able to check it. */
const SalePayload = z.object({
  saleId: z.string(),
  invoiceNo: z.string().max(16),
  businessDate: z.string(),
  taxable: z.number().int(),
  tax: z.number().int(),
  roundOff: z.number().int(),
  total: z.number().int(),
  cogsTotal: z.number().int(),
  roundMode: z.enum(['none', 'rupee', 'fifty']).default('none'),
  lines: z
    .array(
      z.object({
        productId: z.string(),
        qtyBase: z.number().int(),
        factor: z.number().int().positive(),
        unitPrice: z.number().int(),
        discount: z.number().int().nonnegative().default(0),
        rateBps: z.number().int().nonnegative(),
        cessBps: z.number().int().nonnegative().default(0),
        inclusive: z.boolean(),
        interstate: z.boolean().default(false),
      }),
    )
    .min(1),
});

export const Accepted = 'accepted';
export const Duplicate = 'duplicate';
export const Quarantined = 'quarantined';
export const NeedsEarlier = 'needs-earlier';

/**
 * Re-price a sale with the shared rules engine and compare it with what the counter claimed.
 * Returns null when they agree, or a human-readable reason when they do not.
 */
export async function checkSale(payload) {
  const parsed = SalePayload.safeParse(payload);
  if (!parsed.success) return `the sale is missing or malformed: ${parsed.error.issues.map((i) => i.path.join('.')).join(', ')}`;
  const s = parsed.data;
  const priced = await evalRules('sale', {
    round_mode: s.roundMode,
    lines: s.lines.map((l) => ({
      unit_price: l.unitPrice,
      qty_base: l.qtyBase,
      factor: l.factor,
      discount: l.discount,
      rate_bps: l.rateBps,
      cess_bps: l.cessBps,
      inclusive: l.inclusive,
      interstate: l.interstate,
    })),
  });
  if (priced.error) return `the sale could not be priced: ${priced.error}`;
  const tax = priced.cgst + priced.sgst + priced.igst + priced.cess;
  if (priced.total !== s.total) return `the counter says the bill is ${s.total} paise but its own lines come to ${priced.total}`;
  if (priced.taxable !== s.taxable) return `taxable value does not match: counter ${s.taxable}, recomputed ${priced.taxable}`;
  if (tax !== s.tax) return `tax does not match: counter ${s.tax}, recomputed ${tax}`;
  if (priced.round_off !== s.roundOff) return `round-off does not match: counter ${s.roundOff}, recomputed ${priced.round_off}`;
  return null;
}

/**
 * Apply one batch from one device, in order, inside the caller's transaction.
 * Every event gets an outcome; nothing is silently dropped.
 */
export async function ingestBatch(client, tenantId, deviceId, events) {
  const { rows: devRows } = await client.query('SELECT status, last_seq FROM device WHERE tenant_id = $1 AND id = $2', [tenantId, deviceId]);
  const device = devRows[0];
  if (!device) throw Object.assign(new Error('unknown device'), { statusCode: 404 });
  if (device.status === 'revoked') {
    // a revoked till keeps whatever it recorded: the events are held for review, not lost
    for (const e of events) await quarantine(client, tenantId, e, 'device-revoked', 'this counter was revoked; an owner must review these');
    return { results: events.map((e) => ({ id: e.id, status: Quarantined, reason: 'device-revoked' })), lastSeq: device.last_seq };
  }

  const results = [];
  let lastSeq = Number(device.last_seq);
  const ordered = [...events].sort((a, b) => a.deviceSeq - b.deviceSeq);

  for (const e of ordered) {
    if (e.deviceId !== deviceId) {
      await quarantine(client, tenantId, e, 'wrong-device', 'the event names a different counter than the one sending it');
      results.push({ id: e.id, status: Quarantined, reason: 'wrong-device' });
      continue;
    }
    if (e.deviceSeq <= lastSeq) {
      // already have it: this is a retry, and saying so is the whole point of the sequence
      results.push({ id: e.id, status: Duplicate });
      continue;
    }
    if (e.deviceSeq > lastSeq + 1) {
      // a gap means an earlier event is still in flight; stop rather than apply out of order
      results.push({ id: e.id, status: NeedsEarlier, needFrom: lastSeq + 1 });
      break;
    }

    if (e.type === 'sale.completed') {
      const problem = await checkSale(e.payload);
      if (problem) {
        await quarantine(client, tenantId, e, 'failed-check', problem);
        results.push({ id: e.id, status: Quarantined, reason: problem });
        lastSeq = e.deviceSeq; // the sequence still advances: the event is accounted for
        await client.query('UPDATE device SET last_seq = $3, last_seen = now() WHERE tenant_id = $1 AND id = $2', [tenantId, deviceId, lastSeq]);
        continue;
      }
    }

    const { rows: verRows } = await client.query("SELECT nextval('server_version_seq') AS v");
    const version = Number(verRows[0].v);
    await client.query(
      `INSERT INTO event (tenant_id, id, device_id, device_seq, event_type, payload, server_version)
       VALUES ($1, $2, $3, $4, $5, $6, $7)
       ON CONFLICT (tenant_id, device_id, device_seq) DO NOTHING`,
      [tenantId, e.id, deviceId, e.deviceSeq, e.type, e.payload, version],
    );
    await applyToReadModel(client, tenantId, deviceId, e, version);
    lastSeq = e.deviceSeq;
    await client.query('UPDATE device SET last_seq = $3, last_seen = now() WHERE tenant_id = $1 AND id = $2', [tenantId, deviceId, lastSeq]);
    results.push({ id: e.id, status: Accepted, version });
  }
  return { results, lastSeq };
}

async function quarantine(client, tenantId, e, reason, detail) {
  await client.query(
    `INSERT INTO quarantine (tenant_id, id, device_id, device_seq, payload, reason, detail)
     VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (tenant_id, id) DO NOTHING`,
    [tenantId, e.id, e.deviceId, e.deviceSeq ?? null, e.payload, reason, detail ?? null],
  );
}

/** Keep the owner-facing views in step with the events, in the same transaction. */
async function applyToReadModel(client, tenantId, deviceId, e, version) {
  if (e.type === 'sale.completed') {
    const p = e.payload;
    await client.query(
      `INSERT INTO sale (tenant_id, id, device_id, invoice_no, business_date, taxable, tax, round_off, total, cogs_total, server_version)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
       ON CONFLICT (tenant_id, id) DO NOTHING`,
      [tenantId, p.saleId, deviceId, p.invoiceNo, p.businessDate, p.taxable, p.tax, p.roundOff, p.total, p.cogsTotal, version],
    );
    for (const l of p.lines ?? []) {
      await client.query(
        `INSERT INTO stock_balance (tenant_id, product_id, qty_base) VALUES ($1, $2, -($3::bigint))
         ON CONFLICT (tenant_id, product_id) DO UPDATE SET qty_base = stock_balance.qty_base - $3::bigint, updated_at = now()`,
        [tenantId, l.productId, l.qtyBase],
      );
      // stock below zero is a real event in a shop: record it and raise it, do not hide it
      const { rows } = await client.query('SELECT qty_base FROM stock_balance WHERE tenant_id = $1 AND product_id = $2', [tenantId, l.productId]);
      if (rows[0] && rows[0].qty_base < 0) {
        await client.query(
          `INSERT INTO variance_case (tenant_id, id, product_id, observed_qty_base)
           SELECT $1, gen_random_uuid(), $2, $3
           WHERE NOT EXISTS (SELECT 1 FROM variance_case WHERE tenant_id = $1 AND product_id = $2 AND status IN ('open','investigating'))`,
          [tenantId, l.productId, rows[0].qty_base],
        );
      }
    }
  }
  if (e.type === 'goods.received') {
    for (const l of e.payload.lines ?? []) {
      await client.query(
        `INSERT INTO stock_balance (tenant_id, product_id, qty_base) VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, product_id) DO UPDATE SET qty_base = stock_balance.qty_base + $3, updated_at = now()`,
        [tenantId, l.productId, l.qtyBase],
      );
    }
  }
}
