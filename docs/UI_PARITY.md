# UI_PARITY - StudioCraft L3

Pattern 2 workstation. The window is the shared-project host, not a second paint app.

- Top bar: `File` `Edit` `View` `Insert` `Modify` `Commands` `Window` `Help`, with `switch_on_hover`.
- `Help` opens 11 items: Command Palette, Keyboard Shortcuts, Getting Started, Usage (GUI/CLI/MCP), Tips & Tricks, Common Pitfalls & Safety, Planned Extensions, Bundled Skills, Project Files & Docs (embeds root HELP.md + CONTRACT.md), Licenses & Notices, About StudioCraft. Root `HELP.md` (8 sections incl. Skills + Other Crafts) ships with the installer.
- `View -> Interface Theme`: Dark / Light / Use System Setting (System records intent, resolves to Dark until the OS query lands). Top bar holds a vector-painted Sun/Moon button (no emoji font) + Zoom pill (click resets to 100%). Ctrl+Wheel and Ctrl+=/-/0/1 work.
- Chat/LLM card: provider picker with per-provider base+model defaults, live Models picker, Test connection (Ping) with status pill, memory/env-only keys.
- Left sidebar `Tasks` lists the six registered skills and runs them through `dispatch`.
- Center stage stays up: project path, revision, painting / vectors / composite lanes.
- Right dock: handoff gate, companion pointer, adapter status, chat. Bottom: session log.
- L3 calls `studiocraft_core::dispatch` in-process. No child process, no port, no JSON-RPC hop.
- `--smoke` checks the menu titles, the 11 help items, task ids against `skills_list`, status parity, editable caps, and photo->vector allow.
- Test `app_dispatch_matches_core_dispatch` fails the build if GUI dispatch drifts from core.
