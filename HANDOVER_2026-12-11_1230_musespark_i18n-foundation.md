# HANDOVER 2026-12-11: StudioCraft i18n foundation

## What this block did

- Added `crates/studiocraft-core/src/i18n.rs`: TSV catalogs with English
  as the key (fallback, plurals, `{name}` placeholders, RTL isolation,
  system locale, `check_all` audit, 7 unit tests). Same pattern as
  MagpieCraft; standard: `mcp-central-docs/standards/CRAFT_I18N_STANDARD.md`.
- Added catalogs `crates/studiocraft-core/i18n/{en,de,fr,es,ja,ko,zh}.tsv`,
  embedded at compile time with `include_str!`.
- Wired `tl!`/`tlf!`/`tln!` at the crate root of `studiocraft-app`
  (`main.rs`). They must stay above `mod app;`: macro_rules scope is textual.
- Added the `Language` top menu (Auto plus offered locales: English,
  Deutsch, Francais, Espanol) and `StudioApp::loc()`; the other three
  locales appear as explicit English-fallback entries.
- Migrated chrome: all eight menus plus Language, their items, theme
  submenu, panel checkboxes, tasks panel, status bar plural line, and the
  Command Palette / Preferences dialog titles.

## Coverage and gates

- `i18n_extract.py audit`: 72 code keys, 75 en rows, 0 missing, 0 problems.
- Coverage: de 71/75, es 72/75, fr 70/75, ja/ko/zh 2/75 (English fallback,
  by design until CJK fonts ship).
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets
  --all-features -- -D warnings`, `cargo test --workspace` (24 passed),
  `--smoke` PASS.

## Deliberate limits

- Only the top menus, tasks panel, status bar and two dialog titles are
  wrapped. The stage, inspector, LLM form, help dialogs and palette still
  carry raw literals: `i18n_extract.py candidates --app-root .` lists them.
- `Hi {name}` and `Text` in en.tsv are leftovers from an earlier extract
  that read the macro doc comments; harmless (unused), safe to delete.
- ja/ko/zh rows are English seeds. Translating them without a CJK font
  would render as tofu, so they stay fallback.

## Next

- Continue with `candidates`: stage, inspector (adapters/handoff/chat),
  LLM form, palette, and the remaining help dialog bodies.
- Then a Language entry in Preferences for discoverability.
