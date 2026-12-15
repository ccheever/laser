# Types engine/core needs from other crates

Rows stay `partial` while another crate owns a type or callback body
behind one of these seams. Each entry gives the type, the owning crate,
the K form the core needs, and the rows and lines waiting
([SEAMS.tsv](SEAMS.tsv)). [observed] The implementing types are from
`grep -rn "impl .* for"` over the Rust tree at the pinned snapshot.

## Layout driver and text measurer

- Types: `LayoutDriver` (trait object, `layout_seam/driver.rs:213`) and
  `TextMeasurer` (`layout_seam.rs:136`). The core stores the driver in
  the session (`set_layout_driver`). Calls go through it on mount,
  restyle and measurement.
- Owner: exact-core-layout. It implements `CoreLayoutDriver`
  (`engine/core-layout/src/lib.rs:895`) and `TerminalLayoutDriver`
  (`engine/core-layout/src/terminal.rs:162`).
- K needed: the solver as K, `pub fn` entries that take the published
  computed row (`shared/style.lsrk`) and the box tree rows. Each entry
  returns settled geometry, and the measurer is a named operation
  (`fn(u32) -> bool` style) whose bodies are known at the call. Because
  the session stores the driver, the core then needs a tag per known
  driver (core, terminal) and a `match` on it.
- Waiting: `layout_seam/driver.rs`, `layout_seam/session.rs`,
  `layout_seam/points.rs`, `layout_seam/runs.rs`, 1,710 lines.

## Poison ledger

- Type: `PoisonLedger` (trait object, `sub_arena.rs:62`), stored as
  `Box<dyn PoisonLedger>`.
- Owner of the shipping body: exact-sdui-host, `FilePoisonLedger`
  (`sdui/host/src/runtime.rs:68`). The core's own test ledger is in
  `tests/sub_arena.rs`.
- K needed: the ledger's persist and load as K over byte rows, from
  the host crate. The core would then store a tag for the known ledgers
  and `match` on it.
- Waiting: `sub_arena.rs`, 976 lines. The slot usage map seam waits on
  the same row.

## Product link callbacks: baked literals and the number formatter

- Type: `Baked` (`style_ir/literal.rs:16`) and the column number
  formatter callback (`scene_delta_columns.rs`).
- Owner: exact-core-plan, `Mounted` and `Values`
  (`engine/core-plan/src/baked.rs:33`, `:145`).
- K needed: the baked literal tables as K data rows, with a K function
  over each, from exact-core-plan. Product-specific bodies are known
  where they are called, so a named operation is enough there.
- Waiting: `style_ir/literal.rs`, `scene_delta_columns.rs`, 903 lines.
