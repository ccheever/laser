# Text collection and whitespace

From this directory, run `./check.sh` with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set as in PORTING.md.
Use the pinned Rust toolchain and supply K_PIN or LASER_PIN from
the compiler checkout. The group needs the parent engine's schema,
vendor, core, shared and oracle directories. The committed audit vectors build without Rust. Intermediate
workspaces, binary traces, K joins and bindings go to scratch. The stock and integrated
Cargo invocations are locked and offline. No Rust files are changed
in the reference.

* `./check.sh` runs the private boundary tests and differential checks,
  then compares the unchanged engine, balance and typeset tests against
  stock. The results live in [guards.json](guards.json) and
  [evidence.json](evidence.json). It also checks whether the
  adapter consumes the dirty output buffer. Set FLOW_FRESH_DIRECTED=1
  to re-execute all 92 directed mutations even with matching receipts.
  Both the main and K-only checks run the lead's unchanged mapped
  source tests as sibling modules on three native arms and Wasm.
  See [mapped.json](mapped.json).
* `./check.sh konly` needs LASER, its Lean environment and a writable
  CARGO_TARGET_DIR for scratch. It builds the portable targets and both
  native owners and runs the committed [audit fixtures](oracle/audit_vectors.lsrk)
  without a Rust tree or Cargo. The full check separately regenerates
  those fixtures and compares them byte for byte.
* `./check.sh large` compares the public adapter against stock Rust on
  a clean and a dirty 2 GiB input. Run this memory-intensive comparison
  separately. See [large.json](large.json).
* `./check.sh generated` isolates the million-case comparison and the
  per-entry call controls run by the main check. See
  [generated.json](generated.json). Positive IDs skip a call, negative
  IDs replace its result. Both use a deliberately wrong answer.
  The additional stock control changes one successful return, then
  links a separate selector for each binding to mask the change with
  the stock observation. See [the study](research.md) for the scope
  of these controls. IDs 10001 and 10002 independently alter the
  first output byte and returned length after a successful dirty fill.
  IDs 10003 through 10005 change the source start, end and style
  returned by map_read one at a time.
* `./check.sh join` also builds the lead's current full join and runs
  the combined adapters with supplemental flow, native and break cursor probes. See
  [joined.json](joined.json). The wrapper lists itemize/buffer.lsrk in the
  native manifest of a scratch copy if the parent omitted it.
* `./check.sh bench` prints matched Cow timings and peak requested
  memory, with raw values in [bench.json](bench.json).
* After the main check stages the units, `./check.sh sweep` runs
  kmutate only on changed inputs. File stems select a subset.
  The check verifies the pin, vendor files, joined source, vectors,
  drivers and TSV against [the recorded hashes](oracle/sweeps/inputs.json).
  The owner fast stage relinks each changed K library with one
  precompiled driver. It checks the generated binding and maps only
  the equal-length module identifier before linking. A failed build
  or link falls through to the full check. See the [assertion hashes](oracle/sweeps/native.json).
  Use up to two jobs and 40 faults. A reported
  survivor requires review, including those in
  [mutation-survivors.tsv](mutation-survivors.tsv).
  `./check.sh recheck` replays the original surviving changes
  against the expanded tests. See [the report](REPORT.md).

## Scaffolding

The ten implementation modules total 1,547 K lines.
Excluded from ported totals are 669 adapter lines, 1,560 other
oracle Rust lines, 902 K fixture lines, 1,922 Python lines, 11 C
selector lines, 49 shell lines and 21 reproducer lines. Counts
exclude generated outputs, reports and the parent's shared harness.

## Owners and projection

* The linked TeItemsOwner owns UTF-8, item ranges, the open stack,
  atomic dimensions and UTF-16 pairs. A TeFlowDetail holds each box or
  atomic alignment, including unchanged float bits. TeFlowWide is a
  sorted exceptional table keyed by item index. It preserves native
  source and style values beyond the shared u32 range. A checked
  overflow exposes the same completed prefix as Rust. Its map extends
  with each scalar. Clone lends the stored bytes of every scalar row to
  the new owner, retaining the distinction between an authored line
  break and the virtual break inserted by ItemKind::ForcedBreak.
  A normal capacity refusal leaves the item list and open stack intact.
  An internal allocation failure can invalidate the session. Drop
  unpublished work after a trap. The item payload is a row ID for a
  box or an atomic. Bidi supplies a virtual control batch whose
  source range is the insertion point. Every full page and the last
  tail have a K release record.
  On deferred retirement the layout arena drives the Rust iterator.
  K names the page and count to consume from the single projection.
  The K owner checks the acknowledgement, advances the FIFO and
  checks the final empty probe. The Rust iterator keeps the K session
  live until it drains or is cancelled.
* TeFlowOwner requires the same immutable item on retry. Under a scheduled
  Work it can pause at an item, a scalar, an edge or a lookahead.
  Compaction overwrites only consumed rows. Cell readout returns six
  words per row in byte, packed scalar, source start, source end, style
  and original item order. Edge readout returns byte and item ID.
  The project method writes seven words per cell. The first five
  match read. The last two are the atomic item ID and the cell index
  needing a space or hyphen shape. Missing entries are 0xffffffff.
  Properties bits 0 through 4 indicate sources, styles, paint positions,
  out-of-flow places and byte indices. The session refuses reads before
  completion. A repeated finish invalidates the session. Drop it to
  release storage, including on cancellation. The collector builds the
  ten-word descriptor for whitespace from the shared item and atomic
  tables. The first eight entries match the ingest metadata, followed
  by the start and limit of the UTF-8 loan.
* The collector uses te_mapped_item_add to check the payload even
  when source endpoints run backwards. The seal uses te_mapped_column_push
  for every row. Byte limits stay ordered. When either optional map
  is present, a second K session keeps the columns after the builder
  drops. TeFlowOwner.map_append accepts seven-word projections,
  two-word implicit prefixes and five-word clones. It applies source
  and style edits through te_mapped_column_change. A failed partial
  batch poisons the session. TeFlowOwner.map_read returns five words
  per cell, including both byte bounds. Rust keeps a count, flags
  and the session handle, and drives page copies and formatting.
* The adapter keeps typed Rust projections for borrowed strings,
  Items slices and the public Flow vectors. The only item vector is
  contiguous. Layout owns opaque authored percentages, ShapeParagraph
  reference counts and the
  executor for the release queue. Rust constructs Cow and polls the host future.
  K holds the pending charge and supplies the text, hash, cell tags,
  source endpoints, sparse IDs, shape indices and optional table flags.
  The native K edge readers take a completed prefix and sorted edges.
  The portable readers search the current keys projected from Rust.
  A negative decoration skips a close. Zero means paint only.
  Source endpoints can come from different input runs.
* TeFlowOwner.request selects the current item, the initial plain
  probe and the finish transition, including retries. TeFlowOwner.window
  can scan and replay normal whitespace across scalar-aligned windows
  with u64 cursors. The adapter stages this path for inputs larger
  than i32::MAX and exercises it directly on generated short loans.
* The integrated fixture lookup for `tests/collapse_normal.rs` calls
  both original test functions with a recording hook. The typed oracle
  also compiles the private pinned items, whitespace and work modules
  verbatim to observe poll counts and remaining credit. The host
  implements no whitespace transitions.

## Public interface at fa6a2bcc

The table lists the K contracts. Coverage distinguishes standalone
operations from those reached by the Rust adapter. The type declarations
and tag order come from the engine schema and PLAN. A box payload refers
to TeFlowDetail in the caller's item owner. Each item owns its two half-open ranges.
The flow owns the collapsed cells and their new byte positions.

| Rust | K | State |
|---|---|---|
| `mod items` | `flow/` | Items owner and typed projection |
| `ItemKind` | `TeItemKind` | Items owner and typed projection |
| `PlaceRule` | `TePlaceRule` | Items owner and typed projection |
| `ItemKind::glyphless_interval` | `te_item_kind_glyphless_interval` | Items owner and typed projection |
| `Item` | `TeItem` | Items owner and typed projection |
| `Items` | `TeItems` | Items owner and typed projection |
| `Items::plain` | `TeItemsOwner.append` with source and style zero | Items owner and typed projection |
| `Items::text` | `te_items_text` | Items owner and typed projection |
| `Items::items` | `te_items_items` | Items owner and typed projection |
| `Items::utf16_offset` | `TeItemsOwner.offset` | Items owner and typed projection |
| `Items::push_text` | `TeItemsOwner.append, te_items_push_text` | Items owner and typed projection |
| `Items::push` | `TeItemsOwner.insert, te_items_push` | Items owner and typed projection |
| `Items::push_bidi_edge` | `TeItemsOwner.append` with virtual_edge and bidi controls | Items owner and typed projection |
| `AtomicCell` | `TeAtomicCell` | Flow owner and typed projection |
| `Cell` | `TeCell` | Flow owner and typed projection |
| `Cell::byte` | `te_cell_byte` | Flow owner and typed projection |
| `Cell::ch` | `te_cell_ch` | Flow owner and typed projection |
| `Cell::is_text` | `te_cell_is_text` | Flow owner and typed projection |
| `Cell::is_forced_break` | `te_cell_is_forced_break` | Flow owner and typed projection |
| `Cell::is_tab` | `te_cell_is_tab` | Flow owner and typed projection |
| `Cell::is_soft_hyphen` | `te_cell_is_soft_hyphen` | Flow owner and typed projection |
| `Cell::is_empty_inline` | `te_cell_is_empty_inline` | Flow owner and typed projection |
| `Cell::is_undecorated_empty` | `te_cell_is_undecorated_empty` | Flow owner and typed projection |
| `Cell::is_bidi_control` | `te_cell_is_bidi_control` | Flow owner and typed projection |
| `Cell::is_atomic` | `te_cell_is_atomic` | Flow owner and typed projection |
| `Cell::is_place` | `te_cell_is_place` | Flow owner and typed projection |
| `Cell::is_outside_line_breaking` | `te_cell_is_outside_line_breaking` | Flow owner and typed projection |
| `Cell::is_glyphless_interval` | `te_cell_is_glyphless_interval` | Flow owner and typed projection |
| `Flow` | `TeFlow` | Flow owner and typed projection |
| `Flow::source_start` | `TeFlowOwner.map_read, te_flow_source_pair` | Flow owner and typed projection |
| `Flow::source_end` | `TeFlowOwner.map_read, te_flow_source_pair` | Flow owner and typed projection |
| `Flow::source` | `TeFlowOwner.map_read, te_flow_source_pair` | Flow owner and typed projection |
| `Flow::style` | `TeFlowOwner.map_read, te_flow_style` | Flow owner and typed projection |
| `Flow::atomic` | `te_flow_atomic_slot` | Flow owner and typed projection |
| `Flow::cell_kind` | `te_flow_item_kind` | Flow owner and typed projection |
| `Flow::styles_valid` | `te_flow_styles_valid` | Flow owner and typed projection |
| `Flow::index` | `te_flow_index` | Flow owner and typed projection |
| `Flow::byte` | `te_flow_byte` | Flow owner and typed projection |
| `mod whitespace` | `flow/` | Caller, no retained state |
| `collapses` | `te_collapses` | Caller, no retained state |
| `wraps` | `te_wraps` | Caller, no retained state |
| `phase_one` | `te_phase_one` | Flow owner |
| `Trailing` | `TeTrailing` | Caller, no retained state |
| `phase_two` | `te_phase_two` | Caller, no retained state |
| `collapse_normal` | `te_collapse_normal`, `TeFlowOwner.window` | K cursor, Rust Cow |
