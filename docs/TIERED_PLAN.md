# StudioCraft - Tiered Execution Plan

**Parent Standard:** [`RUST_ARTCRAFT_STANDARD.md`](../../mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md)  
**Menu Bar Standard:** [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md)  
**Architecture Model:** 4-Tier ArtCraft Incremental Delivery  
**Status:** Active  

---

## Architecture Flow

```
Tier 1: Core Engine ──> Tier 2: MCP / CLI ──> Tier 3: Desktop UI ──> Tier 4: Menu Bar, Help & Packaging
(studiocraft-core)     (studiocraft-mcp)     (studiocraft-app)     (Hardened Workstation)
```

---

## Tier Specifications

### Tier 1 - Core Multi-Craft Handoff Engine (`studiocraft-core`)
- [x] L1 `Command::dispatch` universal studio execution bus.
- [x] `.studiocraft` project directory container (`manifest.json`, painting/, vectors/, companions/, composite.png).
- [x] PhotoCraft <-> VectorCraft non-destructive layer translation and state handoff.
- [x] Unsaved/unsupported state transition safety guards.
- [x] `#![forbid(unsafe_code)]` and zero-panic clippy lints.

### Tier 2 - Headless Driver & FastMCP (`studiocraft-mcp`)
- [x] Unified CLI `studiocraft-cli` with `--json` output.
- [x] FastMCP stdio server communicating over JSON-RPC 2.0.
- [x] Automated composite generation and manifest reconciliation.
- [x] Headless `--smoke` verification without window initialization.

### Tier 3 - Desktop Workstation UI (`studiocraft-app`)
- [x] Immediate-mode `egui` 0.37 / `wgpu` workstation.
- [x] Multi-craft layer stack viewer and live composite preview canvas.
- [x] 1-click roundtrip handoff controls between raster and vector modes.

### Tier 4 - Craft Menu Bar Standard, Help Suite & Hardened Verification
- [x] Universal 8-menu bar (`File`, `Edit`, `View`, `Insert`, `Modify`, `Commands`, `Window`, `Help`) with `switch_on_hover`.
- [x] 10-item Help suite + `HELP.md` (root, ships in installer): Command Palette, Keyboard Shortcuts, Getting Started, Usage (GUI/CLI/MCP), Tips & Tricks, Common Pitfalls & Safety, Planned Extensions, Bundled Skills, Project Files & Docs (embeds HELP.md + CONTRACT.md), Licenses & Notices, About StudioCraft.
- [x] Fleet UI/UX Pattern 2 adherence: viewport-centric navigation, top button row mapped to View toggles, panel visibility managed via `View` / `Window`.
- [x] Tofu Guard verification (glyph_allowlist test: ASCII + `° × · … - ` only; Sun/Moon painted with `ui.painter()`, no emoji font needed).
- [x] Headless `--smoke` parity validation (menus, 11 help items, skills, status, caps, handoff, parity).
- [x] Theme polish: Dark / Light / System (System records intent, resolves to Dark until OS query lands), Sun/Moon vector button, Zoom pill (click = 100%), Ctrl+Wheel + Ctrl+=/-/0/1.
- [x] Fleet LLM card: provider picker with per-provider base+model defaults, live Models picker, Ping test with status pill, memory/env-only keys.
- [ ] Remaining (tracked in HELP.md 6): OS credential vault (`keyring`), System-theme OS query, zoom persistence, real 4MP composite writer, companion-kind promotions, `egui_kittest` goldens.
- [ ] Standalone release binary packaging and NSIS installer (installer script ships HELP.md already; release cut is next).
