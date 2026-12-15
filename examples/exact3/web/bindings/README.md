# Static web bindings

Experimental group interface for the ten files in the bindings row of
[GROUPS](../GROUPS.tsv). All Rust symbols here are private to the crate
or a submodule. The table maps the full intended boundary, including unimplemented entry points. Coverage records
which have evidence. Keep shipping Rust until integrated parity is proven.

## Interface and ownership

Names on the right have the prefix `web_bindings_` except where written
in full. A caller lends immutable plan facts and UTF-8 input for one call.
K owns its traversal, scratch contents and decisions. The caller publishes
only a successful prefix and releases all buffers on return, including on
error. Facts owns memoized results per plan generation. Census commits
successful deltas. No pointer or slice survives that generation.

| Rust module and items | K counterpart | State owner |
|---|---|---|
| bindings length, live_length, fixed_style | length, live_length, fixed_style | Style classification over borrowed binding and activity facts |
| changing_slots, fixed_slot, fixed_value, constant_value | changing_slots, fixed_slot, fixed_value, constant_value | Writer union, fixed cache by code range and isolated evaluation stack |
| dead_length_arms, dead_length_site, containing_node, reachable_length | dead_length_arms, dead_length_site, containing_node, reachable_length | Dead set and parent walk, facts retains the set |
| selection, selection_by, graph_controls, scoped | selection, graph_controls, scoped | Binding graph selector over control, route, derive and region facts |
| EQUALITY, RUNTIME, data_attr_step, data_resource_patch | WEB_BINDINGS_EQUALITY, WEB_BINDINGS_RUNTIME, data_attr_step, data_resource_patch | Immutable embedded JS and private patch buffer |
| runtime_id, value, keep, options | runtime_id, value, keep, options | Skipped indices and wrapper bytes, census owns callbacks |
| inputs, subtree_inputs, codes, row_plan, hidden | inputs, subtree_inputs, codes, row_plan, hidden | Ordered dependency set, visit exclusions and retained view expression |
| rollback, cache_turn, cache_declarations, cache_runtime, dom | web_bindings_emit, dom | Ordered, counted hook substitutions and diagnostic bytes |
| runtime, region_store, scope_runtime, scope_wire | web_bindings_emit, scope_runtime | JS selection and scope lifecycle patches |
| constants evaluate | evaluate | Cycle guard and private slot and derive values, core evaluator owns execution |
| members Membership {codes, collection, visit, arms, omit_empty, deeper}, visit, visit_codes, tree | web_binding_members_read, visit, visit_codes, tree | Membership owns per-visit code groups, ordered rows, empty-arm policy and flags |
| stops Stops, collect, for_binding, binds_numeric_state, direct_read, print | web_binding_stops_read, collect, for_binding, binds_numeric_state, direct_read, print | Slot proof table owns ordered f64 bits or first refusal, printer owns branch bytes |
| styles live_choice, numeric | style | Immutable style categories |
| styles Parts {static_css, live_css, declared, tokens, link_ink, paint_parts} | style_parts | Per-node declarations, tokens, ink and paint offsets transfer to projection |
| styles Site {scope, tuples, tag, ink, demand, node_site, shaped, declares_defaults, omitted_color, root_background, document_root}, binding | style_binding | Site borrows mode and node facts, appends to parts and emits census deltas |
| binding_elide RowPlan {deps, fast, key, dominated}, new, enter_row, row_with | row_plan, enter_row, row_with | Row owns dependencies, fast slots and optional enclosing key, caller owns scope |
| elide_value_binding, is_proven_o1_scalar_leaf, passive_lists | elide_value_binding, scalar_leaf, passive_lists | Bounded abstract machine owns stack, locals, saved branches and joins |

## Checks

Use the environment in [PORTING](../../PORTING.md). Set RUST_TREE to
the pinned Exact3 tree or use the default rust directory under LANE_ROOT. Run from this directory. All binaries, tool
caches, staged sources and logs stay under the assigned scratch tree.

| Command | What runs |
|---|---|
| `./check.sh` | Rebuild, harvest and compare, run the web and dependent suites through K, then rerun failures on restored Rust. Writes evidence.json. Exits nonzero for any suite failure. |
| `./check.sh build` | Verify native64 and wasm32 with Lean, emit a static library and Wasm module with no Rust tree. |
| `./check.sh differential` | Run through rung 2 and write differential.json. |
| `./check.sh harvest` | Refresh the Rust fixtures when adding inputs and run the differential checks. |
| `./check.sh combined` | Exercise the lead join order and preserve the full join error even if the smaller builds pass. |
| `./check.sh bench` | Measure owned DOM and rollback results against the original optimized Rust functions. |
| `./oracle/audit.sh` | Run kmutate on each implementation, up to 40 seeds per file, one job. |
| `TMPDIR="$CARGO_TARGET_DIR/webbindings" python3 -B oracle/recheck.py` | Retry each prior survivor, including ambiguous operators, on the current tests. |

The probes in a disposable copy use test-only child modules to access
private Rust functions. They do not change their bodies. The integration
installer replaces those bodies with calls to the generated static ABI
and adds scope frame access to the disposable copy. The separate adapter
crate houses the generated FFI. The Rust tests are unchanged. The
lead's offline runner or the Darwin network sandbox applies to both
test and control runs. The probe, integration and benchmark count as
scaffolding. The original Rust oracle tree stays untouched.

### Implemented calls

The assembly sequence is in `order`. Call web_bindings_emit with a u32
operation and flags. A negative length means capacity (-1), malformed
UTF-8 (-2) or invalid selector (-3). With a nonnegative length the first
status word distinguishes output (0) from diagnostic (5). Flags are
packed from low to high in the order shown.

| Operation | Binding | Flags |
|---|---|---|
| 0 | rollback | cold |
| 1 | viewport_members | none |
| 2 | membership_reader | flat, narrow |
| 3, 4 | instance and commit hooks | none |
| 5 | scoped_runtime | none |
| 6 | cache_turn | journal, instances, cold, graph |
| 7, 8 | cache_runtime and data_resource_patch | enabled |
| 9 | region_store | flat |
| 10 | runtime | scoped |
| 11 | cache_declarations | covered |

web_bindings_style returns length, numeric and live-choice bits.
web_binding_members_read accepts one guard program and the local-slot
flags. web_bindings_scalar_leaf takes slot type tags in plan order.
web_binding_stops_read consumes one initializer and triples of writer
status and arm payloads. The scratch output remains unpublished until
the complete proof succeeds. See [coverage](coverage.csv) for the
remaining responsibilities in each file.


Operations 12 and 13 in the replay files name separate ABI functions.
web_bindings_dom takes sheet and scan flags plus pins and placement.
web_bindings_scope_runtime takes flat, covered, member version, viewport,
member collection, development, transaction split, visit state and
selected shape flags, then node and slot counts. Their return convention
matches web_bindings_emit.

web_bindings_changing_slots publishes the ascending union of handler,
scheduled, delivery and special writes. A negative result preserves the
previous output. Slot ids are zero based. The slot owner and persistence
bits independently forbid fixed reads. Reachability uses parent and arm
handles biased by one. A cycle or out-of-range handle rejects that path.
Visit names pair a depth plus one and a route name id, in that order.

web_bindings_stop_request asks for a mapped CSS value at each reverse
index. A failed mapping aborts in the caller. web_bindings_print reads
the successful UTF-8 replies with exclusive ends in request order. It
builds a private draft and copies the result only on success. Reusing
the replies permits a destination retry without repeating the callback.
All public emitters borrow only for the duration of a call.

### Scaffolding and limits

The adapter has 70 Rust lines and 151 Python installer lines. The
probe, timing, comparison and audit harnesses have 1,651 lines in
check.sh and the top-level oracle scripts, Rust and K tests. This
excludes vectors, diagnostics and generated bindings. No scaffolding
counts as ported source. Run the full command once per scratch tree
at a time because it temporarily patches the disposable copy.

See [coverage](coverage.csv) for the six partial sources and the
test inputs replayed. [Research](research.md) separates the original
full-suite attempt from the focused rerun with the extended ABI.
[Notes](NOTES.md) identify the outstanding dependencies and assembly
errors. The complete group has no integrated or parity claim.
