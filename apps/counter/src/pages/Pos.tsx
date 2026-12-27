// The billing screen (design.md SCR-05 and SCR-07).
//
// Rules this screen obeys, because a queue forms when it does not:
//  - the scan box always holds focus, so a scan is never lost to a stray click
//  - no modal blocks the sale path except tender and manager approval
//  - problems appear as inline notes next to the line, not as dialogs to dismiss
//  - every action has a key, and the keys are shown

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api, CartView, HeldBill, inr, qty, Status } from '../lib/api';
import { Tender } from '../components/Tender';
import { ApprovalOverlay } from '../components/ApprovalOverlay';
import { StatusStrip } from '../components/StatusStrip';

type Mode = { kind: 'cart' } | { kind: 'tender' } | { kind: 'held' } | { kind: 'search'; term: string };

export function Pos() {
  const [cart, setCart] = useState<CartView | null>(null);
  const [status, setStatus] = useState<Status | null>(null);
  const [mode, setMode] = useState<Mode>({ kind: 'cart' });
  const [selected, setSelected] = useState(1);
  const [notice, setNotice] = useState<{ tone: 'warn' | 'bad' | 'ok'; text: string } | null>(null);
  const [lastScanned, setLastScanned] = useState<string | null>(null);
  const [approval, setApproval] = useState<null | { action: string; amount?: number; onDone: (user: string) => void }>(null);
  const [held, setHeld] = useState<HeldBill[]>([]);
  const [results, setResults] = useState<{ id: string; name: string; price: number }[]>([]);
  const scanRef = useRef<HTMLInputElement>(null);

  const refresh = useCallback(async () => {
    const [c, s] = await Promise.all([api().cart(), api().status()]);
    setCart(c);
    setStatus(s);
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  // The scan box keeps focus whenever nothing else legitimately holds it. A scanner types
  // into whatever is focused; if focus drifts, the barcode lands nowhere and the cashier
  // has to scan again.
  useEffect(() => {
    if (mode.kind === 'cart') scanRef.current?.focus();
  }, [mode, cart]);

  const addByCode = async (code: string) => {
    const r = await api().scan(code);
    setCart(r.cart);
    if (!r.ok) {
      setNotice({ tone: 'warn', text: r.message ?? `No product for ${code}` });
    } else {
      setNotice(null);
      const line = r.cart.lines[r.cart.lines.length - 1];
      if (line) {
        setLastScanned(`${line.name}, ${inr(line.unitPrice)} each`);
        setSelected(line.lineNo);
        if (line.shortBy && line.shortBy > 0) {
          setNotice({ tone: 'warn', text: `${line.name}: shelf count was short by ${line.shortBy}. The sale stands and a stock check has been raised.` });
        } else if (line.expiresInDays !== undefined && line.expiresInDays <= 7) {
          setNotice({ tone: 'warn', text: `${line.name}: batch ${line.batch} expires in ${line.expiresInDays} days. Earliest-expiry batch selected.` });
        }
      }
    }
  };

  const needsApproval = (action: string, amount: number | undefined, run: (user: string) => void) =>
    setApproval({ action, amount, onDone: run });

  const onKey = async (e: KeyboardEvent) => {
    if (approval) return; // the overlay owns the keyboard while it is open
    const k = e.key;
    if (mode.kind === 'tender') return;
    if (mode.kind === 'held') {
      if (k === 'Escape') setMode({ kind: 'cart' });
      return;
    }
    if (mode.kind === 'search') {
      if (k === 'Escape') {
        setMode({ kind: 'cart' });
        setResults([]);
      }
      return;
    }
    switch (k) {
      case 'F1':
        e.preventDefault();
        setNotice({ tone: 'ok', text: 'F2 customer · F3 find · F4 quantity · F6 discount · F7 hold · F8 recall · F9 pay · Alt+R return · Alt+V void · Alt+P reprint' });
        break;
      case 'F2':
        e.preventDefault();
        setCart(await api().attachCustomer(cart?.customer ? null : 'C1'));
        break;
      case 'F3':
        e.preventDefault();
        setMode({ kind: 'search', term: '' });
        break;
      case 'F4': {
        e.preventDefault();
        const line = cart?.lines.find((l) => l.lineNo === selected);
        if (!line) break;
        const next = window.prompt(`Quantity for ${line.name}`, String(line.qtyBase));
        if (next) setCart(await api().setQty(selected, Number(next)));
        break;
      }
      case 'F6': {
        e.preventDefault();
        const line = cart?.lines.find((l) => l.lineNo === selected);
        if (!line) break;
        const amount = Number(window.prompt(`Discount in paise for ${line.name}`, '0') ?? 0);
        if (!amount) break;
        // a large discount is the classic shrinkage route, so it needs a manager
        if (amount > 5000) needsApproval('Discount', amount, async (user) => setCart(await api().setDiscount(selected, amount, user)));
        else setCart(await api().setDiscount(selected, amount));
        break;
      }
      case 'F7':
        e.preventDefault();
        if (cart?.lines.length) {
          setCart(await api().hold());
          setNotice({ tone: 'ok', text: 'Bill held. F8 brings it back.' });
          void refresh();
        }
        break;
      case 'F8':
        e.preventDefault();
        setHeld(await api().heldBills());
        setMode({ kind: 'held' });
        break;
      case 'F9':
        e.preventDefault();
        if (cart?.lines.length) setMode({ kind: 'tender' });
        break;
      case 'Delete': {
        e.preventDefault();
        const line = cart?.lines.find((l) => l.lineNo === selected);
        if (!line) break;
        if (line.total > 50000) needsApproval('Remove line', line.total, async () => setCart(await api().removeLine(selected)));
        else setCart(await api().removeLine(selected));
        break;
      }
      case 'ArrowUp':
        e.preventDefault();
        setSelected((s) => Math.max(1, s - 1));
        break;
      case 'ArrowDown':
        e.preventDefault();
        setSelected((s) => Math.min(cart?.lines.length ?? 1, s + 1));
        break;
      default:
        break;
    }
  };

  useEffect(() => {
    const h = (e: KeyboardEvent) => void onKey(e);
    window.addEventListener('keydown', h);
    return () => window.removeEventListener('keydown', h);
  });

  const totals = useMemo(
    () => ({
      items: cart ? `${cart.itemCount} ${cart.itemCount === 1 ? 'line' : 'lines'}, ${cart.unitCount} units` : '',
      total: cart?.total ?? 0,
    }),
    [cart],
  );

  if (!cart || !status) return <main className="loading">Starting the counter…</main>;

  return (
    <div className="pos-root">
      <StatusStrip status={status} />
      <main className="pos">
        <section className="tape">
          <table className="cart" aria-label="Items on this bill">
            <thead>
              <tr>
                <th scope="col">#</th>
                <th scope="col">Item</th>
                <th scope="col" className="num">Qty</th>
                <th scope="col" className="num">Rate</th>
                <th scope="col" className="num">Discount</th>
                <th scope="col" className="num">Amount</th>
              </tr>
            </thead>
            <tbody>
              {cart.lines.map((l) => (
                <tr key={l.lineNo} className={l.lineNo === selected ? 'sel' : ''} aria-selected={l.lineNo === selected}>
                  <td className="n">{l.lineNo}</td>
                  <td>
                    <div className="nm">{l.name}</div>
                    {l.hindi && <div className="hi" lang="hi">{l.hindi}</div>}
                  </td>
                  <td className="num">{qty(l.qtyBase, l.factor)}</td>
                  <td className="num">{inr(l.unitPrice)}</td>
                  <td className="num dsc">{l.discount ? inr(-l.discount) : ''}</td>
                  <td className="num amt">{inr(l.total)}</td>
                </tr>
              ))}
              {cart.lines.length === 0 && (
                <tr className="empty">
                  <td colSpan={6}>Scan an item to begin{status.heldCount > 0 ? `, or press F8 for ${status.heldCount} held bills` : ''}.</td>
                </tr>
              )}
            </tbody>
          </table>

          {notice && (
            <div className={`note ${notice.tone}`} role="status">
              {notice.text}
            </div>
          )}

          <div className="scan">
            <label htmlFor="scan">Scan or type item code</label>
            <input
              id="scan"
              ref={scanRef}
              autoComplete="off"
              placeholder="Scan an item"
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  const v = e.currentTarget.value.trim();
                  e.currentTarget.value = '';
                  if (v) void addByCode(v);
                }
              }}
            />
            {lastScanned && (
              <div className="last">
                <b>Last scanned</b> {lastScanned}
              </div>
            )}
          </div>
        </section>

        <aside className="sum">
          <div className="cust">
            <span>Customer</span>
            <b>{cart.customer ? cart.customer.name : 'Walk-in'}</b>
            <kbd>F2</kbd>
          </div>
          {cart.customer && (
            <p className="hint">
              Owes {inr(cart.customer.owes)} of {inr(cart.customer.limit)} limit
            </p>
          )}
          <dl className="lines">
            <div>
              <dt>Items</dt>
              <dd>{totals.items}</dd>
            </div>
            <div>
              <dt>Discount</dt>
              <dd>{cart.discount ? inr(-cart.discount) : inr(0)}</dd>
            </div>
            <div>
              <dt>GST included</dt>
              <dd>{inr(cart.tax)}</dd>
            </div>
            <div>
              <dt>Round off</dt>
              <dd>{inr(cart.roundOff)}</dd>
            </div>
          </dl>
          <div className="total">
            <span>To pay</span>
            <b data-testid="total">{inr(totals.total)}</b>
          </div>
          <button className="pay" onClick={() => cart.lines.length && setMode({ kind: 'tender' })} disabled={!cart.lines.length}>
            <kbd>F9</kbd> Pay
          </button>
          <div className="keys">
            {[['F2', 'Customer'], ['F3', 'Find item'], ['F4', 'Quantity'], ['F6', 'Discount'], ['F7', 'Hold'], ['F8', 'Recall']].map(([k, label]) => (
              <span className="keyhint" key={k}>
                <kbd>{k}</kbd>
                {label}
              </span>
            ))}
          </div>
        </aside>
      </main>

      {mode.kind === 'tender' && (
        <Tender
          cart={cart}
          onCancel={() => setMode({ kind: 'cart' })}
          onPaid={async (result) => {
            setMode({ kind: 'cart' });
            setNotice({
              tone: 'ok',
              text: `Bill ${result.invoiceNo} saved${result.change > 0 ? `, change ${inr(result.change)}` : ''}${result.printQueued ? '' : '. Printer is offline: the bill is saved and queued.'}`,
            });
            setLastScanned(null);
            await refresh();
          }}
          onApproval={needsApproval}
        />
      )}

      {mode.kind === 'held' && (
        <div className="panel" role="dialog" aria-label="Held bills">
          <h2>Held bills</h2>
          {held.length === 0 && <p className="hint">No held bills.</p>}
          <ul className="held">
            {held.map((h) => (
              <li key={h.id}>
                <button
                  onClick={async () => {
                    setCart(await api().recall(h.id));
                    setMode({ kind: 'cart' });
                    void refresh();
                  }}
                >
                  <span>{h.at}</span>
                  <span>{h.items} items</span>
                  <b>{inr(h.total)}</b>
                  {h.note && <em>{h.note}</em>}
                </button>
              </li>
            ))}
          </ul>
          <button className="ghost" onClick={() => setMode({ kind: 'cart' })}>
            <kbd>Esc</kbd> Back
          </button>
        </div>
      )}

      {mode.kind === 'search' && (
        <div className="panel" role="dialog" aria-label="Find item">
          <h2>Find an item</h2>
          <input
            autoFocus
            placeholder="Type part of the name"
            onChange={async (e) => setResults(await api().search(e.target.value))}
          />
          <ul className="results">
            {results.map((r) => (
              <li key={r.id}>
                <button
                  onClick={async () => {
                    setCart(await api().addProduct(r.id));
                    setMode({ kind: 'cart' });
                    setResults([]);
                  }}
                >
                  <span>{r.name}</span>
                  <b>{inr(r.price)}</b>
                </button>
              </li>
            ))}
          </ul>
          <button className="ghost" onClick={() => setMode({ kind: 'cart' })}>
            <kbd>Esc</kbd> Back
          </button>
        </div>
      )}

      {approval && (
        <ApprovalOverlay
          action={approval.action}
          amount={approval.amount}
          onCancel={() => setApproval(null)}
          onApproved={(user) => {
            const run = approval.onDone;
            setApproval(null);
            run(user);
          }}
        />
      )}
    </div>
  );
}
