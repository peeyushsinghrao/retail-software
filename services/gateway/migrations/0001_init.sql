-- KoshOS cloud schema (TRD section 4.3, 9).
--
-- One database holds every tenant, so isolation is the security boundary. It is enforced by
-- row-level security that is FORCED (so even the table owner obeys it) and by composite
-- foreign keys (so a row can never point at another tenant's row). The application role has
-- no BYPASSRLS. A bug in application code therefore cannot leak one shop's data to another.
--
-- Tenant context is set per TRANSACTION, never per session: the F-1/TRD spike showed a
-- session-level setting surviving into the next transaction on a pooled connection, which
-- would hand the next request the previous tenant's context.

CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE tenant (
  id          uuid PRIMARY KEY,
  name        text NOT NULL,
  gstin       text,
  state_code  text,
  created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE device (
  tenant_id   uuid NOT NULL REFERENCES tenant(id),
  id          uuid NOT NULL,
  label       text NOT NULL,
  status      text NOT NULL DEFAULT 'active' CHECK (status IN ('pending','active','revoked')),
  pair_code   text,
  public_key  text,
  last_seq    bigint NOT NULL DEFAULT 0,
  last_seen   timestamptz,
  revoked_at  timestamptz,
  PRIMARY KEY (tenant_id, id)
);

-- The event log: the cloud's record of what the counters did. Append-only.
CREATE TABLE event (
  tenant_id     uuid NOT NULL REFERENCES tenant(id),
  id            uuid NOT NULL,
  device_id     uuid NOT NULL,
  device_seq    bigint NOT NULL,
  event_type    text NOT NULL,
  payload       jsonb NOT NULL,
  server_version bigint NOT NULL,
  received_at   timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, id),
  FOREIGN KEY (tenant_id, device_id) REFERENCES device(tenant_id, id),
  -- a replayed batch cannot create a second event: the sequence is unique per device
  UNIQUE (tenant_id, device_id, device_seq)
);
CREATE INDEX event_version_idx ON event(tenant_id, server_version);

CREATE SEQUENCE server_version_seq;

-- Events the server would not accept. They are kept, never dropped, so nothing a shop
-- recorded can vanish silently: someone has to look at them.
CREATE TABLE quarantine (
  tenant_id   uuid NOT NULL REFERENCES tenant(id),
  id          uuid NOT NULL,
  device_id   uuid NOT NULL,
  device_seq  bigint,
  payload     jsonb NOT NULL,
  reason      text NOT NULL,
  detail      text,
  status      text NOT NULL DEFAULT 'open' CHECK (status IN ('open','resolved','discarded')),
  created_at  timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, id)
);

-- Read models the owner's devices pull. Derived from events, never edited by hand.
CREATE TABLE sale (
  tenant_id     uuid NOT NULL REFERENCES tenant(id),
  id            uuid NOT NULL,
  device_id     uuid NOT NULL,
  invoice_no    text NOT NULL,
  business_date date NOT NULL,
  taxable       bigint NOT NULL,
  tax           bigint NOT NULL,
  round_off     bigint NOT NULL,
  total         bigint NOT NULL,
  cogs_total    bigint NOT NULL,
  server_version bigint NOT NULL,
  PRIMARY KEY (tenant_id, id),
  FOREIGN KEY (tenant_id, device_id) REFERENCES device(tenant_id, id),
  UNIQUE (tenant_id, device_id, invoice_no)
);
CREATE INDEX sale_day_idx ON sale(tenant_id, business_date);

CREATE TABLE stock_balance (
  tenant_id  uuid NOT NULL REFERENCES tenant(id),
  product_id text NOT NULL,
  qty_base   bigint NOT NULL,
  updated_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, product_id)
);

-- Stock that went negative, or any other difference someone must explain.
CREATE TABLE variance_case (
  tenant_id   uuid NOT NULL REFERENCES tenant(id),
  id          uuid NOT NULL,
  product_id  text NOT NULL,
  observed_qty_base bigint NOT NULL,
  status      text NOT NULL DEFAULT 'open' CHECK (status IN ('open','investigating','resolved','closed')),
  opened_at   timestamptz NOT NULL DEFAULT now(),
  resolution  text,
  PRIMARY KEY (tenant_id, id)
);

-- Background work. A Postgres queue rather than Redis: one less service to run, and
-- Redis 8+ is no longer under a licence we can rely on (research.md).
CREATE TABLE job (
  tenant_id   uuid NOT NULL REFERENCES tenant(id),
  id          uuid NOT NULL DEFAULT gen_random_uuid(),
  kind        text NOT NULL,
  payload     jsonb NOT NULL DEFAULT '{}',
  run_after   timestamptz NOT NULL DEFAULT now(),
  attempts    int NOT NULL DEFAULT 0,
  locked_at   timestamptz,
  done_at     timestamptz,
  last_error  text,
  PRIMARY KEY (tenant_id, id)
);
CREATE INDEX job_ready_idx ON job(run_after) WHERE done_at IS NULL;

CREATE TABLE audit_log (
  tenant_id  uuid NOT NULL REFERENCES tenant(id),
  id         bigserial,
  actor      text,
  action     text NOT NULL,
  subject    text NOT NULL,
  detail     jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, id)
);

-- ---------------------------------------------------------------- isolation

-- Read the tenant for this transaction. Returns NULL when unset, so every policy below
-- fails closed: no context means no rows, never all rows.
-- search_path is pinned: this function is what every isolation policy calls, and with a
-- mutable search_path a role that can prepend a schema could change what it resolves to.
CREATE OR REPLACE FUNCTION current_tenant() RETURNS uuid
LANGUAGE sql STABLE
SET search_path = pg_catalog, public
AS $$
  SELECT nullif(current_setting('app.tenant_id', true), '')::uuid
$$;

DO $$
DECLARE t text;
BEGIN
  FOREACH t IN ARRAY ARRAY['device','event','quarantine','sale','stock_balance','variance_case','job','audit_log']
  LOOP
    EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
    EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY', t);
    EXECUTE format(
      'CREATE POLICY tenant_isolation ON %I USING (tenant_id = current_tenant()) WITH CHECK (tenant_id = current_tenant())', t);
  END LOOP;
END $$;

-- the tenant table itself: a tenant may see only its own row
ALTER TABLE tenant ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_self ON tenant USING (id = current_tenant()) WITH CHECK (id = current_tenant());

-- ---------------------------------------------------------------- integrity

-- Events are a record of what happened. They are never edited or deleted.
CREATE OR REPLACE FUNCTION refuse_mutation() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog, public
AS $$
BEGIN
  RAISE EXCEPTION '% is append-only', TG_TABLE_NAME;
END $$;

CREATE TRIGGER event_no_update BEFORE UPDATE ON event FOR EACH ROW EXECUTE FUNCTION refuse_mutation();
CREATE TRIGGER event_no_delete BEFORE DELETE ON event FOR EACH ROW EXECUTE FUNCTION refuse_mutation();
CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit_log FOR EACH ROW EXECUTE FUNCTION refuse_mutation();
CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit_log FOR EACH ROW EXECUTE FUNCTION refuse_mutation();
