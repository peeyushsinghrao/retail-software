// Database access for the gateway.
//
// The one rule here: every query that touches tenant data runs inside `withTenant`, which
// sets the tenant for that transaction only. There is no other way to reach the tables, so a
// forgotten tenant filter cannot leak data; the worst case is a query that returns nothing.

import pg from 'pg';

// Money arrives as bigint columns. node-postgres hands back strings to avoid losing
// precision; we want numbers, and paise fit in a double far beyond any shop's turnover.
pg.types.setTypeParser(pg.types.builtins.INT8, (v) => Number(v));

let pool;

export function getPool() {
  if (!pool) {
    const connectionString = process.env.DATABASE_URL;
    if (!connectionString) throw new Error('DATABASE_URL is not set');
    pool = new pg.Pool({
      connectionString,
      max: Number(process.env.PG_POOL_MAX ?? 10),
      // Supabase and most managed Postgres require TLS; allow a local override for tests.
      ssl: process.env.PGSSL === 'disable' ? false : connectionString.includes('localhost') ? false : { rejectUnauthorized: false },
    });
  }
  return pool;
}

export async function closePool() {
  if (pool) {
    await pool.end();
    pool = undefined;
  }
}

/**
 * Run `fn` in one transaction with the tenant set for that transaction.
 *
 * `set_config(..., true)` is local to the transaction: on a pooled connection a session-level
 * setting would survive into whatever request got the connection next, handing it the
 * previous tenant's context. That is not a theoretical worry: it was observed directly
 * (TRD section 15).
 */
export async function withTenant(tenantId, fn) {
  if (!tenantId) throw new Error('withTenant requires a tenant id');
  const client = await getPool().connect();
  try {
    await client.query('BEGIN');
    await client.query('SELECT set_config($1, $2, true)', ['app.tenant_id', tenantId]);
    const out = await fn(client);
    await client.query('COMMIT');
    return out;
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
}

/** Administrative work that is deliberately outside any tenant (migrations, pairing). */
export async function withoutTenant(fn) {
  const client = await getPool().connect();
  try {
    return await fn(client);
  } finally {
    client.release();
  }
}
