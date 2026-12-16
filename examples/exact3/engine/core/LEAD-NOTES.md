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
