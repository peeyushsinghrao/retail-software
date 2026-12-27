// Taking payment (design.md SCR-07). Split tenders are normal here: cash plus UPI is the
// common case in a kirana. The sale completes only when the remaining amount is zero.
import { useEffect, useRef, useState } from 'react';
import { api, CartView, inr, SaleResult } from '../lib/api';

const KINDS = [
  { key: 'c', kind: 'cash', label: 'Cash' },
  { key: 'u', kind: 'upi', label: 'UPI' },
  { key: 'd', kind: 'card', label: 'Card' },
  { key: 'k', kind: 'credit', label: 'Customer credit' },
] as const;

export function Tender({
  cart,
  onCancel,
  onPaid,
  onApproval,
}: {
  cart: CartView;
  onCancel: () => void;
  onPaid: (r: SaleResult) => void;
  onApproval: (action: string, amount: number | undefined, run: (user: string) => void) => void;
}) {
  const [amounts, setAmounts] = useState<Record<string, number>>({});
  const [active, setActive] = useState<string>('cash');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  const paid = Object.values(amounts).reduce((a, b) => a + b, 0);
  const remaining = cart.total - paid;
  const change = paid > cart.total ? paid - cart.total : 0;

  useEffect(() => inputRef.current?.focus(), [active]);

  const complete = async (approvedBy?: string) => {
    if (remaining > 0) return;
    const credit = amounts['credit'] ?? 0;
    if (credit > 0 && cart.customer && cart.customer.owes + credit > cart.customer.limit && !approvedBy) {
      onApproval('Credit over the limit', credit, (user) => void complete(user));
      return;
    }
    setBusy(true);
    try {
      const tenders = Object.entries(amounts)
        .filter(([, v]) => v > 0)
        .map(([kind, amount]) => ({ kind, amount: kind === 'cash' ? amount - change : amount }));
      onPaid(await api().pay(tenders));
    } catch (e) {
      // the sale was not saved: say so plainly, because the cashier must not assume it was
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  const onKey = (e: React.KeyboardEvent) => {
    const hit = KINDS.find((k) => k.key === e.key.toLowerCase());
    if (hit) {
      e.preventDefault();
      setActive(hit.kind);
      return;
    }
    if (e.key === '=') {
      e.preventDefault();
      setAmounts((a) => ({ ...a, [active]: (a[active] ?? 0) + Math.max(0, remaining) }));
      return;
    }
    if (e.key === 'Escape') onCancel();
    if (e.key === 'Enter' && remaining <= 0) void complete();
  };

  return (
    <section className="tender" onKeyDown={onKey} aria-label="Payment">
      <div className="total">
        <span>{remaining > 0 ? 'Remaining' : change > 0 ? 'Change due' : 'Remaining'}</span>
        <b data-testid="remaining">{inr(remaining > 0 ? remaining : change)}</b>
      </div>

      <ul className="tl">
        {KINDS.map((k) => (
          <li key={k.kind} className={amounts[k.kind] ? 'on' : ''}>
            <span>
              <kbd>{k.key.toUpperCase()}</kbd> {k.label}
            </span>
            {active === k.kind ? (
              <input
                ref={inputRef}
                inputMode="numeric"
                aria-label={`${k.label} amount in rupees`}
                defaultValue={amounts[k.kind] ? (amounts[k.kind]! / 100).toFixed(2) : ''}
                onChange={(e) => {
                  const rupees = Number(e.target.value || 0);
                  setAmounts((a) => ({ ...a, [k.kind]: Math.round(rupees * 100) }));
                }}
              />
            ) : (
              <b>{inr(amounts[k.kind] ?? 0)}</b>
            )}
            {k.kind !== 'cash' && (amounts[k.kind] ?? 0) > 0 && <em className="chip warn">Not confirmed</em>}
          </li>
        ))}
      </ul>

      <div className="quick">
        <button onClick={() => setAmounts((a) => ({ ...a, [active]: (a[active] ?? 0) + Math.max(0, remaining) }))}>Exact</button>
        {[50000, 100000, 200000].map((v) => (
          <button key={v} onClick={() => setAmounts((a) => ({ ...a, [active]: (a[active] ?? 0) + v }))}>
            {inr(v)}
          </button>
        ))}
      </div>

      {error && (
        <div className="note bad" role="alert">
          <b>The sale was not saved.</b> {error} Nothing has been charged. Try again, or call a manager.
        </div>
      )}

      <button className="pay" disabled={remaining > 0 || busy} onClick={() => void complete()} data-testid="complete">
        <kbd>Enter</kbd> {busy ? 'Saving…' : 'Complete sale'}
      </button>
      <button className="ghost" onClick={onCancel}>
        <kbd>Esc</kbd> Back to the bill
      </button>
      <p className="hint">UPI and card stay listed at shift close until you mark the money received.</p>
    </section>
  );
}
