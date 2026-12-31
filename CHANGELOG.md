# CHANGELOG - StudioCraft

## [0.3.0] - 2026-12-31

- New: menus, a task side bar, a project stage and a Help section with eleven pages.
- New: seven languages (English, German, French, Spanish, Japanese, Korean, Chinese). Most translations are machine-made and unreviewed.
- New: light, dark and system theme, and a zoom button.
- A revision counts up only when both hand-over checks allow it.
- Fixed: The text is readable whether Windows uses light or dark mode. Before, headings could be pale on white.
- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.
- MCP server: works with clients on an older protocol version.

- Workstation shell: 8-menu bar, Tasks sidebar, project stage, and the 11-item Help suite (palette, shortcuts, getting, usage, tips, pitfalls, planned, skills, docs, licenses, about) + root HELP.md.
- Theme polish: Dark / Light / System, vector Sun/Moon button, Zoom pill (click = 100%), per-provider LLM defaults + Ping test.
- Revision bump runs only when both photo->vector and vector->photo handoff checks allow it.

## [0.2.0] - 2026-11-12
- Real studio: 7-view L3 (Projects/Handoff/Adapters/Chat/Skills/Help/Logs), harsh dark visuals, Ctrl+Wheel zoom, glyph allowlist test.
- 12 MCP tools + CLI verbs: + project_list, companion_attach, composite_bump, skills_list, skill_show, llm_chat, llm_models.
- 6 guided skills, workflows (round-trip/blocked/companion/chat-grounded/hygiene), contract v1 + chat docs.
- Fleet LLM card: ollama/lmstudio/openai/anthropic/custom, live models picker, memory-only keys, 150s chat timeout.
- Repo-level launcher: start.ps1/start.bat open the native app by default, with --smoke and --mcp switches.
- Release scaffold: justfile gates, scripts/release.ps1 (gates + smoke + NSIS + SHA256SUMS, publish opt-in), per-user installer.
- BookCraft-compiled brochure (HTML/EPUB/PDF) and PRD + tiered plan (Craft Menu Bar Standard, Help Suite).

## [0.1.0] - 2026-11-05
- Tier 1 scaffold: workspace + clippy deny gates + Command dispatch + CLI --json + MCP stdio + L3 parity test.
- Contract `studiocraft/v1`: photo<->vector editable, rest preview-linked, block-never-flatten handoff gate.
- 5 tools: studio_status, studio_caps, studio_init, studio_open, studio_handoff_check.
