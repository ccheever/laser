# exact-core-regions in Laser K

Experimental interface for Exact3 fa6a2bcc. The table names the intended
destination of the Rust API, including re-exports. See [coverage](coverage.csv)
for what is implemented. Shipping Rust stays in place.

| Public Rust item | K interface | Writer and lifetime |
|---|---|---|
| Row, attach, find, role, views | Core keyed text row and core_keyed_text_* | Core owns scene state, exposes borrowed views and stable IDs. |
| mount, reconcile | cr_mount, cr_reconcile | Turn owns publication or rollback. Rows transfer on success. |
| mounted::Sites, Default, names, new, mount, node | cr_program, cr_register, cr_sites_mount, cr_node, cr_control_id | Session owns names, slot plus generation map and lowered arguments. Show before inserting. |
| Sites::handler, invocation, EventError (UnknownTarget, MissingHandler, ControlPayload, Argument) | cr_target, cr_handler, cr_invocation, cr_named_event, cr_shapes, cr_prepare, cr_argument | Invocation owns parameter prefix and first error. Caller lends plan, target and payload. |
| template::ComponentScope (captured, slot_arm), component_scopes, component_fills | cr_component_scopes, cr_component_fills | Plan builder owns per-use capture and first reachable fill. |
| Call | cr_call, cr_enter, cr_init, cr_frame | Forest owns lowered arguments. An active frame holds the lazy result and reads. |
| Template::declared, lower_forest | cr_declared, cr_schedule, cr_lower_forest | Template owns topology, fields and scopes until consumed by Forest. |
| interval, layout_parent | cr_interval, cr_layout_parent | Read-only plan queries, result by value. |
| address, occurrences | cr_address, cr_next | K writes a checked prefix. Iterator offsets borrow original UTF-8. |
| Forest, Render, Forest::render, rows_region | CrForest, cr_render, cr_rows_region | Forest holds compiled programs. A walk owns candidate node and instance lists and a byte budget. |
| Keyed (identity, key, item, bytes, own), Occurrences (len, keyed, runs) | CrKeyed, CrOccurrences | K stages numbered keys and ordered survivor spans per walk. |
| Kept (identity, stands, at, unique_len, identity_index), Fresh | cr_kept queries, empty snapshot | Caller lends prior occurrences. The candidate cannot edit them. |
| Forest::occurrences, appended, occurrence, Rendered (nodes, reads, bytes) | cr_match, cr_end_probe, cr_arm_effect, cr_read_reply, cr_merge_reads | Walk owns reads, key charges and staged children. Restore outer reads on failure. |
| LeafBindingPlan, Forest::prepare_leaf_plan, run_leaf_plan | CrLeaf, cr_prepare_leaf, cr_run_leaf | Forest holds branch IDs and dynamic field indices. Execution owns the expression cache. |
| Enclosing (region, value, index, context, lazy), Link, within | cr_frame, cr_fill, cr_enclosing, cr_cached, cr_freeze | Frame stack owns replay order and lazy reads. No escaping loans. |
| SoleSite (region, node, path, frames, context, call), literal_argument | CrSite, cr_literal_argument | Window owns the captured frame chain and path. |
| WindowRead (Prop, Enclosing), window_inputs | CrWindowRead, cr_window_inputs | Subscriber retains reads crossing its boundary. |
| RowStyle, reads, unchanged | cr_check_style | Window keeps value and isolated read set, re-evaluation restores earlier reads. |
| Hook, Sole::keeps, tracks_owned, row_style, entered_fill, keeps_window, begin | CrHook query and observation requests | Caller owns hook implementation and retained windows. |
| Sole::charge_outer, release_outer, panel_facts, collects_panel_facts, window_facts, selects_panels | CrHook accounting and panel requests | Enclosing render controls byte balance and owns opaque panel facts. |
| Sole::placed, replaced, retiring, released, schedules, before_kept, render | CrHook placement and render requests | Hook owns schedule, releases charges before rendering again. |
| template::gated::Stand (Free, Open, Held), Gate::holds, render, occurrence | cr_gate, cr_gate_walk, cr_debit, cr_arm, cr_branch, cr_arm_effect | Gate supplies a stand. Walk owns nesting, suppression and child order. |
| template::delivered::resource, own, Forest::delivered | cr_resource, cr_own, cr_landing, cr_delivered | Borrow wire bytes. K validates the landing and selects replay or full matching. |

Portable indices are u32, byte accounting u64. Validate text at intake.
An ordinary refusal publishes only the indicated prefix. Drop unpublished
scratch on a trap and treat its charge as unknown. Join shared sources in
the order in `order`. The build reads committed K sources only.

## Implemented ownership

K owns the following decisions and state. The adapter supplies storage
and translates foreign plan rows, evaluator programs, instances and
Value handles. Only a successful completion publishes a candidate.
The interface table above also names intended destinations for work
still in Rust.

| Module | K at runtime | Boundary with Rust |
|---|---|---|
| mounted | Compressed binary trie insertion after name admission, target precedence, handler and payload requests, argument program order, named envelope and typed JSON construction | The adapter calls Names and the supplied lowerer and evaluator. K checks the plan graph with the shared js/value builder, including cycles, unvisited option children and invalid field-name references. The adapter materializes the requested native Value constructors. |
| template/components | Indexed worklist for outlet reachability and scope, indexed call descriptors, argument order, capture and frame policy, initialization, links and path | Rust lends program and value handles, calls the evaluator and Instances service and translates their results. |
| template/delivered | Wire classification, landing pattern, whole-match fallback, places, runs, collisions, replay and charge | The adapter performs requested scope, pointer identity, Kept and evaluator operations. It transfers staged values or drops them on fallback. |
| gated | Arm choice, iterative child stack, gate suppression, parent tracking, initializer progression, traversal depth, text and saturating charge balance, arm entry and completion, read restoration policy | Rust holds the instance writer across nested branch, component and fill calls. |
| lib | Typed keys, ordinals, byte limits, end-edit probes, retained prefix and general matching, two-phase visitation, lexical cuts, payload and property requests, staged slot index, merging read snapshots, property tokens and saved dependencies | Rust lends live Scope read sets, holds foreign values in the cache and owns Core publication. |
| template | Addresses, topology, node stack, arm shape, settled loads, initializer order and spans, statefulness, fill marking, leaf eligibility, field cache identity, nested search, shadowing, frame order and style read comparison | Rust retains the compiled Core forest and caller contexts across window replay. |

[initializers.lsrk](initializers.lsrk) takes borrowed CrArmedNode rows
and owner IDs. It writes one flat slot queue for the foreign lowerer
and an index into the results for each arm. Grouping first would
change which lowerer failure is visible. [memo.lsrk](memo.lsrk)
defines CrExpression and CrProperty once. Only a successful normal
field replaces the last expression. A property token becomes visible
after K saves its read IDs. The slot index is sorted on insertion.
The adapter builds the BTreeMap for Instances only at transfer.
[gate_state.lsrk](gate_state.lsrk) edits a CrGateWalk per traversal.
It keeps a refused charge visible and restores the enclosing depth
on return. Rust still lends storage for these records and calls the
foreign services.

The stack stores indices. Its backing starts with 34 u32 words and
grows on an explicit request. JSON decoding uses 261 u32 words for
at most 65 type frames plus per-argument scratch. The adapter assumes
validated plans and u32-addressable tables. An ABI trap invalidates the
experiment. The native binding and Wasm both take u32 slice lengths.
A flattened projection or key pool beyond 4,294,967,295 elements can
still be refused even where native Rust would answer. All coverage is
limited to representable projections. See G5 in [the response](AUDIT-RESPONSE.md).
[Negative probes](repro/) are outside the build order.

## Reproduction

Use the pins in [evidence.json](evidence.json). Set `LASER` and
`LASER_LEAN_CHECK` to the compiler and Lean checker. Use private writable
directories for `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` outside both
source trees. Set `K_PIN` or `LASER_PIN` to the full commit of the executable.
The runner prefers `K_PIN` when both are set. It hashes the executable
before and after verification. Use Python 3.9 or later and native build tools.
Keep the published base snapshots in the Laser checkout. Both modes match
each vendored base source against them byte for byte, report the newest
match and reject private edits. This run uses base 007. Other vendored
sources must match the current copies under engine/core, engine/core-eval,
plan, num and js/value. Both modes record those hashes.

- `./check.sh k` joins, verifies and builds the native archive with
  `RUST_TREE` unset. It writes `k-only.json`.
- `./check.sh` also needs Node, Wasm tools and an offline Cargo cache.
  Set `RUST_TREE` to the pinned Exact3 checkout and use the toolchain
  from its rust-toolchain.toml. Supply `EXACT3_PIN` for a source archive
  without Git metadata. The runner regenerates [vectors](oracle/vectors.lsrk)
  in a disposable reference copy and requires byte equality. It runs
  all three K arms, mutations, Lean and Wasm. A second disposable copy
  runs the original Rust suites through the adapter and regenerates the
  entire vector stream with app-modules enabled.
- `./check.sh bench` prints paired release samples for address round trips,
  component scopes, initializer grouping, staged slots, cached properties,
  gate charges and read merging, small and paged. The read workloads
  include the adapter's `oracle/adapter/reads.rs` unchanged. See
  [research](research.md#compiler-update-7) for storage costs and
  remaining blockers.

Outputs live in `$CARGO_TARGET_DIR/regions` (`$WORK` in command logs).
The two source copies (`$COPIES`) are temporary children of that directory.
The committed evidence and [function inventory](functions.csv) are
snapshots of `evidence.json` and `functions.csv` from a successful run.
The runner leaves both input trees untouched.

### Reading the evidence

See [the audit response](AUDIT-RESPONSE.md) for file-level limits.
Mounted has reached rung 2. Named events and type graph validation
are exercised by the app-modules harness.
Component entry has integrated evidence, but component fills are covered
only by the differential harness, so the components row stays at rung 2.
A test-only copy of the generated Rust binding records every thread
that completes each export. It makes no Rust heap allocation on the
calling thread. It keeps a thread handle in a fixed static table and
writes the markers from an `atexit` handler. The unchanged plan suite
counts allocations per thread, so a tracer that allocates changes its
answers. The markers distinguish the three unchanged Rust suites from
the app-modules vector generator. Every exported adapter operation must
be reached. For each export the runner replays one observed caller with
its Rust binding returning an error before entering K. The replay must
reach that bypass, omit the completed call and fail. Per-stage markers
also have to cover the committed inventory. A function reaches rung 3
in the inventory only when a silent default makes an unchanged
regions, products or plan test fail. Up to five tests per suite are
tried, one for the eight audit caps. A completed call alone earns
rung 2. Returning a silent zero from each of 13 direct exports must
break the adapted vector run with an assertion. A completed
vector harness call or a rejected mutation in a generated differential
case earns at most rung 2. Other
functions stay at rung 1, even when private K tests exercise them.
No private helper inherits a caller's rung. The three inline Rust tests
remain in their original module. There are no standalone test files.

### Generated comparisons

The seeded [Rust example](oracle/generated.rs) links the unmodified
crate and the release K library. It harvests the private bytecode and
counting functions from the Rust pin. It runs two million rounds of
bytecode, address, kept key, event envelope and JSON comparisons, and
checks the typed constructor stream for every syntactically valid JSON
argument. The driver requires at least a million arguments to reach that
stage. Signed zero and other non-NaN numbers compare by bits. NaNs
compare by class. The evidence records the seed and observed loop counts.
Additional depth and byte sweeps are outside those counts. Run the
release example in the target directory to reproduce a disagreement.
The first failed assertion reports the case.

The vector generator passes both zero signs, both infinities, NaN
and the smallest positive subnormal at each floating payload position
in typed keys, places and run pieces. Each input travels as raw u64
bits. The comparisons check key bytes or refusal, integer conversion
and the classification of run pieces.

The generator also compares the release adapter with Rust on the
two ordinal overflow paths, and compares all component rows for open
chains and closed cycles at eight sizes. K uses local arenas for pending
and deferred paths, visited pairs, caller links and type validation.
The host owns input projections and completed rows.

The mount trie stores a three-word leaf per site and a three-word
branch per split. A search visits at most 64 distinguishing bits.
Publication still belongs to the caller. Each count bucket has a
packed span biased by one followed by a u64 counter. A checked increment
overflow returns -4 and the debug adapter restores the Rust panic.
Release wraps the count. Zero after wrapping remains an occupied slot.

### Mutation checks

`./check.sh` runs all tests and checks the file-specific seeds.
It also runs `python3 oracle/recheck.py` against the archived
[initial samples](mutation-samples.tsv), [repeat run](mutation-reaudit.tsv),
[update 3 run](mutation-update3.tsv), [update 4 run](mutation-update4.tsv)
[update 6 additions](mutation-update6.tsv) and the
[update 7 resweep](mutation-update7.tsv) of pages, forest and mounted.
The [pins](mutation-pins.json) record the compiler of each sweep. The
[short stack](oracle/short-stack.lsrk) must trap at five words. The
replay also checks that lowering the minimum to five lets it through.
For allocation refusals the replay injects a failed push in the original
and the mutant at the same site. The replay tests each new
case unchanged first, then changes each possible token on the indicated
line. The sampler does not identify the column. The
[equivalence notes](mutation-survivors.tsv) cover unchanged behavior.
Timeouts are reported separately. To repeat the update 7 sample,
run the following from this directory with the tools on PATH
and TMPDIR in scratch.

```sh
for file in pages.lsrk forest.lsrk mounted.lsrk; do
    kmutate "$file" --root . --jobs 2 --timeout 240 \
        --run "python3 oracle/join.py $file" --out "$TMPDIR/$file.tsv"
done
```

The file argument selects every test whose transitive dependencies
reach that file and always includes a generated Rust case. Omit the
argument to run all tests in each copy. Neither mode reads Rust sources.

## Scaffolding

These lines are excluded from ported code. Per-file counts are in
`evidence.json`. Generated bindings and scratch copies are excluded.

| Files | Lines |
|---|---:|
| check.sh | 17 |
| oracle Python drivers and wasm.js | 1,028 |
| oracle/adapter, including projection helpers and overlay | 1,882 |
| oracle/mutations.tsv | 115 |
| oracle/vectors.lsrk, private.lsrk and short-stack.lsrk | 3,283 |
| oracle/vectors.rs, generated.rs, bench.rs and harvest/scaling.rs | 2,262 |
| Total | 8,587 |

The K probes in `repro/` are separate from the test harness. Four are
rejected: enclosing, gate, reads and retained-gate. row-field-update is
rejected for its compound field update and passes once the value is
bound first. extent-width builds, and its generated binding shows the
u32 narrowing. Run `laser check` on each to reproduce its diagnostic.
The standalone [Rust shape probe](repro/plan_shapes.rs) also sits outside
the driver. See F5 in [the response](AUDIT-RESPONSE.md) to run it.
