// Gateway tests against a real PostgreSQL. Each one names a way a shop could be harmed.
//
// Run: DATABASE_URL=postgres://... node --test tests/

import test, { before, after } from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import pg from 'pg';
import { build } from '../src/server.js';
import { withTenant, closePool, getPool } from '../src/db.js';

const ADMIN_URL = process.env.ADMIN_DATABASE_URL ?? process.env.DATABASE_URL;
const SHOP_A = randomUUID();
const SHOP_B = randomUUID();
const DEV_A = randomUUID();
const DEV_B = randomUUID();

let app;

/** A counter of its own for one test: no shared sequence, no order dependence. */
async function freshDevice(tenant = SHOP_A) {
  const id = randomUUID();
  await admin("INSERT INTO device (tenant_id, id, label, status) VALUES ($1,$2,'Counter','active')", [tenant, id]);
  return id;
}

async function admin(sql, params) {
  const c = new pg.Client({ connectionString: ADMIN_URL, ssl: false });
  await c.connect();
  try {
    return await c.query(sql, params);
  } finally {
    await c.end();
  }
}

before(async () => {
  await admin('INSERT INTO tenant (id, name) VALUES ($1, $2), ($3, $4) ON CONFLICT DO NOTHING', [SHOP_A, 'Shop A', SHOP_B, 'Shop B']);
  await admin("INSERT INTO device (tenant_id, id, label, status) VALUES ($1,$2,'Counter 1','active'), ($3,$4,'Counter 1','active') ON CONFLICT DO NOTHING", [
    SHOP_A,
    DEV_A,
    SHOP_B,
    DEV_B,
  ]);
  app = build();
  await app.ready();
});

after(async () => {
  await app.close();
  await closePool();
});

/** A sale the counter priced correctly: 2 x 520.00 inclusive of 5% GST. */
function saleEvent(seq, overrides = {}, deviceId = DEV_A) {
  const lines = [{ productId: 'P_RICE', qtyBase: 2, factor: 1, unitPrice: 52000, discount: 0, rateBps: 500, cessBps: 0, inclusive: true, interstate: false }];
  return {
    id: randomUUID(),
    deviceId,
    deviceSeq: seq,
    type: 'sale.completed',
    payload: {
      saleId: randomUUID(),
      invoiceNo: `C1-2627-${String(seq).padStart(6, '0')}`,
      businessDate: new Date().toISOString().slice(0, 10),
      taxable: 99048,
      tax: 4952,
      roundOff: 0,
      total: 104000,
      cogsTotal: 80000,
      roundMode: 'none',
      lines,
      ...overrides,
    },
  };
}

const post = (body, tenant = SHOP_A, device = DEV_A) =>
  app.inject({ method: 'POST', url: '/v1/events', headers: { 'x-kosh-tenant': tenant, 'x-kosh-device': device }, payload: body });

test('a counter can send a sale and the owner sees it', async () => {
  const dev = await freshDevice();
  const e = saleEvent(1, {}, dev);
  const r = await post({ events: [e] }, SHOP_A, dev);
  assert.equal(r.statusCode, 200);
  assert.equal(r.json().results[0].status, 'accepted');
  const today = await app.inject({ method: 'GET', url: '/v1/today', headers: { 'x-kosh-tenant': SHOP_A } });
  const body = today.json();
  assert.equal(body.bills, 1);
  // money must come back as a number: a client adding strings would silently concatenate
  assert.equal(body.sales, 104000);
  // gross profit is taxable value less cost: never the headline "sales" figure
  assert.equal(body.grossProfit, 99048 - 80000);
});

test('the same batch sent one hundred times creates one sale', async () => {
  const dev = await freshDevice();
  const e = saleEvent(1, {}, dev);
  for (let i = 0; i < 100; i++) {
    const r = await post({ events: [e] }, SHOP_A, dev);
    assert.equal(r.statusCode, 200);
    assert.equal(r.json().results[0].status, i === 0 ? 'accepted' : 'duplicate');
  }
  const { rows } = await admin('SELECT COUNT(*)::int AS n FROM event WHERE tenant_id = $1 AND device_id = $2', [SHOP_A, dev]);
  assert.equal(rows[0].n, 1, 'a hundred retries must leave exactly one event');
});

test('events out of order are not applied until the gap is filled', async () => {
  const dev = await freshDevice();
  const skipped = saleEvent(10, {}, dev);
  const r = await post({ events: [skipped] }, SHOP_A, dev);
  const res = r.json().results[0];
  assert.equal(res.status, 'needs-earlier');
  assert.equal(res.needFrom, 1, 'the server says exactly which event it is still missing');
  const { rows } = await admin('SELECT COUNT(*)::int AS n FROM event WHERE tenant_id = $1 AND device_id = $2', [SHOP_A, dev]);
  assert.equal(rows[0].n, 0, 'nothing is applied out of order');
});

test('a tampered total is caught and held, not stored', async () => {
  // the lines say 104000 paise; the payload claims 204000
  const dev = await freshDevice();
  const e = saleEvent(1, { total: 204000 }, dev);
  const r = await post({ events: [e] }, SHOP_A, dev);
  const res = r.json().results[0];
  assert.equal(res.status, 'quarantined');
  assert.match(res.reason, /bill is 204000 paise but its own lines come to 104000/);
  const { rows } = await admin('SELECT COUNT(*)::int AS n FROM sale WHERE tenant_id = $1 AND total = 204000', [SHOP_A]);
  assert.equal(rows[0].n, 0, 'the inflated sale never reaches the books');
  const q = await admin("SELECT COUNT(*)::int AS n FROM quarantine WHERE tenant_id = $1 AND status = 'open'", [SHOP_A]);
  assert.ok(q.rows[0].n >= 1, 'but it is kept for someone to look at');
});

test('two counters selling the last unit leaves a case for someone to resolve', async () => {
  await admin('INSERT INTO stock_balance (tenant_id, product_id, qty_base) VALUES ($1, $2, 1) ON CONFLICT (tenant_id, product_id) DO UPDATE SET qty_base = 1', [
    SHOP_A,
    'P_LAST',
  ]);
  const line = { productId: 'P_LAST', qtyBase: 1, factor: 1, unitPrice: 10000, discount: 0, rateBps: 1800, cessBps: 0, inclusive: true, interstate: false };
  const dev = await freshDevice();
  for (const seq of [1, 2]) {
    const e = saleEvent(seq, { lines: [line], taxable: 8475, tax: 1525, total: 10000, cogsTotal: 7000 }, dev);
    const r = await post({ events: [e] }, SHOP_A, dev);
    assert.equal(r.json().results[0].status, 'accepted', 'both sales are real and both are kept');
  }
  const { rows } = await admin('SELECT qty_base FROM stock_balance WHERE tenant_id = $1 AND product_id = $2', [SHOP_A, 'P_LAST']);
  assert.equal(rows[0].qty_base, -1, 'the shortfall is visible, not hidden');
  const cases = await admin("SELECT COUNT(*)::int AS n FROM variance_case WHERE tenant_id = $1 AND product_id = 'P_LAST' AND status = 'open'", [SHOP_A]);
  assert.equal(cases.rows[0].n, 1, 'exactly one case, not one per sale');
});

test('one shop cannot see or touch another shop\'s data', async () => {
  const a = await app.inject({ method: 'GET', url: '/v1/changes?since=0', headers: { 'x-kosh-tenant': SHOP_A } });
  const b = await app.inject({ method: 'GET', url: '/v1/changes?since=0', headers: { 'x-kosh-tenant': SHOP_B } });
  assert.ok(a.json().sales.length > 0, 'shop A has its own sales');
  assert.equal(b.json().sales.length, 0, 'shop B sees none of them');

  // directly, through the application role: a read is empty and a write is refused
  await withTenant(SHOP_B, async (c) => {
    const { rows } = await c.query('SELECT COUNT(*)::int AS n FROM sale');
    assert.equal(rows[0].n, 0, 'row-level security hides the other shop even from a bare query');
    await assert.rejects(
      () => c.query('INSERT INTO stock_balance (tenant_id, product_id, qty_base) VALUES ($1, $2, 1)', [SHOP_A, 'X']),
      /row-level security/i,
      'and refuses a row labelled with another shop',
    );
  });
});

test('with no shop set, nothing is visible at all', async () => {
  // fail closed: a missing tenant must mean no rows, never every row
  const client = await getPool().connect();
  try {
    await client.query('BEGIN');
    const { rows } = await client.query('SELECT COUNT(*)::int AS n FROM sale');
    assert.equal(rows[0].n, 0);
    await client.query('ROLLBACK');
  } finally {
    client.release();
  }
});

test('tenant context does not leak to the next user of the same connection', async () => {
  // This exercises withTenant, the path every request actually takes. The failure it guards
  // against: withTenant sets the tenant for the SESSION rather than the transaction, the
  // connection goes back to the pool still carrying it, and the next request to borrow that
  // connection reads the previous shop's data.
  //
  // PG_POOL_MAX is 1 in this run, so the next borrow is guaranteed to be the same connection.
  await withTenant(SHOP_A, async (c) => {
    const { rows } = await c.query('SELECT COUNT(*)::int AS n FROM sale');
    assert.ok(rows[0].n > 0, 'shop A can see its own sales');
  });

  // now borrow the same connection with no tenant set at all
  const client = await getPool().connect();
  try {
    const { rows } = await client.query('SELECT COUNT(*)::int AS n FROM sale');
    assert.equal(rows[0].n, 0, 'the connection carries no leftover tenant from the last request');
    const { rows: setting } = await client.query("SELECT current_setting('app.tenant_id', true) AS t");
    assert.ok(!setting[0].t, `the tenant setting is still on the connection: ${setting[0].t}`);
  } finally {
    client.release();
  }

  // and a second shop borrowing it sees only its own rows
  await withTenant(SHOP_B, async (c) => {
    const { rows } = await c.query('SELECT COUNT(*)::int AS n FROM sale');
    assert.equal(rows[0].n, 0, 'shop B sees none of shop A\'s sales on the reused connection');
  });
});

test('a request without a shop is refused', async () => {
  const r = await app.inject({ method: 'GET', url: '/v1/today' });
  assert.equal(r.statusCode, 401);
});

test('a revoked counter keeps its sales for review instead of losing them', async () => {
  const dev = randomUUID();
  await admin("INSERT INTO device (tenant_id, id, label, status) VALUES ($1,$2,'Old counter','active')", [SHOP_A, dev]);
  await app.inject({ method: 'POST', url: `/v1/devices/${dev}/revoke`, headers: { 'x-kosh-tenant': SHOP_A } });
  const e = saleEvent(1, {}, dev);
  const r = await post({ events: [e] }, SHOP_A, dev);
  assert.equal(r.json().results[0].status, 'quarantined');
  assert.equal(r.json().results[0].reason, 'device-revoked');
  const q = await admin("SELECT COUNT(*)::int AS n FROM quarantine WHERE tenant_id = $1 AND reason = 'device-revoked'", [SHOP_A]);
  assert.equal(q.rows[0].n, 1, 'the sale is held, not discarded');
});

test('the event log cannot be edited or deleted', async () => {
  await assert.rejects(() => admin('UPDATE event SET payload = $1 WHERE tenant_id = $2', [{}, SHOP_A]), /append-only/);
  await assert.rejects(() => admin('DELETE FROM event WHERE tenant_id = $1', [SHOP_A]), /append-only/);
});

test('an unknown counter is refused', async () => {
  const r = await post({ events: [saleEvent(1)] }, SHOP_A, randomUUID());
  assert.equal(r.statusCode, 404);
});

test('a malformed batch is rejected with a reason, not a crash', async () => {
  const r = await post({ events: [{ id: 'not-a-uuid' }] });
  assert.equal(r.statusCode, 400);
  assert.ok(r.json().detail.length > 0);
});
