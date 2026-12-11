# HANDOVER 2026-12-11: StudioCraft i18n, second pass

## Done

Stage, inspector (handoff, adapters, chat), LLM form, logs, command
palette, keyboard shortcuts list, and every help dialog body (getting
started, usage, tips, pitfalls, planned, skills, docs, licenses, about)
now resolve through `tl!`/`i18n::t`.

- Dynamic keys (palette rows from the `CMDS` table, the shortcuts array,
  the docs array) use `i18n::t(loc, key)`; `tl!` stays literal-only.
- de/fr/es hand-authored for the 94 new rows, plural rows included.
- Audit: 166 code keys, 169 en rows, 0 missing, 0 problems.
- Coverage: de 163/169, es 165/169, fr 161/169, ja/ko/zh 2/169 (English
  fallback by design).
- Gates: fmt, clippy `-D warnings`, `cargo test --workspace` (24 passed),
  `--smoke` PASS.

## Remaining candidates

`i18n_extract.py candidates --app-root .` still lists about 60 literals.
Most are legitimate non-UI data (`COMPANION_KINDS`, provider ids, doc
filenames, the `CMDS` table which is translated at draw time). The ones
worth a third pass are the inline status/note strings produced by
`act_*` methods; those are diagnostic text and may stay English under the
standard's rule for technical errors.

## Still open

- ja/ko/zh translations wait on a CJK font.
- `Hi {name}` and `Text` are stale en.tsv rows from the doc-comment
  extraction bug (now fixed); safe to delete.
