// The back office. One screen per question an owner actually asks:
// what happened today, what needs me, what is on the shelf, who owes me, what do I file.

import { useCallback, useEffect, useState } from 'react';
import { Attention, DayBook, GstReturn, KhataRow, ProfitAndLoss, StockRow, api, inr, pct, qty } from '../lib/api';
import { Basis } from '../components/Basis';

type Tab = 'today' | 'attention' | 'stock' | 'khata' | 'gst' | 'books';

const TABS: { id: Tab; label: string }[] = [
  { id: 'today', label: 'Today' },
  { id: 'attention', label: 'Needs you' },
  { id: 'stock', label: 'Stock' },
  { id: 'khata', label: 'Khata' },
  { id: 'gst', label: 'GST' },
  { id: 'books', label: 'Books' },
];

export function App() {
  const [tab, setTab] = useState<Tab>('today');
  const [attention, setAttention] = useState<Attention[]>([]);

  const refreshAttention = useCallback(async () => setAttention(await api().attention()), []);
  useEffect(() => {
    void refreshAttention();
  }, [refreshAttention]);

  return (
    <div className="shell">
      <header className="top">
        <h1>KoshOS</h1>
        <nav>
          {TABS.map((t) => (
            <button key={t.id} className={tab === t.id ? 'on' : ''} onClick={() => setTab(t.id)} aria-current={tab === t.id ? 'page' : undefined}>
              {t.label}
              {t.id === 'attention' && attention.length > 0 && <span className="count">{attention.length}</span>}
            </button>
          ))}
        </nav>
      </header>
      <main>
        {tab === 'today' && <Today />}
        {tab === 'attention' && <Needs items={attention} onResolved={refreshAttention} />}
        {tab === 'stock' && <Stock />}
        {tab === 'khata' && <Khata />}
        {tab === 'gst' && <Gst />}
        {tab === 'books' && <Books />}
      </main>
    </div>
  );
}

function useAsync<T>(fn: () => Promise<T>, deps: unknown[]) {
  const [state, setState] = useState<{ data?: T; error?: string; loading: boolean }>({ loading: true });
  useEffect(() => {
    let live = true;
    setState({ loading: true });
    fn()
      .then((data) => live && setState({ data, loading: false }))
      .catch((e) => live && setState({ error: e instanceof Error ? e.message : String(e), loading: false }));
    return () => {
      live = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);
  return state;
}

function Panel({ loading, error, children }: { loading: boolean; error?: string; children: React.ReactNode }) {
  if (loading) return <p className="muted">Loading…</p>;
  if (error)
    return (
      <p className="note bad" role="alert">
        {error} Nothing has been changed. Try again, or check that the counter has synced.
      </p>
    );
  return <>{children}</>;
}

function Today() {
  const today = new Date().toISOString().slice(0, 10);
  const { data, error, loading } = useAsync<DayBook>(() => api().dayBook(today), [today]);
  return (
    <section>
      <h2>Today</h2>
      <Panel loading={loading} error={error}>
        {data && (
          <>
            <div className="cards">
              <Card label="Sales" figure={data.sales} big />
              <Card label="Gross profit" figure={data.grossProfit} hint="Sales without tax, less what the goods cost." />
              <Card label="Tax collected" figure={data.taxCollected} hint="Held for the government, not income." />
              <Card label="Average bill" figure={data.averageBill} />
            </div>
            <p className="muted">
              {data.bills} {data.bills === 1 ? 'bill' : 'bills'}
            </p>

            <h3>Money taken</h3>
            <table className="grid">
              <thead>
                <tr>
                  <th scope="col">How</th>
                  <th scope="col" className="num">Amount</th>
                  <th scope="col">State</th>
                </tr>
              </thead>
              <tbody>
                {data.byTender.map((t) => (
                  <tr key={t.kind}>
                    <td>{t.kind}</td>
                    <td className="num">{inr(t.amount)}</td>
                    <td>{t.confirmed ? <span className="chip ok">Received</span> : <span className="chip warn">Not confirmed</span>}</td>
                  </tr>
                ))}
              </tbody>
            </table>

            <h3>Cash</h3>
            <table className="grid">
              <tbody>
                <tr>
                  <th scope="row">Expected in the drawer</th>
                  <td className="num">{inr(data.cashExpected.value)}</td>
                </tr>
                <tr>
                  <th scope="row">Counted</th>
                  <td className="num">{data.cashCounted === null ? <span className="muted">not counted yet</span> : inr(data.cashCounted)}</td>
                </tr>
                {data.cashCounted !== null && (
                  <tr>
                    <th scope="row">Difference</th>
                    <td className={`num ${data.cashCounted - data.cashExpected.value === 0 ? '' : 'bad-text'}`}>
                      {inr(data.cashCounted - data.cashExpected.value)}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </>
        )}
      </Panel>
    </section>
  );
}

function Card({ label, figure, big, hint }: { label: string; figure: { value: number; basis: 'verified' | 'estimate' | 'forecast'; note?: string }; big?: boolean; hint?: string }) {
  return (
    <div className={`card ${big ? 'big' : ''}`}>
      <span className="lbl">{label}</span>
      <b data-testid={`card-${label.toLowerCase().replace(/ /g, '-')}`}>{inr(figure.value)}</b>
      <Basis basis={figure.basis} note={figure.note} />
      {hint && <p className="hint">{hint}</p>}
    </div>
  );
}

function Needs({ items, onResolved }: { items: Attention[]; onResolved: () => void }) {
  const [busy, setBusy] = useState<string | null>(null);
  if (items.length === 0)
    return (
      <section>
        <h2>Needs you</h2>
        <p className="empty">Nothing is waiting. Anything that needs a decision will appear here.</p>
      </section>
    );
  return (
    <section>
      <h2>Needs you</h2>
      <ul className="needs">
        {items.map((a) => (
          <li key={a.id} className={a.kind}>
            <div>
              <b>{a.title}</b>
              <p>{a.detail}</p>
              <span className="muted">{a.since}</span>
            </div>
            {a.amount !== undefined && <span className="amt">{inr(a.amount)}</span>}
            <div className="act">
              <span className="hint">{a.action}</span>
              {a.kind === 'variance' && (
                <button
                  disabled={busy === a.id}
                  onClick={async () => {
                    const why = window.prompt('What happened? This is recorded against the case.');
                    if (!why) return;
                    setBusy(a.id);
                    try {
                      await api().resolveVariance(a.id, why);
                      onResolved();
                    } finally {
                      setBusy(null);
                    }
                  }}
                >
                  Resolve
                </button>
              )}
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}

function Stock() {
  const [q, setQ] = useState('');
  const { data, error, loading } = useAsync<StockRow[]>(() => api().stock(q), [q]);
  return (
    <section>
      <h2>Stock</h2>
      <input className="search" placeholder="Find an item" value={q} onChange={(e) => setQ(e.target.value)} aria-label="Find an item" />
      <Panel loading={loading} error={error}>
        <table className="grid">
          <thead>
            <tr>
              <th scope="col">Item</th>
              <th scope="col" className="num">On hand</th>
              <th scope="col" className="num">Value at cost</th>
              <th scope="col" className="num">Days of cover</th>
              <th scope="col">Nearest expiry</th>
            </tr>
          </thead>
          <tbody>
            {(data ?? []).map((r) => (
              <tr key={r.productId} className={r.qtyBase < 0 ? 'bad-row' : r.qtyBase <= r.reorderPoint ? 'warn-row' : ''}>
                <td>{r.name}</td>
                <td className="num">
                  {qty(r.qtyBase, r.factor, r.unit)}
                  {r.qtyBase < 0 && <span className="chip bad">below zero</span>}
                  {r.qtyBase >= 0 && r.qtyBase <= r.reorderPoint && <span className="chip warn">reorder</span>}
                </td>
                <td className="num">{inr(r.valueAtCost)}</td>
                <td className="num">
                  {r.daysOfCover ? (
                    <>
                      {r.daysOfCover.value} <Basis basis={r.daysOfCover.basis} note={r.daysOfCover.note} />
                    </>
                  ) : (
                    <span className="muted">not enough history</span>
                  )}
                </td>
                <td>{r.nearestExpiry ?? <span className="muted">—</span>}</td>
              </tr>
            ))}
            {data?.length === 0 && (
              <tr>
                <td colSpan={5} className="empty">
                  No items match “{q}”.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </Panel>
    </section>
  );
}

function Khata() {
  const { data, error, loading } = useAsync<KhataRow[]>(() => api().khata(), []);
  const total = (data ?? []).reduce((a, r) => a + r.owes, 0);
  return (
    <section>
      <h2>Khata</h2>
      <Panel loading={loading} error={error}>
        <p className="lead">
          {inr(total)} is owed across {data?.length ?? 0} {data?.length === 1 ? 'customer' : 'customers'}.
        </p>
        <table className="grid">
          <thead>
            <tr>
              <th scope="col">Customer</th>
              <th scope="col" className="num">Owes</th>
              <th scope="col" className="num">Limit</th>
              <th scope="col" className="num">Oldest</th>
              <th scope="col">Last paid</th>
            </tr>
          </thead>
          <tbody>
            {(data ?? []).map((r) => (
              <tr key={r.customerId} className={r.owes > r.limit ? 'bad-row' : ''}>
                <td>
                  {r.name}
                  {r.phone && <span className="muted"> · {r.phone}</span>}
                </td>
                <td className="num">
                  {inr(r.owes)}
                  {r.owes > r.limit && <span className="chip bad">over limit</span>}
                </td>
                <td className="num">{inr(r.limit)}</td>
                <td className="num">{r.oldestDays} days</td>
                <td>{r.lastPaid ?? <span className="muted">never</span>}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </Panel>
    </section>
  );
}

function monthRange() {
  const now = new Date();
  const from = new Date(now.getFullYear(), now.getMonth(), 1).toISOString().slice(0, 10);
  const to = new Date(now.getFullYear(), now.getMonth() + 1, 0).toISOString().slice(0, 10);
  return { from, to };
}

function Gst() {
  const [{ from, to }, setRange] = useState(monthRange());
  const { data, error, loading } = useAsync<GstReturn>(() => api().gstReturn(from, to), [from, to]);
  return (
    <section>
      <h2>GST</h2>
      <div className="range">
        <label>
          From <input type="date" value={from} onChange={(e) => setRange((r) => ({ ...r, from: e.target.value }))} />
        </label>
        <label>
          To <input type="date" value={to} onChange={(e) => setRange((r) => ({ ...r, to: e.target.value }))} />
        </label>
      </div>
      <Panel loading={loading} error={error}>
        {data && (
          <>
            <p className="note warn" role="note" data-testid="gst-notice">
              {data.notice}
            </p>

            <h3>GSTR-3B, outward supplies</h3>
            <table className="grid">
              <tbody>
                <tr>
                  <th scope="row">Taxable value</th>
                  <td className="num">{inr(data.summary3b.taxable)}</td>
                </tr>
                <tr>
                  <th scope="row">CGST</th>
                  <td className="num">{inr(data.summary3b.cgst)}</td>
                </tr>
                <tr>
                  <th scope="row">SGST</th>
                  <td className="num">{inr(data.summary3b.sgst)}</td>
                </tr>
                <tr>
                  <th scope="row">IGST</th>
                  <td className="num">{inr(data.summary3b.igst)}</td>
                </tr>
                <tr>
                  <th scope="row">Nil rated and exempt</th>
                  <td className="num">{inr(data.summary3b.nilRatedExempt)}</td>
                </tr>
              </tbody>
            </table>

            <h3>GSTR-1, sales to unregistered buyers</h3>
            <table className="grid">
              <thead>
                <tr>
                  <th scope="col">Place of supply</th>
                  <th scope="col" className="num">Rate</th>
                  <th scope="col" className="num">Taxable</th>
                  <th scope="col" className="num">CGST</th>
                  <th scope="col" className="num">SGST</th>
                  <th scope="col" className="num">Bills</th>
                </tr>
              </thead>
              <tbody>
                {data.b2c.map((r) => (
                  <tr key={r.rateBps}>
                    <td>{r.placeOfSupply}</td>
                    <td className="num">{pct(r.rateBps)}</td>
                    <td className="num">{inr(r.taxable)}</td>
                    <td className="num">{inr(r.cgst)}</td>
                    <td className="num">{inr(r.sgst)}</td>
                    <td className="num">{r.invoices}</td>
                  </tr>
                ))}
              </tbody>
            </table>

            <h3>HSN summary</h3>
            <table className="grid">
              <thead>
                <tr>
                  <th scope="col">HSN</th>
                  <th scope="col">Item</th>
                  <th scope="col" className="num">Quantity</th>
                  <th scope="col" className="num">Taxable</th>
                  <th scope="col" className="num">Total</th>
                </tr>
              </thead>
              <tbody>
                {data.hsn.map((r) => (
                  <tr key={r.hsn} className={r.hsn === '(not set)' ? 'warn-row' : ''}>
                    <td>
                      {r.hsn}
                      {r.hsn === '(not set)' && <span className="chip warn">needs a code</span>}
                    </td>
                    <td>{r.description}</td>
                    <td className="num">{qty(r.qtyBase, r.factor, r.uqc)}</td>
                    <td className="num">{inr(r.taxable)}</td>
                    <td className="num">{inr(r.total)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            {data.hsn.some((r) => r.hsn === '(not set)') && (
              <p className="note warn">
                Some items have no HSN code. The return cannot be filed until they do. KoshOS will not guess a code,
                because a wrong one is a wrong return.
              </p>
            )}
          </>
        )}
      </Panel>
    </section>
  );
}

function Books() {
  const { from, to } = monthRange();
  const pl = useAsync<ProfitAndLoss>(() => api().profitAndLoss(from, to), [from, to]);
  const tb = useAsync(() => api().trialBalance(to), [to]);
  const totals = (tb.data ?? []).reduce((a, r) => ({ d: a.d + r.debit, c: a.c + r.credit }), { d: 0, c: 0 });
  return (
    <section>
      <h2>Books</h2>
      <h3>Profit and loss, this month</h3>
      <Panel loading={pl.loading} error={pl.error}>
        {pl.data && (
          <table className="grid">
            <tbody>
              <tr>
                <th scope="row">Sales without tax</th>
                <td className="num">{inr(pl.data.salesExTax)}</td>
              </tr>
              <tr>
                <th scope="row">Less returns</th>
                <td className="num">{inr(-pl.data.returnsExTax)}</td>
              </tr>
              <tr className="sub">
                <th scope="row">Net sales</th>
                <td className="num">{inr(pl.data.netSales)}</td>
              </tr>
              <tr>
                <th scope="row">Cost of goods sold</th>
                <td className="num">{inr(-pl.data.costOfGoodsSold)}</td>
              </tr>
              <tr className="sub">
                <th scope="row">Gross profit</th>
                <td className="num">{inr(pl.data.grossProfit)}</td>
              </tr>
              <tr>
                <th scope="row">Expenses</th>
                <td className="num">{inr(-pl.data.expenses)}</td>
              </tr>
              <tr className="total-row">
                <th scope="row">Net profit</th>
                <td className="num" data-testid="net-profit">{inr(pl.data.netProfit)}</td>
              </tr>
            </tbody>
          </table>
        )}
      </Panel>

      <h3>Trial balance</h3>
      <Panel loading={tb.loading} error={tb.error}>
        <table className="grid">
          <thead>
            <tr>
              <th scope="col">Account</th>
              <th scope="col" className="num">Debit</th>
              <th scope="col" className="num">Credit</th>
            </tr>
          </thead>
          <tbody>
            {(tb.data ?? []).map((r) => (
              <tr key={r.account}>
                <td>{r.name}</td>
                <td className="num">{r.debit ? inr(r.debit) : ''}</td>
                <td className="num">{r.credit ? inr(r.credit) : ''}</td>
              </tr>
            ))}
            <tr className="total-row">
              <th scope="row">Total</th>
              <td className="num" data-testid="tb-debit">{inr(totals.d)}</td>
              <td className="num" data-testid="tb-credit">{inr(totals.c)}</td>
            </tr>
          </tbody>
        </table>
        {totals.d !== totals.c && (
          <p className="note bad" role="alert">
            The books do not balance: debits are {inr(totals.d)} and credits are {inr(totals.c)}. This should never
            happen. Do not file anything from these figures; raise it before trading further.
          </p>
        )}
      </Panel>
    </section>
  );
}
