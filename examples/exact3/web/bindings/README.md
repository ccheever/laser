# Static web bindings

Experimental group interface for the ten files in the bindings row of
[GROUPS](../GROUPS.tsv). All Rust symbols here are private to the crate
or a submodule. The table includes intended entry points. Coverage records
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
| fixed_slot, fixed_value, constant_value | fixed_slot, fixed_value, constant_value | Writer union, fixed cache by code range and isolated evaluation stack |
| dead_length_arms, dead_length_site, containing_node, reachable_length | dead_length_arms, dead_length_site, containing_node, reachable_length | Dead set and parent walk, facts retains the set |
| selection, selection_by, graph_controls, scoped | selection, graph_controls, scoped | Binding graph selector over control, route, derive and region facts |
| EQUALITY, RUNTIME, data_attr_step, data_resource_patch | WEB_BINDINGS_EQUALITY, WEB_BINDINGS_RUNTIME, data_attr_step, data_resource_patch | Immutable embedded JS and private patch buffer |
| runtime_id, value, keep, options | runtime_id, value, keep, options | Skipped indices and wrapper bytes, census owns callbacks |
| inputs, subtree_inputs, codes, row_plan, hidden | inputs, subtree_inputs, codes, row_plan, hidden | Ordered dependency set, visit exclusions and retained view expression |
| rollback, cache_turn, cache_declarations, cache_runtime, dom | web_bindings_emit | Ordered, counted hook substitutions and diagnostic bytes |
| runtime, region_store, scope_runtime, scope_wire | web_bindings_emit | JS selection and scope lifecycle patches |
| constants evaluate | evaluate | Cycle guard and private slot and derive values, core evaluator owns execution |
| members Membership {codes, collection, visit, arms, omit_empty, deeper}, visit, visit_codes, tree | web_binding_members_read, visit, visit_codes, tree | Membership owns per-visit code groups, ordered rows, empty-arm policy and flags |
| stops Stops, collect, for_binding, binds_numeric_state, direct_read, print | web_binding_stops_read, collect, for_binding, binds_numeric_state, direct_read, print | Slot proof table owns ordered f64 bits or first refusal, printer owns branch bytes |
| styles live_choice, numeric | live_choice, numeric | Immutable style categories |
| styles Parts {static_css, live_css, declared, tokens, link_ink, paint_parts} | style_parts | Per-node declarations, tokens, ink and paint offsets transfer to projection |
| styles Site {scope, tuples, tag, ink, demand, node_site, shaped, declares_defaults, omitted_color, root_background, document_root}, binding | style_binding | Site borrows mode and node facts, appends to parts and emits census deltas |
| binding_elide RowPlan {deps, fast, key, dominated}, new, enter_row, row_with | row_plan, enter_row, row_with | Row owns dependencies, fast slots and optional enclosing key, caller owns scope |
| elide_value_binding, is_proven_o1_scalar_leaf, passive_lists | elide_value_binding, scalar_leaf, passive_lists | Bounded abstract machine owns stack, locals, saved branches and joins |

## Checks

Run `./check.sh` with the environment in [PORTING](../../PORTING.md) and
RUST_TREE pointing to Exact3. Run `./check.sh bench` for paired samples.
Use the lead's lexical order for production sources. Tests and adapters
under oracle are scaffolding and earn no port credit.

The harness adds a test-only child module in a disposable copy to call
the original private Rust bodies. The pin contains no public entry to
them. The first probe has 22 lines of Rust, the timing driver 36 and
the forwarding adapter 22. The anonymous build products stay under
CARGO_TARGET_DIR. Regenerate the fixture with `./check.sh harvest`
only when adding oracle inputs. A normal run compares fresh results with
the checked-in bytes and fails on drift.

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
