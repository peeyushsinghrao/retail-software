// The strip along the top (design.md section 3). It is always visible and never blocks work:
// a cashier should be able to tell at a glance whether printing and syncing are healthy.
import { Status } from '../lib/api';

function Chip({ tone, children }: { tone: 'ok' | 'warn' | 'bad'; children: React.ReactNode }) {
  return <span className={`chip ${tone}`}>{children}</span>;
}

export function StatusStrip({ status }: { status: Status }) {
  const hours = Math.floor(status.shiftOpenMinutes / 60);
  const mins = status.shiftOpenMinutes % 60;
  return (
    <header className="strip">
      <div className="who">
        <b>{status.store}</b>
        <span>{status.counter}</span>
        <span>Cashier: {status.user}</span>
        <span>
          Shift open {hours} h {mins} min
        </span>
      </div>
      <div className="chips">
        {status.online ? (
          <Chip tone="ok">Online, synced</Chip>
        ) : (
          <Chip tone="warn">
            Offline, {status.pendingEvents} waiting{status.oldestPendingMinutes > 0 ? ` (${status.oldestPendingMinutes} min)` : ''}
          </Chip>
        )}
        <Chip tone={status.printer}>{status.printer === 'ok' ? 'Printer ready' : 'Printer offline'}</Chip>
        <Chip tone={status.scale.state}>{status.scale.reading ? `Scale ${status.scale.reading}` : 'Scale not connected'}</Chip>
        {status.heldCount > 0 && <Chip tone="warn">{status.heldCount} bills on hold</Chip>}
      </div>
    </header>
  );
}
