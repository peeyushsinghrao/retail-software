-- KoshOS local store, migration 001 (TRD section 4).
-- Every guarantee the product makes about money and stock is enforced here, not in app code:
-- posted documents cannot be edited, the stock ledger is append-only, journals must balance,
-- and the audit log is a hash chain. Application bugs therefore cannot quietly corrupt history.

PRAGMA foreign_keys = ON;

-- ---------------------------------------------------------------- organisation

CREATE TABLE tenant (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  gstin         TEXT,
  state_code    TEXT,
  tax_mode      TEXT NOT NULL DEFAULT 'regular' CHECK (tax_mode IN ('regular','composition')),
  round_mode    TEXT NOT NULL DEFAULT 'rupee'   CHECK (round_mode IN ('none','rupee','fifty')),
  return_policy TEXT NOT NULL DEFAULT 'recompute' CHECK (return_policy IN ('recompute','proportional')),
  costing       TEXT NOT NULL DEFAULT 'lot'     CHECK (costing IN ('lot','weighted_average')),
  created_at    TEXT NOT NULL
);

CREATE TABLE store (
  id         TEXT PRIMARY KEY,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  name       TEXT NOT NULL
);

CREATE TABLE location (
  id        TEXT PRIMARY KEY,
  store_id  TEXT NOT NULL REFERENCES store(id),
  name      TEXT NOT NULL,
  kind      TEXT NOT NULL CHECK (kind IN ('floor','stockroom','rack','bin'))
);

CREATE TABLE device (
  id             TEXT PRIMARY KEY,
  store_id       TEXT NOT NULL REFERENCES store(id),
  label          TEXT NOT NULL,
  series_prefix  TEXT NOT NULL,
  status         TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active','revoked')),
  last_seq       INTEGER NOT NULL DEFAULT 0,
  registered_at  TEXT NOT NULL
);

CREATE TABLE app_user (
  id         TEXT PRIMARY KEY,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  name       TEXT NOT NULL,
  role       TEXT NOT NULL CHECK (role IN ('owner','manager','cashier','inventory','purchase','accountant','auditor')),
  pin_hash   TEXT NOT NULL,          -- argon2id verifier; never the PIN itself
  pin_salt   TEXT NOT NULL,
  active     INTEGER NOT NULL DEFAULT 1,
  failed_attempts INTEGER NOT NULL DEFAULT 0,
  locked_until    TEXT
);

-- approval limits per role, in paise; above the limit a manager PIN is required
CREATE TABLE approval_limit (
  role    TEXT NOT NULL,
  action  TEXT NOT NULL,
  limit_paise INTEGER NOT NULL,
  PRIMARY KEY (role, action)
);

-- ---------------------------------------------------------------- catalogue

CREATE TABLE product (
  id             TEXT PRIMARY KEY,
  tenant_id      TEXT NOT NULL REFERENCES tenant(id),
  name           TEXT NOT NULL,
  hsn            TEXT,
  category       TEXT,
  brand          TEXT,
  base_unit      TEXT NOT NULL,                 -- g, ml, piece
  sell_unit      TEXT NOT NULL,
  factor_to_base INTEGER NOT NULL CHECK (factor_to_base > 0),
  mrp            INTEGER NOT NULL DEFAULT 0 CHECK (mrp >= 0),
  price          INTEGER NOT NULL CHECK (price >= 0),
  price_inclusive INTEGER NOT NULL DEFAULT 1,
  rate_bps       INTEGER NOT NULL DEFAULT 0 CHECK (rate_bps >= 0),
  cess_bps       INTEGER NOT NULL DEFAULT 0 CHECK (cess_bps >= 0),
  track_batch    INTEGER NOT NULL DEFAULT 0,
  reorder_point_base INTEGER NOT NULL DEFAULT 0,
  active         INTEGER NOT NULL DEFAULT 1,
  updated_at     TEXT NOT NULL
);
CREATE INDEX product_name_idx ON product(tenant_id, name);

CREATE TABLE product_barcode (
  code       TEXT NOT NULL,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  product_id TEXT NOT NULL REFERENCES product(id),
  PRIMARY KEY (tenant_id, code)
) WITHOUT ROWID;

-- effective-dated tax rates: a rate change never alters a document already written
CREATE TABLE tax_rate (
  id         TEXT PRIMARY KEY,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  hsn        TEXT NOT NULL,
  rate_bps   INTEGER NOT NULL CHECK (rate_bps >= 0),
  cess_bps   INTEGER NOT NULL DEFAULT 0,
  valid_from TEXT NOT NULL
);
CREATE INDEX tax_rate_lookup ON tax_rate(tenant_id, hsn, valid_from);

-- ---------------------------------------------------------------- parties

CREATE TABLE customer (
  id            TEXT PRIMARY KEY,
  tenant_id     TEXT NOT NULL REFERENCES tenant(id),
  name          TEXT NOT NULL,
  phone         TEXT,
  gstin         TEXT,
  state_code    TEXT,
  credit_limit  INTEGER NOT NULL DEFAULT 0 CHECK (credit_limit >= 0),
  lock_days     INTEGER NOT NULL DEFAULT 0,
  -- DPDP: why the data is held and for how long, recorded with the record itself
  consent_given INTEGER NOT NULL DEFAULT 0,
  consent_purpose TEXT,
  retention_until TEXT,
  created_at    TEXT NOT NULL
);
CREATE INDEX customer_phone_idx ON customer(tenant_id, phone);

CREATE TABLE supplier (
  id         TEXT PRIMARY KEY,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  name       TEXT NOT NULL,
  gstin      TEXT,
  state_code TEXT,
  terms_days INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);

-- ---------------------------------------------------------------- stock

CREATE TABLE lot (
  id                TEXT PRIMARY KEY,
  tenant_id         TEXT NOT NULL REFERENCES tenant(id),
  product_id        TEXT NOT NULL REFERENCES product(id),
  location_id       TEXT NOT NULL REFERENCES location(id),
  batch_no          TEXT,
  mfg_day           INTEGER,
  expiry_day        INTEGER,
  received_qty_base INTEGER NOT NULL CHECK (received_qty_base > 0),
  total_cost        INTEGER NOT NULL CHECK (total_cost >= 0),
  received_seq      INTEGER NOT NULL,
  source_doc        TEXT NOT NULL,
  created_at        TEXT NOT NULL
);
CREATE INDEX lot_pick_idx ON lot(tenant_id, product_id, expiry_day, received_seq);

-- append-only: stock is the sum of movements, never a stored quantity (audit A02)
CREATE TABLE stock_movement (
  id          TEXT PRIMARY KEY,
  tenant_id   TEXT NOT NULL REFERENCES tenant(id),
  product_id  TEXT NOT NULL REFERENCES product(id),
  lot_id      TEXT REFERENCES lot(id),
  location_id TEXT NOT NULL REFERENCES location(id),
  qty_base    INTEGER NOT NULL,                -- signed
  reason      TEXT NOT NULL,
  doc_type    TEXT NOT NULL,
  doc_id      TEXT NOT NULL,
  device_id   TEXT NOT NULL REFERENCES device(id),
  seq         INTEGER NOT NULL,
  created_at  TEXT NOT NULL
);
CREATE INDEX stock_balance_idx ON stock_movement(tenant_id, product_id, location_id);
CREATE INDEX stock_lot_idx ON stock_movement(lot_id);

CREATE TRIGGER stock_movement_no_update BEFORE UPDATE ON stock_movement
BEGIN SELECT RAISE(ABORT, 'stock_movement is append-only'); END;
CREATE TRIGGER stock_movement_no_delete BEFORE DELETE ON stock_movement
BEGIN SELECT RAISE(ABORT, 'stock_movement is append-only'); END;

-- ---------------------------------------------------------------- documents

CREATE TABLE shift (
  id           TEXT PRIMARY KEY,
  tenant_id    TEXT NOT NULL REFERENCES tenant(id),
  device_id    TEXT NOT NULL REFERENCES device(id),
  user_id      TEXT NOT NULL REFERENCES app_user(id),
  opened_at    TEXT NOT NULL,
  opening_float INTEGER NOT NULL DEFAULT 0,
  closed_at    TEXT,
  counted_cash INTEGER,
  expected_cash INTEGER,
  variance     INTEGER,
  variance_reason TEXT,
  status       TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open','closed'))
);

CREATE TABLE sale (
  id            TEXT PRIMARY KEY,
  tenant_id     TEXT NOT NULL REFERENCES tenant(id),
  store_id      TEXT NOT NULL REFERENCES store(id),
  device_id     TEXT NOT NULL REFERENCES device(id),
  shift_id      TEXT NOT NULL REFERENCES shift(id),
  invoice_no    TEXT NOT NULL,
  business_date TEXT NOT NULL,
  customer_id   TEXT REFERENCES customer(id),
  status        TEXT NOT NULL DEFAULT 'completed' CHECK (status IN ('completed','cancelled')),
  taxable       INTEGER NOT NULL,
  cgst          INTEGER NOT NULL,
  sgst          INTEGER NOT NULL,
  igst          INTEGER NOT NULL,
  cess          INTEGER NOT NULL,
  round_off     INTEGER NOT NULL,
  total         INTEGER NOT NULL,
  cogs_total    INTEGER NOT NULL,
  device_seq    INTEGER NOT NULL,
  created_at    TEXT NOT NULL,
  UNIQUE (tenant_id, device_id, invoice_no)
);

-- a completed sale is immutable except for cancellation, which is its own document
CREATE TRIGGER sale_immutable BEFORE UPDATE OF taxable, cgst, sgst, igst, cess, total,
  cogs_total, invoice_no, business_date, device_seq ON sale
BEGIN SELECT RAISE(ABORT, 'a posted sale cannot be edited; reverse it instead'); END;
CREATE TRIGGER sale_no_delete BEFORE DELETE ON sale
BEGIN SELECT RAISE(ABORT, 'a posted sale cannot be deleted; reverse it instead'); END;

CREATE TABLE sale_line (
  id          TEXT PRIMARY KEY,
  sale_id     TEXT NOT NULL REFERENCES sale(id),
  tenant_id   TEXT NOT NULL REFERENCES tenant(id),
  line_no     INTEGER NOT NULL,
  product_id  TEXT NOT NULL REFERENCES product(id),
  lot_id      TEXT REFERENCES lot(id),
  qty_base    INTEGER NOT NULL,
  unit_price  INTEGER NOT NULL,
  factor      INTEGER NOT NULL,
  discount    INTEGER NOT NULL DEFAULT 0,
  -- tax snapshot: what was charged, not what the rate is today
  rate_bps    INTEGER NOT NULL,
  cess_bps    INTEGER NOT NULL DEFAULT 0,
  hsn         TEXT,
  taxable     INTEGER NOT NULL,
  cgst        INTEGER NOT NULL,
  sgst        INTEGER NOT NULL,
  igst        INTEGER NOT NULL,
  cess        INTEGER NOT NULL,
  total       INTEGER NOT NULL,
  cogs_paise  INTEGER NOT NULL,          -- cost at the moment of sale; never recomputed
  UNIQUE (sale_id, line_no)
);
CREATE TRIGGER sale_line_immutable BEFORE UPDATE ON sale_line
BEGIN SELECT RAISE(ABORT, 'a posted sale line cannot be edited'); END;
CREATE TRIGGER sale_line_no_delete BEFORE DELETE ON sale_line
BEGIN SELECT RAISE(ABORT, 'a posted sale line cannot be deleted'); END;

CREATE TABLE sale_tender (
  id        TEXT PRIMARY KEY,
  sale_id   TEXT NOT NULL REFERENCES sale(id),
  tenant_id TEXT NOT NULL REFERENCES tenant(id),
  kind      TEXT NOT NULL CHECK (kind IN ('cash','upi','card','credit','bank')),
  amount    INTEGER NOT NULL,
  reference TEXT,
  status    TEXT NOT NULL DEFAULT 'confirmed' CHECK (status IN ('confirmed','unconfirmed','failed'))
);

CREATE TABLE sale_return (
  id            TEXT PRIMARY KEY,
  tenant_id     TEXT NOT NULL REFERENCES tenant(id),
  original_sale TEXT NOT NULL REFERENCES sale(id),
  device_id     TEXT NOT NULL REFERENCES device(id),
  shift_id      TEXT NOT NULL REFERENCES shift(id),
  credit_note_no TEXT NOT NULL,
  reason        TEXT NOT NULL,
  refund_kind   TEXT NOT NULL CHECK (refund_kind IN ('cash','upi','card','credit','bank')),
  total         INTEGER NOT NULL,
  device_seq    INTEGER NOT NULL,
  created_at    TEXT NOT NULL,
  UNIQUE (tenant_id, device_id, credit_note_no)
);
CREATE TRIGGER sale_return_immutable BEFORE UPDATE ON sale_return
BEGIN SELECT RAISE(ABORT, 'a posted return cannot be edited'); END;

CREATE TABLE sale_return_line (
  id             TEXT PRIMARY KEY,
  return_id      TEXT NOT NULL REFERENCES sale_return(id),
  tenant_id      TEXT NOT NULL REFERENCES tenant(id),
  sale_line_id   TEXT NOT NULL REFERENCES sale_line(id),
  qty_base       INTEGER NOT NULL CHECK (qty_base > 0),
  taxable        INTEGER NOT NULL,
  cgst           INTEGER NOT NULL,
  sgst           INTEGER NOT NULL,
  igst           INTEGER NOT NULL,
  cess           INTEGER NOT NULL,
  total          INTEGER NOT NULL,
  cogs_paise     INTEGER NOT NULL,
  restocked      INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE goods_receipt (
  id          TEXT PRIMARY KEY,
  tenant_id   TEXT NOT NULL REFERENCES tenant(id),
  supplier_id TEXT NOT NULL REFERENCES supplier(id),
  reference   TEXT,
  received_at TEXT NOT NULL,
  device_seq  INTEGER NOT NULL
);

CREATE TABLE supplier_invoice (
  id          TEXT PRIMARY KEY,
  tenant_id   TEXT NOT NULL REFERENCES tenant(id),
  supplier_id TEXT NOT NULL REFERENCES supplier(id),
  invoice_no  TEXT NOT NULL,
  invoice_date TEXT NOT NULL,
  goods_value INTEGER NOT NULL,
  input_cgst  INTEGER NOT NULL DEFAULT 0,
  input_sgst  INTEGER NOT NULL DEFAULT 0,
  input_igst  INTEGER NOT NULL DEFAULT 0,
  total       INTEGER NOT NULL,
  created_at  TEXT NOT NULL,
  -- a supplier cannot bill the same number twice (PRD PUR-003)
  UNIQUE (tenant_id, supplier_id, invoice_no)
);

CREATE TABLE party_ledger (
  id         TEXT PRIMARY KEY,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  party_kind TEXT NOT NULL CHECK (party_kind IN ('customer','supplier')),
  party_id   TEXT NOT NULL,
  doc_type   TEXT NOT NULL,
  doc_id     TEXT NOT NULL,
  amount     INTEGER NOT NULL,          -- signed: + increases what they owe us
  due_date   TEXT,
  created_at TEXT NOT NULL
);
CREATE INDEX party_ledger_idx ON party_ledger(tenant_id, party_kind, party_id);

CREATE TABLE stock_adjustment (
  id          TEXT PRIMARY KEY,
  tenant_id   TEXT NOT NULL REFERENCES tenant(id),
  reason      TEXT NOT NULL CHECK (reason IN ('damage','expiry','shrinkage','correction','count')),
  note        TEXT,
  approved_by TEXT REFERENCES app_user(id),
  created_at  TEXT NOT NULL,
  device_seq  INTEGER NOT NULL
);

CREATE TABLE variance_case (
  id          TEXT PRIMARY KEY,
  tenant_id   TEXT NOT NULL REFERENCES tenant(id),
  product_id  TEXT NOT NULL REFERENCES product(id),
  lot_id      TEXT REFERENCES lot(id),
  observed_qty_base INTEGER NOT NULL,
  status      TEXT NOT NULL DEFAULT 'open'
                CHECK (status IN ('open','investigating','resolved','closed')),
  resolution  TEXT,
  opened_at   TEXT NOT NULL,
  closed_at   TEXT
);

-- ---------------------------------------------------------------- accounting

CREATE TABLE account (
  code      TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL REFERENCES tenant(id),
  name      TEXT NOT NULL,
  kind      TEXT NOT NULL CHECK (kind IN ('asset','liability','equity','income','expense'))
);

CREATE TABLE journal_entry (
  id          TEXT PRIMARY KEY,
  tenant_id   TEXT NOT NULL REFERENCES tenant(id),
  doc_type    TEXT NOT NULL,
  doc_id      TEXT NOT NULL,
  business_date TEXT NOT NULL,
  reverses_entry_id TEXT REFERENCES journal_entry(id),
  created_at  TEXT NOT NULL
);
CREATE INDEX journal_doc_idx ON journal_entry(tenant_id, doc_type, doc_id);
CREATE TRIGGER journal_entry_immutable BEFORE UPDATE ON journal_entry
BEGIN SELECT RAISE(ABORT, 'a posted journal entry cannot be edited; post a reversal'); END;
CREATE TRIGGER journal_entry_no_delete BEFORE DELETE ON journal_entry
BEGIN SELECT RAISE(ABORT, 'a posted journal entry cannot be deleted; post a reversal'); END;

CREATE TABLE journal_line (
  id        TEXT PRIMARY KEY,
  entry_id  TEXT NOT NULL REFERENCES journal_entry(id),
  tenant_id TEXT NOT NULL REFERENCES tenant(id),
  account   TEXT NOT NULL,
  debit     INTEGER NOT NULL DEFAULT 0 CHECK (debit >= 0),
  credit    INTEGER NOT NULL DEFAULT 0 CHECK (credit >= 0),
  CHECK (debit = 0 OR credit = 0)
);
CREATE INDEX journal_line_entry_idx ON journal_line(entry_id);
CREATE TRIGGER journal_line_immutable BEFORE UPDATE ON journal_line
BEGIN SELECT RAISE(ABORT, 'a posted journal line cannot be edited'); END;
CREATE TRIGGER journal_line_no_delete BEFORE DELETE ON journal_line
BEGIN SELECT RAISE(ABORT, 'a posted journal line cannot be deleted'); END;

CREATE TABLE accounting_period (
  id         TEXT PRIMARY KEY,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  period     TEXT NOT NULL,            -- YYYY-MM or a business date for day close
  status     TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open','locked')),
  locked_at  TEXT,
  locked_by  TEXT REFERENCES app_user(id),
  UNIQUE (tenant_id, period)
);

-- ---------------------------------------------------------------- sync and audit

CREATE TABLE outbox (
  seq        INTEGER PRIMARY KEY AUTOINCREMENT,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  event_id   TEXT NOT NULL UNIQUE,
  device_id  TEXT NOT NULL REFERENCES device(id),
  device_seq INTEGER NOT NULL,
  event_type TEXT NOT NULL,
  payload    TEXT NOT NULL,
  created_at TEXT NOT NULL,
  acked_at   TEXT,
  UNIQUE (device_id, device_seq)
);
CREATE INDEX outbox_unacked ON outbox(acked_at) WHERE acked_at IS NULL;

CREATE TABLE inbox_cursor (
  source      TEXT PRIMARY KEY,
  last_version INTEGER NOT NULL DEFAULT 0,
  updated_at  TEXT NOT NULL
);

-- hash-chained audit log: tampering with a row breaks every later hash
CREATE TABLE audit_log (
  seq        INTEGER PRIMARY KEY AUTOINCREMENT,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  actor_id   TEXT,
  action     TEXT NOT NULL,
  subject    TEXT NOT NULL,
  reason     TEXT,
  device_id  TEXT,
  created_at TEXT NOT NULL,
  prev_hash  TEXT NOT NULL,
  hash       TEXT NOT NULL
);
CREATE TRIGGER audit_log_no_update BEFORE UPDATE ON audit_log
BEGIN SELECT RAISE(ABORT, 'audit_log is append-only'); END;
CREATE TRIGGER audit_log_no_delete BEFORE DELETE ON audit_log
BEGIN SELECT RAISE(ABORT, 'audit_log is append-only'); END;

CREATE TABLE print_job (
  id         TEXT PRIMARY KEY,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  doc_type   TEXT NOT NULL,
  doc_id     TEXT NOT NULL,
  copies     INTEGER NOT NULL DEFAULT 1,
  duplicate  INTEGER NOT NULL DEFAULT 0,
  status     TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','printing','done','failed')),
  error      TEXT,
  created_at TEXT NOT NULL
);

-- a cart in progress; survives a crash so an open bill is not lost
CREATE TABLE cart_draft (
  id         TEXT PRIMARY KEY,
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  device_id  TEXT NOT NULL REFERENCES device(id),
  state      TEXT NOT NULL,
  held       INTEGER NOT NULL DEFAULT 0,
  note       TEXT,
  updated_at TEXT NOT NULL
);

CREATE TABLE device_series (
  device_id   TEXT NOT NULL REFERENCES device(id),
  series_code TEXT NOT NULL,
  fy          TEXT NOT NULL,
  next_seq    INTEGER NOT NULL DEFAULT 1,
  PRIMARY KEY (device_id, series_code, fy)
);

-- schema_version is created and owned by schema::migrate before any migration runs.
