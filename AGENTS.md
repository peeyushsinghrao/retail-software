# AGENTS.md — KoshOS project rules

## Authority order when sources conflict
1. Latest explicit project-owner decision. 2. Earlier unsuperseded owner decisions. 3. Full conversation transcript. 4. Approved project documents. 5. Existing research/evidence. 6. Current official external documentation. 7. Recommendations and inference.
Unresolved conflicts are marked, never guessed.

## Claim labels (use exactly these)
Decision status: `USER-CONFIRMED` · `PREVIOUSLY-PROPOSED` · `CURRENTLY-DOCUMENTED` · `OFFICIALLY-VERIFIED` · `INFERRED` · `UNKNOWN` · `REQUIRES-OWNER-APPROVAL`
Competitor evidence: `V-OBSERVED` · `OFFICIALLY-DOCUMENTED` · `INDEPENDENTLY-VERIFIED` · `THIRD-PARTY-REPORTED` · `INFERRED` · `UNVERIFIED` · `UNKNOWN` · `CONTRADICTED`
Each important competitor claim needs: source, URL, date checked, what it proves, what it does not prove.

## Hard rules
- Never claim to have read, run, installed or tested something that was not actually done. Never report a test as passed unless it ran and its output was inspected.
- No production code before explicit owner approval of the plan; approval of one phase is not approval of later phases.
- Money is integer paise or fixed-precision decimal, never floating point. Posted financial records are immutable; corrections are reversals/adjustments. Every sale line keeps its transaction-time price, tax and COGS snapshot.
- Tenant isolation is enforced server-side (PostgreSQL RLS), not by client filtering.
- Compliance (GST etc.) is "software functionality" until validated by a CA / authorised provider; make no compliance claims before then.
- Do not copy competitor code, assets, protected UI or branding.
- Before copying or vendoring any open-source code, record the licence decision in `integration_manifest.md`; keep headers, licence, NOTICE and upstream commit; regenerate `THIRD_PARTY_NOTICES.md` and `sbom.cdx.json` (`tools/gen_sbom.py`). GPL/AGPL code never enters proprietary KoshOS components; repositories without a licence are never copied. Do not touch folders outside the project root.
- No subscriptions, paid integrations or new dependencies without owner permission.
- One source of truth per decision; do not duplicate content across the six V2 documents.
- Gamification is Owner/Manager only; never in the cashier checkout flow.

## Gates
0 Context recovery → 1 Audit → 2 Research → 3 Product definition → 4 Architecture & UX → 5 Implementation blueprint → 6 Owner approval → phased build.
