-- Accounting controls (P1): period locks, expenses, purchase orders.

-- A locked period refuses new journal entries dated inside it. The table existed since
-- migration 1 but nothing enforced it, so locking was a label, not a control. This is the
-- control. Corrections to a locked period are posted as adjusting entries in an open one,
-- which is how an accountant would do it by hand.
CREATE TRIGGER journal_entry_period_lock
BEFORE INSERT ON journal_entry
WHEN EXISTS (
  SELECT 1 FROM accounting_period p
  WHERE p.tenant_id = NEW.tenant_id AND p.status = 'locked'
    AND (p.period = substr(NEW.business_date, 1, 7) OR p.period = NEW.business_date)
)
BEGIN
  SELECT RAISE(ABORT, 'the accounting period is locked');
END;

-- A lock cannot be quietly undone, and a period record cannot be removed.
CREATE TRIGGER accounting_period_no_reopen
BEFORE UPDATE ON accounting_period
WHEN OLD.status = 'locked' AND NEW.status <> 'locked'
BEGIN
  SELECT RAISE(ABORT, 'a locked period cannot be reopened; post an adjusting entry instead');
END;
CREATE TRIGGER accounting_period_no_delete
BEFORE DELETE ON accounting_period
WHEN OLD.status = 'locked'
BEGIN
  SELECT RAISE(ABORT, 'a locked period cannot be deleted');
END;

CREATE TABLE expense (
  id            TEXT PRIMARY KEY,
  tenant_id     TEXT NOT NULL REFERENCES tenant(id),
  business_date TEXT NOT NULL,
  category      TEXT NOT NULL,
  amount        INTEGER NOT NULL CHECK (amount > 0),
  paid_via      TEXT NOT NULL CHECK (paid_via IN ('cash','bank','upi','card')),
  note          TEXT,
  approved_by   TEXT REFERENCES app_user(id),
  created_at    TEXT NOT NULL
);

CREATE TABLE purchase_order (
  id          TEXT PRIMARY KEY,
  tenant_id   TEXT NOT NULL REFERENCES tenant(id),
  supplier_id TEXT NOT NULL REFERENCES supplier(id),
  po_no       TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open','closed','cancelled')),
  created_by  TEXT REFERENCES app_user(id),
  created_at  TEXT NOT NULL,
  UNIQUE (tenant_id, po_no)
);
CREATE TABLE purchase_order_line (
  id         TEXT PRIMARY KEY,
  po_id      TEXT NOT NULL REFERENCES purchase_order(id),
  tenant_id  TEXT NOT NULL REFERENCES tenant(id),
  product_id TEXT NOT NULL REFERENCES product(id),
  qty_base   INTEGER NOT NULL CHECK (qty_base > 0),
  unit_cost  INTEGER NOT NULL CHECK (unit_cost >= 0),
  UNIQUE (po_id, product_id)
);

-- which order a delivery or a supplier's bill answers, for the three-way match
ALTER TABLE goods_receipt ADD COLUMN po_id TEXT REFERENCES purchase_order(id);
ALTER TABLE supplier_invoice ADD COLUMN po_id TEXT REFERENCES purchase_order(id);
