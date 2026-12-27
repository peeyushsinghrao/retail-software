// How a figure was arrived at.
//
// An owner reading a dashboard cannot tell a counted number from a projected one unless the
// screen says so. Mixing them is how someone orders stock against a forecast they thought
// was a fact, so every figure that is not simply counted carries this.

import { Basis as BasisKind } from '../lib/api';

const WORDS: Record<BasisKind, { label: string; meaning: string }> = {
  verified: { label: 'counted', meaning: 'Added up from bills that were actually rung.' },
  estimate: { label: 'estimate', meaning: 'Worked out from recent trade. It can be wrong.' },
  forecast: { label: 'projection', meaning: 'A guess at what is coming. It is not a fact.' },
};

export function Basis({ basis, note }: { basis: BasisKind; note?: string }) {
  const w = WORDS[basis];
  return (
    <span className={`basis ${basis}`} title={note ?? w.meaning}>
      {w.label}
    </span>
  );
}
