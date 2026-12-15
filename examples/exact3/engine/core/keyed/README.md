# Keyed: receipt admission, snapshot reconciliation and the region schedule

Run `./keyed/check.sh` from the core directory with the environment in the
[crate README](../README.md). `./keyed/check.sh vectors` stops after the
Rust harvest, `test` after the seeded mutations, `mutate` runs `kmutate`
over `receipt.lsrk` and `schedule.lsrk`. Only a full run writes
`evidence.json`.

The group covers `src/keyed.rs` and `src/keyed/` (children, instances,
replace, schedule, text, tree and the tree tests), `tests/keyed_receipts.rs`
with its support, `tests/support/notes.rs` and `tests/order_allocation.rs`.

## What K owns

`receipt.lsrk`:

- A receipt's admission (`KeyedCollection::validate`). It checks the base;
  each row's liveness against the earlier deletes (K sorts the deletes and
  searches them); an insert's place and the length's overflow; a move's
  destination; and a move-before's anchor, which must not be the row itself
  and must be live and held. It also counts the rows read and finds the
  refused edit. The host gives K four words per edit, the facts its own
  comparisons found: whether the fields fit the schema, whether the
  collection holds the row or the anchor, and whether an update keeps the
  row's key.
- A complete snapshot's order reconciliation (`replace_order`). Over the
  snapshot's key ids, K decides:
  - which held occurrence each wanted row keeps (the nth wanted row with a
    key keeps that key's nth held row);
  - which held rows are deleted, and that the deletes come first, in held
    order;
  - when a kept row moves, which is when it is not the first held row still
    standing;
  - which rows are inserted, and the keys compared.
- A move-before's target in `apply_edits`.

`schedule.lsrk` owns all of `schedule.rs`:

- the mount order, which places parents before their children and siblings
  by order and then id, and puts the repeated interval's marker among its
  parent's children;
- `Interval::new`, `common` (the narrowest interval holding a set of
  declarations) and `contains`;
- a region forest's grouping, which sorts sites by group and order with
  regions, uses, slots and nodes in turn, refuses a site with no container
  or a parent in another arm, and skips a site outside the interval;
- each group's lookup;
- the walk, with its 128-level depth refusal and each use's arms taken once.

| Rust | K |
|---|---|
| `KeyedCollection::validate` | `core_keyed_validate`, `core_keyed_validate_words` |
| `Turn::replace_order` | `core_keyed_replace`, `core_keyed_replace_words` |
| `apply_edits` move-before target | `core_keyed_move_to` |
| `schedule` | `core_keyed_schedule`, `core_keyed_schedule_words` |
| `Interval::new`, `common`, `contains` | `core_keyed_interval`, `core_keyed_common`, `core_keyed_contains` |
| `Topology::with_uses`, `children`, `descendants_with_uses` | `core_keyed_topology`, `core_keyed_children`, `core_keyed_walk` (and their `_words`) |

## What Rust or the host still owns

- The rows, their fields and key strings, the hash index of keys, the
  collections and their mounting, label rendering, and the application of
  edits to the session (`apply_edits`: layout nodes, the counted order,
  names and retirement). Rust compares the fields and keys and tells K
  what it found. In the adapter, Rust numbers a snapshot's string keys and
  emits the updates K's kept rows need where the fields differ.
- `update_matching`, the pairwise first pass of `replace_keyed` and of the
  declared tree. It is a loop over the caller's comparison closure, and it
  stays Rust.
- `children.rs`, `instances.rs`, `text.rs` and `tree.rs`: untouched. This
  is glue over session state, the caller's generic values and closures, and
  Rust strings. Their reconciliation goes through K's diff.
- The schedule's ids. The caller's ids are generic (`I: Ord`), so the
  adapter numbers them densely in their order, which keeps the siblings'
  order. For `Interval::common` it gathers each site's ancestors through
  the caller's parent function. The walk's arm functions are evaluated up
  front for every branch and use the forest holds, where Rust evaluated
  them as the walk met them. The adapter also keeps a copy of the grouped
  sites so that `children` can return a slice.
- The memory. K asks for its work areas through `_words` functions. Where
  the walk's stack or result is short, K refuses and the adapter doubles
  them and walks again. Validation asks for its room (on the stack for a
  receipt of up to 16 edits), as Rust's did, so a refused allocation is
  still the turn's verdict.

## Evidence

- `oracle/keyed_probe.rs` and `oracle/schedule_probe.rs` are appended to a
  scratch copy of the unmodified sources. The copy renames the wrapped
  functions and adds one hook at the start of `apply_keyed`; nothing else
  changes. The probes record what K is told and what Rust decided while
  these run: the crate's own tests (one at a time, including the allocation
  refusals of `order_allocation.rs`; the receipt probe does not allocate),
  the plan crate's `hello`, `regions`, `row_slots`, `container_link` and
  `state` tests, and the region crate's tests.
  `oracle/receipt_tests.lsrk` and `oracle/schedule_tests.lsrk` replay
  distinct records of each kind of decision through K, up to the size the
  replay's fixed buffers hold.
- `oracle/edge_tests.lsrk` covers what those tests do not reach: bounds,
  short work areas, unknown kinds, duplicates, cycles, the depth limit, the
  walk's refusal for more room, and each refusal's order.
- The adapter in `oracle/adapter/` replaces `keyed.rs`, `keyed/replace.rs`
  and `keyed/schedule.rs`. The first two are generated from the originals
  with asserted replacements. These run unmodified against it: exact-core,
  exact-sdui-host, exact-core-plan (`hello`, `regions`, `row_slots`) and
  exact-core-regions.
