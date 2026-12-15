# exact-core-regions in Laser K

Experimental interface for Exact3 fa6a2bcc. The table names the intended
destination of the Rust API, including re-exports. See [coverage](coverage.csv)
for what is implemented. Shipping Rust stays in place.

| Public Rust item | K interface | Writer and lifetime |
|---|---|---|
| Row, attach, find, role, views | Core keyed text row and core_keyed_text_* | Core owns scene state, exposes borrowed views and stable IDs. |
| mount, reconcile | cr_mount, cr_reconcile | Turn owns publication or rollback. Rows transfer on success. |
| mounted::Sites, Default, names, new, mount, node | CrSites, cr_sites_new, cr_sites_mount, cr_node | Session owns names, slot plus generation map and lowered arguments. Show before inserting. |
| Sites::handler, invocation, EventError (UnknownTarget, MissingHandler, ControlPayload, Argument) | cr_handler, cr_invocation, CrEvent status and detail | Invocation owns parameter prefix and first error. Caller lends plan, target and payload. |
| template::ComponentScope (captured, slot_arm), component_scopes, component_fills | cr_component_scopes, cr_component_fills | Plan builder owns per-use capture and first reachable fill. |
| Call | CrCall | Forest owns lowered arguments. An active frame holds the lazy result and reads. |
| Template::declared, lower_forest | cr_declared, cr_lower_forest | Template owns topology, fields and scopes until consumed by Forest. |
| interval, layout_parent | cr_interval, cr_layout_parent | Read-only plan queries, result by value. |
| address, occurrences | cr_address, cr_next | K writes a checked prefix. Iterator offsets borrow original UTF-8. |
| Forest, Render, Forest::render, rows_region | CrForest, cr_render, cr_rows_region | Forest holds compiled programs. A walk owns candidate node and instance lists and a byte budget. |
| Keyed (identity, key, item, bytes, own), Occurrences (len, keyed, runs) | CrKeyed, CrOccurrences | K stages numbered keys and ordered survivor spans per walk. |
| Kept (identity, stands, at, unique_len, identity_index), Fresh | cr_kept queries, empty snapshot | Caller lends prior occurrences. The candidate cannot edit them. |
| Forest::occurrences, appended, occurrence, Rendered (nodes, reads, bytes) | cr_keys, cr_appended, cr_occurrence, CrRendered | Walk owns reads, key charges and staged children. Restore outer reads on failure. |
| LeafBindingPlan, Forest::prepare_leaf_plan, run_leaf_plan | CrLeaf, cr_prepare_leaf, cr_run_leaf | Forest holds branch IDs and dynamic field indices. Execution owns the expression cache. |
| Enclosing (region, value, index, context, lazy), Link, within | CrFrame, CrLink, cr_within | Frame stack owns replay order and lazy reads. No escaping loans. |
| SoleSite (region, node, path, frames, context, call), literal_argument | CrSite, cr_literal_argument | Window owns the captured frame chain and path. |
| WindowRead (Prop, Enclosing), window_inputs | CrWindowRead, cr_window_inputs | Subscriber retains reads crossing its boundary. |
| RowStyle, reads, unchanged | CrStyle, cr_unchanged | Window keeps value and isolated read set, re-evaluation restores earlier reads. |
| Hook, Sole::keeps, tracks_owned, row_style, entered_fill, keeps_window, begin | CrHook query and observation requests | Caller owns hook implementation and retained windows. |
| Sole::charge_outer, release_outer, panel_facts, collects_panel_facts, window_facts, selects_panels | CrHook accounting and panel requests | Enclosing render controls byte balance and owns opaque panel facts. |
| Sole::placed, replaced, retiring, released, schedules, before_kept, render | CrHook placement and render requests | Hook owns schedule, releases charges before rendering again. |
| template::gated::Stand (Free, Open, Held), Gate::holds, render, occurrence | cr_gate, cr_gated_render, cr_gated_occurrence | Gate supplies a stand. Walk owns nesting, suppression and child order. |
| template::delivered::resource, own, Forest::delivered | cr_resource, cr_own, cr_delivered | Borrow wire bytes. K validates the landing and selects replay or full matching. |

Portable indices are u32, byte accounting u64. Validate text at intake.
An ordinary refusal publishes only the indicated prefix. Drop unpublished
scratch on a trap and treat its charge as unknown. Join shared sources in
the order in `order`. Source the lane environment and run `./check.sh`
or `./check.sh bench` here.

## Implemented ownership

The six rows are partial. Only the following portions bypass Rust.
The API table above also lists the work still needed for full ownership.

| Module | K work at runtime | Remaining owner |
|---|---|---|
| gated | `cr_gate` selects hold, keep or descent and parent requirements. `cr_branch` checks Bool and Option. | Rust supplies Gate and Sole callbacks and walks the live tree. `cr_gated_render` tests a flat stand snapshot only. |
| lib | `cr_typed`, `cr_numbered`, `cr_charge` and `cr_refused` control keys, duplicate ordinals and budget checks. | Rust stages values, scopes, reads and survivor selection. Core owns the Turn, keyed text and published rows. |
| mounted | `cr_sites_mount` and `cr_node` maintain a sorted table. `cr_handler`, `cr_invocation` and `cr_named_event` select the handler, argument requests, payload and JSON spans. | Rust owns Names, evaluator programs and errors. serde_json and PlanShapes still convert the individual typed arguments. |
| template | `cr_address`, `cr_decimal`, `cr_next`, `cr_interval`, `cr_layout_parent`, `cr_literal_argument` and `cr_external` own formatting, scanning, topology and two instruction predicates. | Rust builds the forest and manages rendering, bindings, windows and callbacks. |
| template/components | `cr_component_scopes` and `cr_component_fills` own capture selection and the reachable outlet fixed point. | Rust lowers calls and keeps captured values, lazy reads and initialized component slots alive. |
| template/delivered | `cr_resource`, `cr_own`, `cr_runs`, `cr_fresh` and `cr_delivered` check bytecode, validate runs, reject collisions and order requests. | Rust checks list identity, runs keys, answers Kept queries, stages values and falls back to whole matching. |

The adapter lends backing arrays, translates representations and performs
the retained operations above. Only K mutates site and count tables.
Discard staged keys and spans on failure. Only a successful walk hands
the candidate to the caller. The adapter assumes validated plans and
u32-addressable tables. Generated ABI failures abort the experiment.

## Reproduction

Use the pins in [evidence.json](evidence.json). Outside the lane supply
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`
and `RUST_TREE` pointing at the pinned Rust checkout. Use a private
target directory in writable scratch. The runner uses its parent for
two disposable source copies and the generated library. Use an offline
Cargo registry with the pinned dependencies, Python 3, Node and LLVM.

`./check.sh` regenerates [the vectors](oracle/vectors.lsrk), requires
byte equality with the pinned answers, then runs the three K arms,
[mutations](oracle/mutations.tsv), Lean, native library build, Wasm
and integrated tests. The original tests stay unchanged. The adapter
also regenerates the vector stream for comparison. The release timing
command runs a separate address round trip. See [research](research.md)
for memory, failed attempts, remaining blockers and interpretation.

## Scaffolding

These lines are excluded from ported code. Per-file counts are in
`evidence.json`. Generated bindings and scratch copies are excluded.

| Files | Lines |
|---|---:|
| check.sh | 15 |
| oracle/run.py, integrate.py and wasm.js | 203 |
| oracle/vectors.rs and bench.rs | 969 |
| oracle/vectors.lsrk and private.lsrk | 1,638 |
| oracle/mutations.tsv | 34 |
| oracle/adapter, including projection helpers and overlay | 607 |
| Total | 3,466 |
