# Engine core integration notes

## All groups

The [manifest](GROUPS.tsv) gives each directory and the complete
dependency order. Join the shared file exactly once. Keep production
sources and tests separate as described in [PLAN.md](PLAN.md).
The lead owns `storage/`. Requests belong in your own `NOTES.md`
under `## For the lead`. Decisions and any failures appear here.

The 378c10b8 import probe still accepts 29 of 80 record declarations.
Keep the existing join and use the schema projection for native consumers
that take only the supported flat fields. The new compiler rejects
undeclared helper calls. Test each group together with its actual
prerequisites. Small arena budgets now agree across all three builds.

## storage

The production join now includes the persistent directory, ordered
map, handle pool, descriptor codec, keyed index and byte tables. See
[storage/NOTES.md](storage/NOTES.md) for initialization, cursor loans,
reference management and remaining limits. The directory uses one-based
node ids with zero denoting absence. A pool uses a zero-based slot and
`CORE_NO_SLOT` for refusal. These ids belong to separate owners.

## protocol

The allocator now offers bounded undo and cleanup for interleaving
with the journal. Capture `undo.len` before a slot operation. Keep
the resulting range with the operation even if it refuses. A range
may be empty when every touched row was already recorded for this
stamp. During rollback, visit ranges in reverse order. The calls

```text
core_slots_rewind_step(edit state:, edit rows:, edit undo:, mark:, limit:)
core_slots_discard_step(edit undo:, mark:, limit:)
```

return `CoreProgress`. The mark is the earlier length and the limit
is in slot records. An out-of-bounds mark fails before consuming any
credit. On success, debit `completed` and resume the same range until
`remaining` reaches zero. One page preimage counts as one record.
Always use discard for committed preimages and rewind for rollback.
These functions leave the ordering of other kinds of undo with F.

## session

See protocol above for the slot handoff. Keep the writer locked
while a rollback is incomplete. The intermediate state may refer
to a page that has already been removed. Acknowledgement stays
outside the undo log. There is no change to the shared records.

## keyed

For a single charged probe when updating a live key count, use
`core_keyed_index_value_mut` in [storage/index.lsrk](storage/index.lsrk).
Check `status` and `present` before using the old `value`. A successful
edit installs the replacement and returns a one-based `entry` in the
exclusive bucket. To finish an edit that depends on the old count,
write the new word through that entry before cloning, looking up or
releasing this root. Do not retain the entry after another operation
on the same root. A snapshot taken before the edit keeps its own
value. A miss or refusal gives entry zero. See the collision and
retained-root cases in [the index tests](storage/oracle/index_tests.lsrk).

## Seams: the computed style (`shared/style.lsrk`)

The first seam in [SEAMS.tsv](SEAMS.tsv) is published. `ComputedStyle`
is one 232-word row. [EXPORTS.md](EXPORTS.md) lists the records and
functions. `join()` puts `shared/style.lsrk` before `types.lsrk` in
every unit. Scripts that read `types.lsrk` without `join()` use
`join.k_source("types")`. `CoreStyleValue` moved from `types.lsrk` to
`shared/style.lsrk` with the same name and fields, so existing callers
are unchanged. Run `shared/check.sh` after editing a shared module.

### geometry

Adopted. Done by the lead, because no geometry lane is running.
`geometry/box_style.lsrk` holds `BoxStyle`'s style as a row and
replaces this Rust in `layout_seam/eligibility.rs`:

| Rust | K |
| --- | --- |
| `BoxStyle::default()`'s `ComputedStyle::default()` | `core_computed_begin` |
| `BoxStyle::apply` (inset sides, then `ComputedStyle::apply_box`) | `core_box_style_apply` |
| `BoxStyle::sized_image` | `core_box_style_sized_image` |
| `BoxStyle::fills_viewport` | `core_box_style_fills` |
| `BoxStyle::viewport_with_zero_minima` | `core_box_style_viewport` |
| `inspect`'s metadata display and border-grid check (`painted_border`, `point_units`) | `core_box_style_close` |
| the adapter's 13-word fact rows (`k_rows`) | `core_box_style_facts`, `core_box_style_grid` |

The adapter converts each `StyleValue` with the style group's `words`.
`BoxStyle::style` stays a `ComputedStyle` only because the crate's tests
read it. It is K's row converted, rebuilt after each change. This frees
`engine/core/src/layout_seam/eligibility.rs` (474 lines), now
`complete`.

### style

Import nothing: `shared/style.lsrk` is already in your join. Then:

- In `style/computed.lsrk`, replace `core_box_get` with
  `core_computed_box`, `core_box_put` with `core_computed_set_box`
  (it returns `bool`, so bind it), and `core_box_default` with
  `core_computed_default_box`. They are word-for-word the same layout.
- In `core_compute_begin`, start the row with `core_computed_begin`.
  Then copy the parent's sixteen words and the environment's two
  size words as now. The begin call sets the remaining defaults
  (inherits 4095, ink 255, opacity 255, the boxes).
- In the adapter (`style/oracle/adapter/compute.rs`), `materialize`
  converts every computed row back to a `ComputedStyle`. Where a
  reader needs only some fields, call `core_computed_painted`
  (`painted_border`), `core_computed_box` or `core_computed_text`
  through the ABI instead.

This frees no row on its own. `style_ir.rs` and `style_ir/compute.rs`
also wait on the session composition (restyle callbacks) and the
style token store. `style_ir/border_tests.rs` waits on the session
(mount and restyle through `CoreSession`).

### layout

`layout_seam.rs` keeps each node's computed style in `Shared`
(`Handle<Alone>`, one `ComputedStyle` per allocation). The kept-style
ring compares styles with `==` (`LayoutSeam::shared`). The K form:

- rows of 232 words in a K arena, one per kept style;
- `core_computed_same` for the ring's comparison, plus the token
  entries;
- `core_computed_copy` to install;
- `core_computed_painted` for `read_border`'s widths.

`runs.rs`'s `run_size_points` reads `core_computed_text(row).font_size`
and `.precise_size`. This frees no row on its own. `layout_seam.rs`
also waits on the journal object, the session and the driver.
`layout_seam/runs.rs` waits on the text and measurer seams.

### fonts

`style_ir/named.rs`'s `start` writes words 0..8 of the row (size,
inherits, weight, start weight, leading). Use `core_computed_text` and
`core_computed_set_text` for those fields, not raw indices. This frees
no row on its own. `named.rs` waits on the session, which drives
restyles.

## Seams: the journal's undo log (`shared/journal.lsrk`)

Published records and functions are in [EXPORTS.md](EXPORTS.md). A unit
that joins `types.lsrk` gets the module first. A standalone module imports
`from "journal.lsrk" import ...` from `shared/`. The log is one Rust object
in the session (`scratch.journal`). The protocol adapter makes its log
K's, so every writer's call into it reaches K. A writer group changes
nothing to have its records kept by K. The notes below say what each row
on this seam still needs.

### protocol

Adopted (`oracle/adapter/journal_types.rs`, `journal_impl.rs`, `setup.py`).
`TxnJournal` keeps K's seven-word records and nine journal words, and each
writer's preimage in a second list at the same index. Two lists keep each
element no larger than Rust's `Undo`. That matters: `trim` keeps
64 KiB / element-size entries, and `tests/order_allocation.rs` refuses
the shrink a larger element would make.

| Rust | K |
| --- | --- |
| `TxnJournal::begin`, `stamp` | `core_journal_begin`, the state's words 0..2 |
| building each `Undo` and moving its mark (`record`, every `before_*`) | `core_journal_note` |
| the first-touch tests (`before_heads`, `before_keyed`, `first`) | `core_journal_first_touch` |
| `node_touched` | `core_journal_touched` |
| `replay_step`'s bounds and its done | `core_journal_work` |
| each replayed record's tag, and the marks it puts back | `core_journal_undo` |
| `Paged::len`, `reserve_one`, `pop`, `truncate` | `core_paged_len`, `core_paged_grows`, `core_paged_shrinks`, `core_paged_keep`, `core_paged_last` |
| `TurnScratch::mark` and `reset`, the scope's watermark | `core_journal_scope` |
| `reset_step`'s pops and its loop over splice batches | `core_scratch_left`, `core_scratch_splice` |
| `PreAdmissionReserve::finish`'s reserved record | `core_protocol_finish` |

This frees `journal.rs` (875 lines). `door.rs`'s ticket undo is K's
record now (tag 0), so this seam no longer holds `door.rs` back. It stays
partial for its own live state: the ticket table and status pool the
adapter keeps in Rust (`tickets.lsrk` has their K form). That is
protocol's own row, not a seam.

### demand

`demand.rs`: K captures each cell's state (`graph.lsrk`). The adapter's
`forward` hands each entry to `TxnJournal::before_cell`, which is now
`core_journal_note` with tag 3 (demand), the cell id as key and the
cell's mark carried. Nothing changes for this seam. `demand.rs` waits on
the demand boundary values (`CellId`, `DemandValue`, `Expr`,
`RootKind`). The journal frees no demand row.

### layout

`layout_seam.rs`: the K rows' first-touch log reaches the journal through
`before_layout_k`. When the protocol adapter runs on the same tree, the
layout setup gives the row state the log's tag 18 (layout K, carried).
It adds the conversions both ways (`layout/oracle/adapter/setup.py`,
`k_log`). Alone, the layout check runs on the Rust journal. The row waits
on the computed style (the cascade) and the layout driver. The journal
frees no layout row.

### isolation

`sub_arena.rs` keeps its own undo log, `SubArenaUndo`, not the
session's journal. The exact change is to keep that log as
`shared/journal.lsrk` records in the isolation adapter's words:

- new tags 19..22 (slot allocated, bytes changed, slot removed, quota
  changed), each of class none;
- the key is the slot's bits and the image is the field index or the
  arena;
- the preimage (`SlotUsage`, `SubArenaQuota`) stays in a list beside the
  records, as protocol does;
- `rollback` takes each record through `core_journal_undo`;
- `arena.lsrk` already computes each step's counts.

Adding tags leaves every published record's layout as it is. The row
also waits on the poison ledger and the slot usage map, so this alone
frees nothing.

### lead

`slot.rs`: `SlotAllocator::write`, `allocate` and `release` record
`MetaPage`, `Meta` and `Heads` through the journal. With the protocol
adapter those records are K's. The lead's K allocator (`lead/slot.lsrk`)
keeps a second undo arena (`CoreSlotUndo`) with its own rewind. The exact
change is for `core_slots_write` and `core_slots_before_heads` to take the
journal's words and the meta column's mark, and to call
`core_journal_first_touch` and `core_journal_note` (tags 13, 14, 15) in
place of `CoreSlotUndo`. One log then serves both. The row also waits on
generic stable addresses (the pooled typed rows), so this alone frees
nothing.

## Seams: CoreSession composition (next, not started)

The next seam in [SEAMS.tsv](SEAMS.tsv) holds 4,625 lines. The session
(`lib.rs`) is the Rust object that composes every group's state and runs
a turn: it admits the turn, begins the journal, runs the caller's
closure, then either stages the writes into the next reader and delta
(`prepare`) and publishes, or replays the journal and resets the
scratch. `stepped.rs` runs the same turn in chunks, yielding to the host
at checkpoints. K already owns the turn's verdicts (`session/turn.lsrk`)
and, since the journal seam, every journal and scratch decision inside
the turn. What stays Rust is the sequencing.

The exact change, in the order it would free rows:

1. `stepped.rs` (644): a K turn plan. `core_turn_next(edit plan:
   Slice[u32], ...)` returns the next phase (splice batches, splice edit
   chunks, writes, touched nodes, layout rows, publish, replay, reset)
   and its range, using the four chunk sizes `stepped.rs` fixes (8 splice
   batches, 32 splice edits, 32 writes, 32 nodes), and says whether to
   yield before it. The host runs each phase's writer and awaits a
   checkpoint when K says so. The row is complete when the stepped
   adapter takes every range and yield from K and the crate's stepped
   tests fail when K's plan is replaced.
2. `prepare`'s walk over the writes in `lib.rs`: per write, K decides
   the stale-slot refusal, the first node touch (already
   `core_journal_first_touch`) and the removed row's retirement (already
   `turn.lsrk`). This leaves `lib.rs` partial: the `Turn` methods
   dispatch to every group, and publication is the scene group's reader
   and pending delta.
3. `document.rs` (132) and `window.rs` (239) wait on callbacks (the
   guarded closures) and on the scene's nodes respectively. This seam
   frees neither.
4. The five test rows (`door_schedules.rs`, `subject.rs`,
   `font_range.rs`, `limits.rs`, `shipped_ir.rs`, 2,192 lines) are
   partial because their K replays cannot build a session. They already
   pass through every adapter in the laws check. They become complete
   only when a K unit can run a turn, which needs this seam and the
   pooled typed rows.
