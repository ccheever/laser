# Layout: the box tree, inheritance chains and settled geometry

Run `./layout/check.sh` from the core directory with the environment in the
[crate README](../README.md). `./layout/check.sh vectors` stops after the Rust
harvest, `test` after the seeded mutations, `mutate` runs `kmutate` over
`tree.lsrk`. Only a full run writes `evidence.json`.

The group covers `src/layout_seam.rs`, `src/layout_seam/{inheritance,insets,runs,session,tests}.rs`,
`tests/layout_seam.rs` and `tests/layout_seam/seeds.rs` (4,871 Rust lines).

## What K owns

`tree.lsrk` holds the seam's rows as one `u64` table indexed by slot, 20 words
a slot. Words 0 to 17 are a row's state:

- the tag (generation + 1, 0 for no row) and the box's kind;
- the box tree: parent, first and last child, previous and next sibling;
- the inheritance chain the box is in (previous and next);
- a root's space;
- what the solver settled: the rectangle, the baseline, whether the box
  participates, and a text's first-line baseline.

Words 18 and 19 are the journal stamp of the row's first touch in a turn.
Ids are packed as `(generation << 32 | slot) + 1`, and 0 means none. Every
mutating call takes the turn's stamp and logs each row it touches first
(slot, the stamp before it, the 18 state words) to a log of 1 + 8 × 21 words.
That log is what `TouchStamp` and `before_layout` do in Rust. `core_layout_restore`
puts a row back.

| Rust | K |
|---|---|
| `LayoutSeam::mount` (child list, row) | `core_layout_attach` (with `LayoutKind::accepts_child`), `core_layout_insert` |
| `LayoutSeam::place_before` (links, last child, the solver's next sibling) | `core_layout_place`, `core_layout_solver_next` |
| `LayoutSeam::unmount`, `unmount_async` (links, orphaned children, the row) | `core_layout_detach`, `core_layout_orphan`, `core_layout_remove` |
| `inheritance.rs` `subscribe` (the chain links), `enqueue_readers` | `core_layout_unchain`, `core_layout_chain`, `core_layout_walk` |
| `LayoutSeam::apply_delta` | `core_layout_settle` |
| `runs.rs` `paragraph_root`, run order of `collect_descendant_runs` | `core_layout_paragraph`, `core_layout_runs` (an explicit stack) |
| `require_container`, `is_text_paragraph`, `current_text`, `parent`, `layout_parent`, `layout_fills_root`, `output`, `extended_with` reads | `core_layout_container`, `core_layout_get`, `core_layout_read` |
| `Turn::change_kind` (`text_present`, `field_multiline`, `pressable_link`, `dialog_block`) | `core_layout_switch` |
| `Turn::constrain_root` | `core_layout_constrain` |
| journal rollback of a row's tree state | `core_layout_restore` |
| sizes | `core_layout_table_words` (0 past the slot limit), `core_layout_log_words` |

## What Rust or the host still owns

- The memory. The adapter grows the table by doubling, zeroed, up to
  `core_layout_table_words(SLOT_LIMIT)`.
- The journal object. The adapter forwards each K log entry to
  `TxnJournal::before_layout_k` (an `Undo::LayoutK` record and an image store
  the journal trims with its other images). It also marks the row touched with
  `before_layout`, because the turn settles the geometry of the rows the
  journal saw touched. If the journal refuses, the adapter restores the
  unforwarded entries newest first.
- The style cascade's inputs and results in each Rust row: text, style site,
  selector state, computed style, inline style, subscriber heads (one chain
  head per inherited-input mask) and the scroll interior. The adapter journals
  the Rust row only when one of these changes; an interior the solver changes
  is journaled with the K row's change.
- `insets.rs` (environment samples and inset reader sets): untouched.
- Formatting each run's style and text, `mac_measure_text`, and every
  `LayoutDriver` call.

## Evidence

`oracle/probe.rs` is appended to a scratch copy of the unmodified sources as a
child of `layout_seam`. Eight one-line hooks report each change to the box
tree where it starts: a mount, a move and the solver's next sibling it
gives, an unmount, a subscription with the head the parent holds, a settled
box, a kind switch and a root space. Three `pub(super)` widenings let the
probe read the heads and the paragraph root; nothing else changes. The probe
drives 120 seeded scripts (about 3,300 turns, about a third refused) of
mounts under every kind of parent, removals, moves (some refused as stale),
restyles with sites that inherit different inputs, kind switches, root
spaces and flushes, through a solver double that gives each box a rectangle
from its place (some edges negative), a baseline inside it and a scroll port.
After every turn it hashes every live row's 18 state words and the answers
of the tree's queries: paragraph, the solver's next sibling, container, each
paragraph's runs and each inheritance chain. `oracle/script_tests.lsrk`
replays each reported change through the K calls the adapter makes, with the
turn's journal and the rollback of a refused turn, and must reach the same
hashes on the three arms. `oracle/edge_tests.lsrk` covers every call's bounds
and faults, the first-touch log, restore, a stale generation, short buffers,
links to rows that are not live, and the typography word the scripts do not
reach.

The adapter in `oracle/adapter/` is scaffolding: `layout_seam.rs`,
`inheritance.rs`, `runs.rs`, `session.rs` and `tests.rs` replace the
originals they were adapted from. The adapter's `layout_seam.rs` keeps the
seam's types and its turn, and three child modules hold the rest: the K
row table and its calls (`k_rows.rs`), the box tree's edits (`tree.rs`)
and the style cascade (`cascade.rs`). `setup.py` copies them and adds the
journal record. The unmodified exact-core,
exact-sdui-host, exact-core-plan (`hello`) and exact-core-layout (`fresh`)
tests run against it. No test of these packages nests text inside text, so
none reaches `core_layout_runs` (a nested paragraph's run order); the
probe's scripts and the edge tests are its only evidence, and the check
requires every other call to run under exact-core's tests. `src/layout_seam/tests.rs` reads a row's rectangle in
three places and compares whole rows in one. These read the K row instead,
with the same steps and assertions, and the whole-row comparison gains a K
row comparison beside it.
