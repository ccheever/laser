# exact-core-regions in Laser K

Experimental interface for Exact3 fa6a2bcc. The table names the intended
destination of the Rust API, including re-exports. See [coverage](coverage.csv)
for what is implemented. Shipping Rust stays in place.

| Public Rust item | K interface | Writer and lifetime |
|---|---|---|
| Row, attach, find, role, views | Core keyed text row and core_keyed_text_* | Core owns scene state, exposes borrowed views and stable IDs. |
| mount, reconcile | cr_mount, cr_reconcile | Turn owns publication or rollback. Rows transfer on success. |
| mounted::Sites, Default, names, new, mount, node | cr_program, cr_register, cr_sites_mount, cr_node | Session owns names, slot plus generation map and lowered arguments. Show before inserting. |
| Sites::handler, invocation, EventError (UnknownTarget, MissingHandler, ControlPayload, Argument) | cr_target, cr_handler, cr_invocation, cr_named_event, cr_prepare, cr_argument | Invocation owns parameter prefix and first error. Caller lends plan, target and payload. |
| template::ComponentScope (captured, slot_arm), component_scopes, component_fills | cr_component_scopes, cr_component_fills | Plan builder owns per-use capture and first reachable fill. |
| Call | cr_call, cr_enter, cr_init, cr_frame | Forest owns lowered arguments. An active frame holds the lazy result and reads. |
| Template::declared, lower_forest | cr_declared, cr_lower_forest | Template owns topology, fields and scopes until consumed by Forest. |
| interval, layout_parent | cr_interval, cr_layout_parent | Read-only plan queries, result by value. |
| address, occurrences | cr_address, cr_next | K writes a checked prefix. Iterator offsets borrow original UTF-8. |
| Forest, Render, Forest::render, rows_region | CrForest, cr_render, cr_rows_region | Forest holds compiled programs. A walk owns candidate node and instance lists and a byte budget. |
| Keyed (identity, key, item, bytes, own), Occurrences (len, keyed, runs) | CrKeyed, CrOccurrences | K stages numbered keys and ordered survivor spans per walk. |
| Kept (identity, stands, at, unique_len, identity_index), Fresh | cr_kept queries, empty snapshot | Caller lends prior occurrences. The candidate cannot edit them. |
| Forest::occurrences, appended, occurrence, Rendered (nodes, reads, bytes) | cr_match, cr_end_probe, cr_arm_effect, cr_read_reply, cr_merge_reads | Walk owns reads, key charges and staged children. Restore outer reads on failure. |
| LeafBindingPlan, Forest::prepare_leaf_plan, run_leaf_plan | CrLeaf, cr_prepare_leaf, cr_run_leaf | Forest holds branch IDs and dynamic field indices. Execution owns the expression cache. |
| Enclosing (region, value, index, context, lazy), Link, within | cr_frame, cr_fill, cr_enclosing | Frame stack owns replay order and lazy reads. No escaping loans. |
| SoleSite (region, node, path, frames, context, call), literal_argument | CrSite, cr_literal_argument | Window owns the captured frame chain and path. |
| WindowRead (Prop, Enclosing), window_inputs | CrWindowRead, cr_window_inputs | Subscriber retains reads crossing its boundary. |
| RowStyle, reads, unchanged | cr_check_style | Window keeps value and isolated read set, re-evaluation restores earlier reads. |
| Hook, Sole::keeps, tracks_owned, row_style, entered_fill, keeps_window, begin | CrHook query and observation requests | Caller owns hook implementation and retained windows. |
| Sole::charge_outer, release_outer, panel_facts, collects_panel_facts, window_facts, selects_panels | CrHook accounting and panel requests | Enclosing render controls byte balance and owns opaque panel facts. |
| Sole::placed, replaced, retiring, released, schedules, before_kept, render | CrHook placement and render requests | Hook owns schedule, releases charges before rendering again. |
| template::gated::Stand (Free, Open, Held), Gate::holds, render, occurrence | cr_gate, cr_walk, cr_arm, cr_branch, cr_arm_effect | Gate supplies a stand. Walk owns nesting, suppression and child order. |
| template::delivered::resource, own, Forest::delivered | cr_resource, cr_own, cr_landing, cr_delivered | Borrow wire bytes. K validates the landing and selects replay or full matching. |

Portable indices are u32, byte accounting u64. Validate text at intake.
An ordinary refusal publishes only the indicated prefix. Drop unpublished
scratch on a trap and treat its charge as unknown. Join shared sources in
the order in `order`. Source the lane environment and run `./check.sh`
or `./check.sh bench` here.

## Implemented ownership

K owns the following decisions and state. The adapter supplies storage
and translates foreign plan rows, evaluator programs, instances and
Value handles. Only a successful completion publishes a candidate.
The interface table above also names intended destinations for work
still in Rust.

| Module | K at runtime | Boundary with Rust |
|---|---|---|
| mounted | Site insertion after name admission, target precedence, handler and payload requests, argument program order, named envelope and typed JSON construction | The adapter calls Names and the supplied lowerer and evaluator. PlanShapes validates the plan type graph. The adapter materializes the requested native Value constructors. |
| template/components | Scope and outlet fixed point, indexed call descriptors, argument order, capture and frame policy, initialization, links and path | Rust lends program and value handles, calls the evaluator and Instances service and translates their results. |
| template/delivered | Wire classification, landing pattern, whole-match fallback, places, runs, collisions, replay and charge | The adapter performs requested scope, pointer identity, Kept and evaluator operations. It transfers staged values or drops them on fallback. |
| gated | Arm choice, iterative child stack, gate suppression, parent tracking, initializer progression, text and charge rules, arm entry and completion, read restoration policy | Rust holds the instance writer across nested branch, component and fill calls. |
| lib | Typed keys, ordinals, byte limits, end-edit probes, retained prefix and general matching, two-phase visitation, lexical cuts, payload and property requests, merging read snapshots and cache admission | Rust lends live Scope read sets, holds foreign values in the cache and owns Core publication. |
| template | Addresses, topology, node stack, arm shape, settled loads, fill marking, leaf eligibility, field cache, nested search, shadowing, frame order and style read comparison | Rust retains the compiled Core forest and caller contexts across window replay. |

The stack stores indices. Its backing starts with 34 u32 words and
grows on an explicit request. JSON decoding uses 261 u32 words for
at most 65 type frames plus per-argument scratch. The adapter assumes
validated plans and u32-addressable tables. An ABI trap invalidates the
experiment. [Negative probes](repro/) are outside the build order.

## Reproduction

Use the pins in [evidence.json](evidence.json). Outside the lane supply
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`
and `RUST_TREE` pointing at the pinned Rust checkout. Supply `COMPILER_PIN`
and `EXACT3_PIN` outside the coordinator environment. Use the Rust
toolchain named by that checkout in both disposable copies. Use a private
target directory in writable scratch. The runner uses its parent for
two disposable source copies and the generated library. Use an offline
Cargo registry with the pinned dependencies, Python 3, Node and the native and Wasm build tools.

`./check.sh` regenerates [the vectors](oracle/vectors.lsrk), requires
byte equality with the pinned answers, then runs the three K arms,
[mutations](oracle/mutations.tsv), Lean, native library build, Wasm
and integrated tests. The original tests stay unchanged. The adapter
also regenerates the vector stream for comparison. The release timing
command runs a separate address round trip. See [research](research.md)
for memory, failed attempts, remaining blockers and interpretation.

### Mutation checks

`./check.sh` runs all tests and checks all 66 file-specific seeds.
It also runs `python3 oracle/recheck.py` against the archived
[kmutate samples](mutation-samples.tsv). The replay tests each new
case unchanged first, then changes each possible token on the indicated
line. The sampler does not identify the column. The
[equivalence notes](mutation-survivors.tsv) cover unchanged behavior.
Timeouts are reported separately. To sample the current implementation
again, run the following from this directory with the tools on PATH
and TMPDIR in scratch.

```sh
while read -r file; do
    kmutate "$file" --root . --jobs 2 --timeout 60 \
        --run "python3 oracle/join.py $file" --out "$TMPDIR/$file.tsv"
done < order
```

The file argument selects every test whose transitive dependencies
reach that file and always includes a generated Rust case. Omit the
argument to run all tests in each copy. Neither mode reads Rust sources.

## Scaffolding

These lines are excluded from ported code. Per-file counts are in
`evidence.json`. Generated bindings and scratch copies are excluded.

| Files | Lines |
|---|---:|
| check.sh | 11 |
| oracle/run.py, join.py, recheck.py, audit.py, integrate.py and wasm.js | 400 |
| oracle/vectors.rs and bench.rs | 1,074 |
| oracle/vectors.lsrk and private.lsrk | 2,197 |
| oracle/mutations.tsv | 66 |
| oracle/adapter, including projection helpers and overlay | 1,670 |
| Total | 5,418 |

The three deliberately rejected probes in `repro/` are separate from
the test harness. Run `laser check` on each to reproduce its diagnostic.
