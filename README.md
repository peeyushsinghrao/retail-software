# KoshOS

A multi-tenant, offline-first retail operating system. Pilot market: a multi-counter supermarket in Chittorgarh, Rajasthan, India.

**Status:** Build started 2026-12-27 after owner approval (pilot + P1 scope). Phase 0 spikes done; milestones M1+ in progress, logged in `project_state.md` §12 onward. Gate 0 (context recovery) still incomplete: no ChatGPT transcript or V1 files were ever supplied.

| File | Purpose |
|---|---|
| `project_state.md` | Live state: gate status, missing-material register, environment, skill inventory, source-access log, decisions awaiting the owner. Read first every session. |
| `AGENTS.md` | General project rules (invariants, evidence labels, gates). |
| `CLAUDE.md` | Claude-specific operating instructions. |
| `audit.md` | Gate 1 audit: findings, severities, open architecture decisions. |
| `research.md` | Gate 2: source register, competitor benchmark with evidence labels, GST/compliance register, repository evaluation. |
| `integration_manifest.md` | Which open-source code KoshOS reuses, per domain, with commits, licences and integration type (proposed). |
| `THIRD_PARTY_NOTICES.md`, `sbom.cdx.json` | Licences and CycloneDX SBOM of what is actually in the repo (generated). |
| `PRD.md` | Gate 3 draft: personas, workflows, prioritised requirements, pilot scope, unknowns, owner decisions. |
| `TRD.md` | Gate 4 draft: decisions, domain rules, data model, posting matrix, sync, security, spikes. |
| `design.md` | Gate 4 draft: tokens, shortcut map, platform behaviour, screen specifications. |
| `phases.md` | Gate 5 draft: phases, dependencies, effort, acceptance, traceability matrix. |
| `implementation_plan.md` | Gate 5 draft: how work is run, Phase 0 work packages, risks, review-board findings, approval request. |


**Status 2026-12-27:** pilot core built and tested (rules engine, local store, counter UI, gateway, back office, GST reports, accounting controls). Not production-ready: see `project_state.md` section 14 for what is verified, unverified, unbuilt and blocked on external validation.
