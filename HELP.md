# StudioCraft HELP

Shared project + universal canvas host (Pure-Rust ArtCraft, v0.2.0).
One `.studiocraft` folder. PhotoCraft and VectorCraft edit the natives.
StudioCraft checks the handoff and never flattens.

Contract: `studiocraft/v1`. Status: Tier 1-3 done, Tier 4 (this Help
suite, theme polish, packaging) in progress. Not built: 12-app editable
canvas, RAW/HDR/EXR, crop/mask adapters, global undo, suite installer.

## 1. Get Started (5 steps)

1. Launch the app (Start Menu: StudioCraft) or run headless:
   `cargo run -q -p studiocraft-mcp -- status`. Expect
   `success: true`, `contract: studiocraft/v1`.
2. Create or open a project. In the Project stage set
   `D:/tmp/demo.studiocraft`, press Create project, then Open.
   CLI: `init --path D:/tmp/demo.studiocraft --name demo`, then
   `open --path D:/tmp/demo.studiocraft`.
3. Make a first edit in the native app: paint in PhotoCraft
   (`painting/`) or edit vectors in VectorCraft (`vectors/`).
4. Check the handoff: Handoff dock, From `photo`, To `vector`,
   press Check handoff. Green (`allowed: true`) means safe to continue.
5. Export: File > Export Composite Preview shows the
   `composite.png` path. It is a preview for companions only. It never
   overwrites `painting/` or `vectors/`. Bump revision only after both
   directions check green (Commands > Bump path goes through both gates).

Demo state: if no engines are installed, Probes report `down` and the
lanes still render. That is honest empty state, not a failure.

## 2. Functions (what each part does)

- Project store (L1 `studiocraft-core`): `manifest.json` + `painting/`
  + `vectors/` + `companions/` + `composite.png`. Natives are
  authoritative. Revision bumps with `checked_add(1)` after a verified
  round-trip only.
- Handoff gate (L1 `handoff.rs`): `handoff_check` with
  `project/from/to + unsaved/unsupported`. Blocks with `allowed: false`
  + reason on: unsaved=true, unsupported=true, from==to, either side
  outside the v1 editable set (photo, vector). Companion targets block
  in v1 with a pointer suggestion.
- Adapters registry (L1 `adapters.rs`): editable photo+vector, preview
  light/design/pdf/word/deck/grid/effect/film/cad/sound. Missing engine
  reports `status: down`, never faked. Missing manifest reports
  `error_type: invalid` or `not_found`, never an empty project.
- CLI + MCP (L2 `studiocraft-cli`): 12 tools over one `dispatch`
  (`studio_status`, `studio_caps`, `studio_init`, `studio_open`,
  `studio_list`, `studio_handoff_check`, `studio_companion_attach`,
  `studio_composite_bump`, `studio_skills`, `studio_skill_show`,
  `studio_llm_chat`, `studio_llm_models`; dotted aliases accepted).
  In `mcp` mode stdout is 100% line-delimited JSON-RPC, logs on stderr.
- Desktop host (L3 `studiocraft-app`): eframe/egui Pattern 2
  workstation. Persistent stage (painting / vectors / composite lanes),
  left Tasks sidebar (6 skills through `dispatch`), right inspector
  (Handoff gate, Adapters, Chat), bottom session log + status bar.
  Every action calls `StudioApp::app_dispatch` (core `dispatch`
  in-process). No child process, no port, no JSON-RPC hop.
  `--smoke` runs the menu/skills/status/caps/handoff checks headless.

## 3. Usage (GUI, CLI and MCP)

GUI (desktop window):

- File: New Project (Ctrl+N), Open (Ctrl+O), Open Recent, Save
  (reloads the manifest in v1; natives save in their own apps),
  Export Composite Preview (Ctrl+E, shows the path only),
  Close Project (Ctrl+W), Quit (Ctrl+Q).
- View: Zoom In/Out (Ctrl+= / Ctrl+-), Fit (Ctrl+0), Reset 100%
  (Ctrl+1), Ctrl+Wheel zooms, Stage Lanes + Tasks Sidebar toggles,
  Interface Theme (Dark / Light / System).
- Insert: Attach Companion + Link <kind> for the 9 companion kinds.
- Modify: Reconcile Manifest, Bump Revision (both gates must be green).
- Commands: Handoff to VectorCraft / PhotoCraft, Validate Project,
  List Projects, Refresh Engine Status.
- Window: Reset Panel Layout + per-panel toggles (Tasks, Stage Lanes,
  Handoff Dock, Adapters, Chat, Logs).
- Top-right: theme Sun/Moon button (vector-painted, no emoji font
  needed) + Zoom pill (click resets to 100%).
- Chat dock: pick provider, Models fills the picker from the live
  endpoint, Send does one non-streaming turn, Ping tests the connection.

CLI (`studiocraft-cli`, `--json` for scripts):

```powershell
cargo run -q -p studiocraft-mcp -- status
cargo run -q -p studiocraft-mcp -- caps
cargo run -q -p studiocraft-mcp -- skills
cargo run -q -p studiocraft-mcp -- init --path D:/tmp/demo.studiocraft --name demo
cargo run -q -p studiocraft-mcp -- open --path D:/tmp/demo.studiocraft
cargo run -q -p studiocraft-mcp -- handoff-check --project D:/tmp/demo.studiocraft --from photo --to vector
cargo run -q -p studiocraft-mcp -- llm-models --provider ollama
cargo run -q -p studiocraft-mcp -- llm-chat --message "Ping" --provider ollama
cargo run -q -p studiocraft-app -- --smoke
```

MCP stdio (`studiocraft-cli mcp`):

1. Send `initialize`, then `tools/list` (12 tools), then `tools/call`
   (e.g. `studio.handoff_check`). Every stdout line parses as JSON.
   stderr holds diagnostics only. A gate that reports success having
   examined nothing is a failure, not a pass.

## 4. Tips and Tricks

- Open first, every session. The gate reads the manifest on disk.
- Keep outputs outside `painting/` and `vectors/`. The scanner treats
  stray files as hygiene failures.
- Read `allowed: false` as a fix list: unsaved (save or discard in the
  source app, re-check), unsupported (remove or convert the flagged
  content, re-check), companion-target (keep it as a linked preview,
  do not force it through the photo/vector gate).
- Rescue flow: Open, clear unsaved/unsupported flags, re-check both
  directions, then Bump. Never bump on a single green direction.
- Chat grounding recipe: caps JSON + last handoff JSON (trimmed to
  2000 chars) into System, your question into Message. The reply
  advises; `handoff_check` decides. Never apply what `allowed: false`
  forbids.
- Local 27B models think slowly: chat timeout 150s, models 30s. If the
  picker stays empty, check the base URL, then Ping.
- Ctrl+K finds every menu command by name. F1 opens the shortcut list.

## 5. Common Pitfalls and Safety

- Unsaved source edits block the gate by design. This is not a bug.
  Save or discard in PhotoCraft/VectorCraft, then re-check.
- `from == to` blocks. Pick a direction (photo->vector or vector->photo).
- Companion kinds (design, pdf, word, deck, grid, effect, film, cad,
  sound) block as handoff targets in v1. Attach them as pointers
  (`companion_attach` writes one small JSON file, never copies the
  companion bytes) and keep editing them in their native editor.
- Export does not flatten. `composite.png` is a rev-cached preview for
  companions. If you expected a merged deliverable, you are looking at
  the wrong file: the natives are the document.
- Missing engine (`status: down`) is honest. Install or PATH the
  Photo/Vector/Light engine and Refresh. StudioCraft never fakes
  an engine as present.
- v1 has no global undo. Each native app keeps its own history. Cut /
  Copy / Paste in this host move the project path text only; they never
  touch pixels or vectors.
- LLM keys live in memory and env (`explicit field > LLM_API_KEY >
  OPENAI_API_KEY / ANTHROPIC_API_KEY`). They are never written to the
  manifest or `ui.json`. Anthropic has no list endpoint: type the model
  id by hand.
- Hostile input is fenced: names/paths cap at 4096 chars, contract must
  equal `studiocraft/v1`, revision math uses `checked_add`, project
  paths are lexically confined under the project root.

## 6. Planned Extensions

Concrete leporello, not a wishlist:

1. Photo<->Vector fidelity passes (identity, names, ordering,
   visibility, transforms) against live engines; failures stay blocked
   with reasons.
2. OS credential vault for LLM keys (Windows Credential Manager /
   macOS Keychain via `keyring`); until then memory/env only.
3. System-theme following via OS query (currently System resolves to
   Dark; the menu records the intent so the wiring has a place to land).
4. Zoom persistence across restarts (session-only today).
5. Real 4MP composite writer (manifest-level refresh today).
6. Companion kinds promoted to editable as their adapters prove
   round-trips, one kind per release with gate tests.
7. `egui_kittest` golden snapshots in `cargo test` (menu shell checks
   exist today; pixel goldens are next).
8. Nothing else is promised. Anything not listed here is not planned.

## 7. Bundled Skills

Six guided recipes, identical over CLI, MCP, and GUI
(`studio_skills` / `studio_skill_show` / Tasks sidebar):

1. photo-vector-roundtrip: the core safe loop.
2. safe-handoff-gate: read a blocked handoff as a fix list.
3. companion-link: attach a companion as linked preview.
4. rescue-blocked: recover after a failed handoff.
5. project-hygiene: keep a project saveable and reopenable.
6. studio-chat-recipe: ask the local LLM with caps + gate as context.

Safety (all skills): never flatten, no export overwrites a native
dir, revision is `checked_add`, keys in memory/env only.

## 8. Other Crafts (ecosystem)

| Direction | Counterpart | Boundary |
|---|---|---|
| Edits painting/ | PhotoCraft (storytold-ref) | Native raster owner. StudioCraft never paints. |
| Edits vectors/ | VectorCraft (storytold-ref) | Native vector owner. StudioCraft never draws. |
| Preview only | LightCraft + Design/Pdf/Word/Deck/Grid/Effect/Film/Cad/Sound | Pointer JSON in v1, no bytes copied. |
| Reference only | `D:/Dev/repos/_upstream/craft-launcher` | Read-only oracle. Never edit; `storytold/*` stays official, no forks. |
| Fleet siblings | celcraft, cadcraft, filmcraft, deckcraft | Same 8-menu Pattern 2 shell; each owns its own natives. |

Hands-in: this host opens `.studiocraft` folders and runs the gate.
Hands-out: natives do the creative work. If a handoff target is not
photo/vector, the answer is a linked companion, not a forced convert.
