# KoshOS — project_state.md

Last updated: 2026-12-27 (UTC). Current gate: **Gate 0 — Context recovery: INCOMPLETE (blocked on owner-supplied material).**

## 1. Gate status
| Gate | Status |
|---|---|
| 0 Context recovery | Partial. Shared conversation NOT read. Six prior docs and evidence bundles NOT available. |
| 1 Audit | Not started (needs the six V1 documents). |
| 2 Research | Not started. |
| 3–5 | Not started. |
| 6 Owner approval | Not requested. No production code written. |

## 2. Source-access log (what was actually attempted)
| Source | Attempt | Result |
|---|---|---|
| Shared ChatGPT conversation `https://chatgpt.com/share/6b308e22-2384-83ec-a26c-c8e117315b17` | First blocked by session network policy (HTTP 403 from proxy). Host was then allowed via a new personal environment approved by the owner. Plain HTTP fetch returned 200 with a JS shell containing only the title "Check out this chat". Headless Chromium render returned HTTP 503 for the share document and the page title "Details could not be loaded."; the body held only generic sidebar suggestions. | **INACCESSIBLE. Zero messages of the conversation were read.** No workaround was attempted. |
| Six V1 files (`AGENTS.md`, `research.md`, `PRD.md`, `TRD.md`, `design.md`, `phases.md`) | Workspace inspected. Only `README.md` ("# retail-software") existed, from the initial commit. | **Not present.** The prompt contains only a summary of them, not the files. |
| REA evidence bundles (`evidence/phase1-bundle.json`, `phase2-bundle.json`) and the eight `ev_…` identifiers | Not in the workspace. | **Not available.** The identifiers in the prompt prove nothing about the bundles' contents. |
| Google Drive / GitHub for the old assets | Not searched yet. Drive and Gmail connector tools are listed in the session, but connection and contents are unverified. | Pending owner direction (searching a personal Drive is outside "unrelated folders" without approval). |

## 3. Missing-material register (owner action requested)
1. Export of the ChatGPT conversation (HTML, PDF or Markdown), or paste of it. **Highest priority.**
2. The six V1 Markdown documents.
3. REA evidence bundles and any research exports.
4. Earlier prompts relevant to the project.
5. Pilot-store facts: counters, product count, the exact printer / scanner / scale / drawer models, current software, staff count, GST registration type, and whether they sell loose goods by weight.
6. Confirmation of target dev machine (Windows version) and who builds and tests on it, since this session runs on Linux.

Everything below that depends on these is `UNVERIFIED`: V1 requirements beyond what the master prompt states, owner decisions made in the conversation, and all competitor findings (inherited as working hypotheses only).

## 4. Environment discovery (verified by running commands this session)
- Runtime: Linux 6.18 x86_64 cloud container (not Windows). Project root `/home/user/retail-software`, git repo, branch `claude/inspiring-goldberg-2t2sjs`, remote `origin` → `peeyushsinghrao/retail-software`. 60 GB disk available.
- Installed: git 2.43.0, gh 2.89.0, Node 22.24.0, npm 10.9.9, pnpm 10.28.0, Python 3.13.18, rustc/cargo 1.100.1, psql 16.16 client, redis-server 7.0.15, Docker CLI 29.10.2 (daemon not tested).
- Not installed: Flutter, Dart, sqlite3 CLI. Chromium and Playwright are pre-installed (Playwright was used to attempt the share page).
- Network: limited allowlist. Environment `retail-software` (`env_01BX5ynFMEE814ekkuWBSzFT`, personal) was created with the owner's approval; it adds `chatgpt.com`. Competitor sites, GST portals and the Part 5 repositories have not yet been tested; request hosts only when a fetch is actually refused.
- GitHub scope: only `peeyushsinghrao/retail-software`. The other Part 5 repositories need `add_repo` (owner-confirmed) before inspection.
- Hardware, Windows installers, Tauri Windows builds and serial/USB devices: **cannot be verified in this environment** — require external validation.

## 5. Skill and tool inventory
Search of `/root/.claude/skills` and `/root/.claude/plugins` for each name listed in Part 4.2 (gravitas*, ui-ux-pro-max, tailwind-design-system, design-system, ux-design, ux-review, framer-motion, gsd-*, qa, qa-plan, regression-suite, perf-profile, grill-me, teamwork, reverse-engineer-anything, architecture-decision, create-architecture, security-audit, gdrive, run-workflow, generative_ui, superpowers): **none found.** No `.claude`, `.agents` or `.gemini` directories exist in the workspace or home. Antigravity, Codex, Gemini, Replit, Z.ai and Perplexity: not present in this environment.

Installed and potentially relevant (names from the session's skill list; their SKILL.md files **not yet read, so none counts as used**): `frontend-design`, `design-taste-frontend`, `emil-design-eng`, `animate` / `animation-performance` / `remove-animations` (UI motion), `code-review`, `security-review`, `simplify`, `deep-research`, `docs`, `docx`, `xlsx`, `pdf`, `pptx`, `architecture-diagram`, `archify`, `concept-diagrams`, `dataviz`, `supabase:supabase-postgres-best-practices`, `init`, `run`. Many other installed skills (video, Unity, social media, GSAP, 3D) are irrelevant to KoshOS and should stay unused.

Playwright (runtime) is available. Connector tools for Gmail, Google Drive, Supabase, Netlify, ForgeGUI and others are listed as deferred tools; **their connection status is unverified and none has been used.** Supabase and Netlify tools must not be used on KoshOS without owner approval (they could create paid or external resources).

**Skills used so far: none.** Suggested alternatives for the missing ones: `deep-research` for competitor research; `frontend-design` + `design-taste-frontend` for design strategy (UI UX Pro Max may be installed after the owner approves and its repository has been inspected); `code-review` and `security-review` for verification; Playwright for E2E.

## 6. Part 5 repositories — inspection status
None inspected yet (repos not attached; no clones; no README read). Table to be produced at Gate 2.

## 7. Decisions awaiting the owner
- Supply the missing material in section 3, or tell me to proceed to Gate 1–2 from the master prompt alone (V1 documents then stay unaudited).
- Permit `add_repo` for the public repositories in Part 5, and allow the research hosts (competitor sites, gst.gov.in, etc.) as they are needed.
- Confirm whether Drive/Gmail may be searched for the old documents.

## 8. Next actions (after the owner's reply)
1. Read the conversation export and V1 documents; build the structured knowledge base (requirements, decisions, corrections, conflicts).
2. Gate 1 audit of V1. 3. Gate 2 research with source register. 4. Then Gates 3–5; the V2 documents are not written yet.
