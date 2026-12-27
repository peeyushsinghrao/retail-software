# KoshOS gateway

The cloud side. It takes events from counters, keeps the owner's read models current, and
keeps one shop's data away from every other shop.

## Running the tests

They need a real PostgreSQL, because the isolation they check is enforced by PostgreSQL:

```bash
createdb kosh_gw
psql -d kosh_gw -f migrations/0001_init.sql
psql -d kosh_gw -f migrations/0002_roles.sql
psql -d kosh_gw -c "ALTER ROLE kosh_app PASSWORD 'gw'"
cargo build -p kosh-core --release --target wasm32-unknown-unknown   # the rules engine

DATABASE_URL=postgres://kosh_app:gw@localhost/kosh_gw \
ADMIN_DATABASE_URL=postgres://postgres@localhost/kosh_gw \
PGSSL=disable PG_POOL_MAX=1 node --test tests/*.test.js
```

`PG_POOL_MAX=1` forces every request onto the same connection, which is what makes the
tenant-leak test meaningful.

## How isolation is enforced

Three layers, so that a mistake in any one of them is not enough to leak data:

1. **Forced row-level security** on every table carrying `tenant_id`. `FORCE` means the table
   owner obeys it too, and the application role is `NOBYPASSRLS`.
2. **A transaction-scoped setting.** `withTenant` sets `app.tenant_id` with
   `set_config(..., true)`, which ends with the transaction. A session-level setting would
   survive on a pooled connection and hand the next request the previous shop's context —
   that is a real failure, demonstrated by deliberately introducing it and watching the test
   catch it.
3. **Fail closed.** With no tenant set, `current_tenant()` is NULL and every policy matches
   nothing. A missing context means no rows, never all rows.

## What the gateway does not trust

A till is a machine in a shop that people can reach. The gateway re-prices every sale with
the same rules engine the counter used (`kosh-core` compiled to WASM) and compares the result
with what the counter claimed. A mismatch is quarantined with the reason, never stored and
never silently dropped. Events from a revoked counter are quarantined too, so a shop does not
lose what it recorded.

## What is not built yet

**Device authentication.** Requests name their tenant and device in headers. That identifies
them; it does not authenticate them. Certificate or signed-token authentication is specified
in the TRD and is **not implemented** — the gateway must not face the public internet until
it is.

## The hosted project

A Supabase project exists for the pilot:

| | |
|---|---|
| Name | `koshos-pilot` |
| Region | `ap-south-1` (Mumbai), as approved |
| Plan | Free tier |
| Project ref | `nltgouzpnrochlffpalw` |
| Schema | `0001_init.sql` and the `search_path` fix applied; all nine tables report RLS enabled |
| Security advisors | none outstanding |

No keys, passwords or connection strings are in this repository, and none should be added.
The gateway reads `DATABASE_URL` from the environment.

**Not yet done on the hosted project:** the `kosh_app` role from `0002_roles.sql` has not been
created there, so nothing connects to it yet. Supabase's own roles bypass RLS, so the gateway
must use a `NOBYPASSRLS` role before it carries real data. Tests above run against local
PostgreSQL, which is where the isolation guarantees were actually verified.
