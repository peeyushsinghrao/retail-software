# CLAUDE.md — Claude-specific instructions

- Read `AGENTS.md` and `project_state.md` at the start of every session; update `project_state.md` before ending one.
- Before each major phase, re-run skill discovery (list installed skills/MCP tools; read the SKILL.md of any skill before using it) and record in `project_state.md` which were actually used.
- Develop on branch `claude/inspiring-goldberg-2t2sjs`. Do not open a pull request unless asked.
- The runtime is a Linux cloud container, not the owner's Windows PC. Windows/Tauri builds, serial/USB/printer hardware and Windows installers cannot be verified here; flag them as `requires external validation`.
- Do not state or commit a model identifier in repository artifacts.
