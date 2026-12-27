// The cloud gateway. It does three jobs: take events from counters, keep the owner's devices
// up to date, and never let one shop see another's data.

import Fastify from 'fastify';
import { z } from 'zod';
import { withTenant, withoutTenant, closePool } from './db.js';
import { BatchSchema, ingestBatch } from './ingest.js';

export function build(opts = {}) {
  const app = Fastify({ logger: opts.logger ?? false, bodyLimit: 2 * 1024 * 1024 });

  // Every request names its tenant and device. Real deployments authenticate with a device
  // certificate or a signed token; that is wired in with the pairing flow and is NOT yet a
  // security control here. Documented rather than implied.
  app.decorateRequest('tenantId', null);
  app.addHook('preHandler', async (req, reply) => {
    if (req.url.startsWith('/health')) return;
    const tenant = req.headers['x-kosh-tenant'];
    if (typeof tenant !== 'string' || !/^[0-9a-f-]{36}$/i.test(tenant)) {
      return reply.code(401).send({ error: 'this request does not say which shop it is for' });
    }
    req.tenantId = tenant;
  });

  app.get('/health', async () => ({ ok: true }));

  // A counter sends what it recorded. The reply says what happened to every event.
  app.post('/v1/events', async (req, reply) => {
    const parsed = BatchSchema.safeParse(req.body);
    if (!parsed.success) {
      return reply.code(400).send({ error: 'the batch is malformed', detail: parsed.error.issues });
    }
    const deviceId = req.headers['x-kosh-device'];
    if (typeof deviceId !== 'string') return reply.code(400).send({ error: 'the request does not say which counter sent it' });
    try {
      const out = await withTenant(req.tenantId, (c) => ingestBatch(c, req.tenantId, deviceId, parsed.data.events));
      return out;
    } catch (e) {
      if (e.statusCode === 404) return reply.code(404).send({ error: 'this counter is not registered for this shop' });
      req.log?.error(e);
      return reply.code(500).send({ error: 'the events could not be stored; nothing was applied' });
    }
  });

  // The owner's devices pull everything newer than the version they already hold.
  app.get('/v1/changes', async (req, reply) => {
    const q = z.object({ since: z.coerce.number().int().nonnegative().default(0), limit: z.coerce.number().int().min(1).max(500).default(200) });
    const parsed = q.safeParse(req.query);
    if (!parsed.success) return reply.code(400).send({ error: 'bad query' });
    const { since, limit } = parsed.data;
    return withTenant(req.tenantId, async (c) => {
      const { rows } = await c.query(
        `SELECT id, invoice_no, business_date, taxable, tax, total, cogs_total, server_version
         FROM sale WHERE tenant_id = $1 AND server_version > $2 ORDER BY server_version LIMIT $3`,
        [req.tenantId, since, limit],
      );
      const cursor = rows.length ? rows[rows.length - 1].server_version : since;
      return { sales: rows, cursor, hasMore: rows.length === limit };
    });
  });

  // What the owner should look at: money, and anything that needs a decision.
  app.get('/v1/today', async (req) =>
    withTenant(req.tenantId, async (c) => {
      const { rows: totals } = await c.query(
        // SUM over bigint returns numeric, which arrives as a string: cast back, so a client
        // adding these figures gets arithmetic rather than concatenation
        `SELECT COALESCE(SUM(total),0)::bigint AS sales, COALESCE(SUM(taxable),0)::bigint AS taxable,
                COALESCE(SUM(tax),0)::bigint AS tax, COALESCE(SUM(cogs_total),0)::bigint AS cogs, COUNT(*) AS bills
         FROM sale WHERE tenant_id = $1 AND business_date = CURRENT_DATE`,
        [req.tenantId],
      );
      const { rows: cases } = await c.query(
        `SELECT id, product_id, observed_qty_base, opened_at FROM variance_case
         WHERE tenant_id = $1 AND status IN ('open','investigating') ORDER BY opened_at DESC LIMIT 20`,
        [req.tenantId],
      );
      const { rows: held } = await c.query(
        `SELECT id, reason, detail, created_at FROM quarantine WHERE tenant_id = $1 AND status = 'open' ORDER BY created_at DESC LIMIT 20`,
        [req.tenantId],
      );
      const t = totals[0];
      return {
        // gross profit is sales net of tax, less what the goods cost: never "sales"
        sales: t.sales,
        taxable: t.taxable,
        taxCollected: t.tax,
        costOfGoodsSold: t.cogs,
        grossProfit: t.taxable - t.cogs,
        bills: Number(t.bills),
        label: 'verified',
        needsAttention: { varianceCases: cases, heldEvents: held },
      };
    }),
  );

  // Pairing a counter. Administrative, so deliberately outside the tenant policy.
  app.post('/v1/devices/pair', async (req, reply) => {
    const parsed = z.object({ deviceId: z.string().uuid(), label: z.string().min(1), pairCode: z.string().min(6) }).safeParse(req.body);
    if (!parsed.success) return reply.code(400).send({ error: 'bad pairing request' });
    const { deviceId, label, pairCode } = parsed.data;
    return withoutTenant(async (c) => {
      const { rows } = await c.query(
        `INSERT INTO device (tenant_id, id, label, status, pair_code) VALUES ($1,$2,$3,'active',$4)
         ON CONFLICT (tenant_id, id) DO UPDATE SET label = EXCLUDED.label RETURNING id, status`,
        [req.tenantId, deviceId, label, pairCode],
      );
      return { device: rows[0] };
    });
  });

  app.post('/v1/devices/:id/revoke', async (req) =>
    withTenant(req.tenantId, async (c) => {
      await c.query("UPDATE device SET status = 'revoked', revoked_at = now() WHERE tenant_id = $1 AND id = $2", [req.tenantId, req.params.id]);
      await c.query('INSERT INTO audit_log (tenant_id, action, subject, detail) VALUES ($1, $2, $3, $4)', [
        req.tenantId,
        'device.revoked',
        req.params.id,
        { by: 'api' },
      ]);
      return { ok: true };
    }),
  );

  app.addHook('onClose', async () => closePool());
  return app;
}

// started directly, not imported by a test
if (process.argv[1] && process.argv[1].endsWith('server.js')) {
  const app = build({ logger: true });
  const port = Number(process.env.PORT ?? 8787);
  app.listen({ port, host: '0.0.0.0' }).catch((e) => {
    app.log.error(e);
    process.exit(1);
  });
}
