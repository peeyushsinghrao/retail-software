// Manager approval (design.md SCR-36). The only modal besides tender on the sale path.
// It works offline: the PIN is checked against the local store.
import { useState } from 'react';
import { api, inr } from '../lib/api';

export function ApprovalOverlay({
  action,
  amount,
  onCancel,
  onApproved,
}: {
  action: string;
  amount?: number;
  onCancel: () => void;
  onApproved: (user: string) => void;
}) {
  const [pin, setPin] = useState('');
  const [reason, setReason] = useState('');
  const [error, setError] = useState<string | null>(null);

  const submit = async () => {
    const r = await api().approve(pin, { action, amount, reasons: [reason] });
    if (r.ok && r.user) onApproved(r.user);
    else setError(r.message ?? 'That PIN was not recognised.');
  };

  return (
    <div className="overlay" role="dialog" aria-modal="true" aria-label={`${action} needs approval`}>
      <div className="card">
        <h2>{action} needs a manager</h2>
        {amount !== undefined && <p className="amount">{inr(amount)}</p>}
        <label>
          Reason
          <input value={reason} onChange={(e) => setReason(e.target.value)} placeholder="Why is this needed?" />
        </label>
        <label>
          Manager PIN
          <input
            type="password"
            autoFocus
            inputMode="numeric"
            value={pin}
            onChange={(e) => setPin(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && void submit()}
          />
        </label>
        {error && <p className="note bad" role="alert">{error}</p>}
        <div className="actions">
          <button className="ghost" onClick={onCancel}>
            <kbd>Esc</kbd> Cancel
          </button>
          <button className="pay narrow" onClick={() => void submit()} data-testid="approve">
            Approve
          </button>
        </div>
        <p className="hint">This approval is recorded with your name, the reason and the amount.</p>
      </div>
    </div>
  );
}
