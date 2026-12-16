# Notes from the lead

## Seam: PageCache and run::Page page pins and loans (published)

Import: `from "pins.lsrk" import SwPins, sw_pins_new, sw_pins_find, sw_pins_use, sw_pins_limit, sw_pins_grow, sw_pins_trim, sw_pins_clock`.
See `EXPORTS.md` for the record and each function.

| Row | Rust this replaces | Freed |
|---|---|---|
| store/web/src/run.rs | `Cache`: its sorted `(bool, Page)` rows, `get`, `put`, `trim` and `keep`. D/cache.lsrk now wraps the shared table under its clock; `oracle/adapter/cache.rs` keeps only `Vec<Page>` at the indices K names and lends the row words. | run.rs stays partial: answer copies (Queue and Holder buffers) and visitor calls (EntryVisitor) also wait. |
| store/web/src/run/build.rs | nothing: its loans are byte buffers the builder lends K, not a table of pins | build.rs stays partial on Queue and Holder byte buffers. |
| store/web/src/run/levels.rs | nothing: its loans are table handles and byte spans | levels.rs stays partial on the CRC seams. |

The pins table replaced D's own row layout (three words a row: offset,
charge, mark) with the published one (four words: file, offset,
charge, mark, file 0 here). The vector suite `runcache` replays the
reference `Cache` and compares every row after every step.
