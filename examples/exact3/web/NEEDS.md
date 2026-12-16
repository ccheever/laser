# Types web needs from other crates

Each entry is a Rust type another Exact3 crate owns that keeps web rows
partial. Web does not declare these in K. Until the owner publishes the
K named here, web's adapters convert the Rust value into flat words at
the call, and the row names the type in its notes. Lines are the rows'
LF counts from SEAMS.tsv. A row can wait on several entries.

## exact-plan: typed plan rows

The rows of the compiled plan (`NodesRow`, `RegionsRow`, `ArmsRow`,
`BindingsRow`, `HandlersRow`, `ActionsRow`, `DerivesRow`) with their
`Range` and `Code` fields, and the string table. Needed from
examples/exact3/plan: a `pub record` per row, with all fields
fixed-width (Update 6 rows across a call), and a K reader that fills
`Slice[...]` of each from the encoded plan bytes. Today
examples/exact3/plan/schema reads rows only as generic `Slice[u64]`
cells. Until then web/shared/plan_view.lsrk fixes one flat word layout
for these tables (SEAMS.tsv `plan-view`), and the adapter fills it from
`exact_plan::Plan`.

Also from exact-plan: `PlanBuilder` (baked_arms.rs marks arms through
it), `bytecode::instructions` (events.rs, baked_arms.rs and others
decode code through it; facts vendors plan_code_iter for reads) and
`Plan::is_component_region` (the children index).

Rows waiting: web/src/plan.rs, web/src/derive.rs, web/src/leaf_updates.rs, web/src/events.rs, web/src/destructive.rs, web/src/focus.rs, web/src/idref.rs, web/src/nodes.rs, web/src/props.rs, web/src/literal_regions.rs, web/src/regions.rs, web/src/regions/eligibility.rs, web/src/regions/name_guards.rs, web/src/route_requests.rs, web/src/shapes.rs, web/src/mutation_gates.rs, web/src/mutation_host.rs, web/src/drawing.rs, web/src/provenance.rs, web/src/grouped.rs, web/src/list_window.rs, web/src/list_window_lazy.rs, web/src/height_drag.rs, web/src/viewport_pointer.rs, web/src/viewport_list.rs, web/src/resource_heading.rs, web/src/regions/data_arms.rs, web/src/dataset.rs, web/src/css_sheet.rs, web/src/visit_writes.rs, web/src/list_hint.rs. Lines: 17567.

## exact-plan: `Value` and its canonical encoding (published by the owner)

`exact_plan::Value` (plan/src/value.rs) is the result of web's
expression evaluator: `expr::constant` returns `Option<Value>` and
`expr::finite` visits each alternative `Value` (SEAMS.tsv `expr-eval`).
The owner's K exists: examples/exact3/plan/values is complete at rung 3
for value.rs (codec, identity, equality, shape and rendering). Use it
unchanged, as facts does under vendor/plan/values:

| Rust | K (examples/exact3/plan/values) |
| --- | --- |
| `Value::from_bytes` | `plan_value_from_bytes` (value.lsrk), into `Arena[PlanValuesSlot]` and `Arena[PlanValue]` |
| `Value::to_bytes` | `plan_value_to_bytes` (encode.lsrk) |
| `PartialEq for Value` | `plan_value_eq` (encode.lsrk); `plan_values_same` for a tagged scalar |
| `Value::Record` fields, `Value::Bool` | `plan_value_tag`, `plan_items_as_slice`, `plan_value_as_bool` (facts/baked_arms.lsrk uses these) |

What stays open is the evaluator itself, which is web's printer (the
expressions and lower groups).

Rows waiting: web/src/destructive.rs, web/src/focus.rs, web/src/grouped.rs, web/src/list_hint.rs, web/src/height_drag.rs, web/src/binding-styles.rs, web/src/expr_alternatives.rs, web/src/expr_analysis.rs, web/src/expr_finite.rs. Lines: 3122.

## exact-diag: `Diagnostic` (published by the owner)

The diagnostic object web builds, orders and formats (SEAMS.tsv
`diagnostic`). The owner's K exists: examples/exact3/diag is complete at
rung 3 for 8 of 13 rows. `dg_new` builds a Diagnostic as an indexed node
tree in caller slices. `dg_set` and `dg_append` edit its fields and
children (range, related, fixes, consequences). `dg_render` formats it,
and `dg_range` gives `Range::in_text`. web builds them through
`diagnostic::refusal` (16 calls in admission.rs, 7 in static_pages.rs)
and `Diagnostic::new`. census.rs also attaches `Fix::command`.

Rows waiting: web/src/admission.rs, web/src/census.rs, web/src/app_data_rust.rs, web/src/app_data_types.rs, web/src/static_pages.rs. Lines: 1605. (witness.rs, visit_writes.rs and chunk_closure.rs left this seam on 2026-12-16: they return plain String errors or Oxc's diagnostics and build no Diagnostic.)

## contract: `SourceMap`, `CompileSession`, checker facts

Source maps, symbol edges, the type checker's declarations and the
lowering settlement builder (SEAMS.tsv `contract-session`). Needed from
examples/exact3/contract: records for a source location and a symbol
edge, and K lookups of a file, line and column by span.

Rows waiting: web/src/binding-stops.rs, web/src/drawing_layout.rs, web/src/app_data_types.rs, web/src/app_data.rs, web/src/list_hint.rs, web/src/admission.rs, web/src/live_replies.rs, web/src/tokens.rs. Lines: 3574.

## exact-core-engine and exact-core-eval: the engine

`CoreEngine` boot and settle, snapshots, `DevStyleSnapshot`, and the
evaluator `exact_core_eval::run` (SEAMS.tsv `engine`). Needed from
examples/exact3/engine: a K entry that settles a plan from its initial
state and returns the snapshot rows web reads.

Rows waiting: web/src/snapshot.rs, web/src/head.rs, web/src/native_route.rs, web/src/plan.rs. Lines: 2295.

## exact-route: `Table` and `PatternIndex` (published by the owner)

Route matching over the route table (SEAMS.tsv `route-table`). The owner's
K exists: examples/exact3/route has table.rs and lib.rs complete at rung
3. `route_run(src, edit dst, edit h)` takes a typed JSON request. For
repeated lookups, publish once (`publish` with `checked`, `indexed` or
`pattern_index`) and then call `route_again` with a copy of the
workspace image (route/README.md, Call protocol). Vendor it unchanged.
web uses `Table` and `param_names`, then `matches` x5 (route_requests.rs),
`matches_pattern` (literal_regions.rs), and `exact_route::canonical` x4
(static_pages.rs, a location operation, location.lsrk). region_drafts.rs
and routes.rs hold web's own route rows, not the crate's table.

Rows waiting: web/src/region_drafts.rs, web/src/literal_regions.rs, web/src/static_pages.rs, web/src/route_requests.rs, web/src/routes.rs. Lines: 3547.

## External crates

serde_json values, Oxc, Brotli and wasmparser (SEAMS.tsv `json-value`,
`js-ast`, `brotli`, `wasm-parse`) have no Exact3 owner. Per the brief K
owns that work: web uses examples/exact3/base where a port exists (JSON)
and otherwise ports the part it uses locally.

## exact-plan `PlanBytes` (plan owner), 2026-12-16

The plan owner's reader `examples/exact3/plan/types.lsrk` (vendored
unchanged by twelve web groups as `vendor/plan/types.lsrk`, sha256
56c6fa00...) declares a private `record PlanBytes` (offset, len: u32).
`examples/exact3/plan/shared/records.lsrk` declares
`pub record PlanBytes` with the same fields. A unit that imports the
shared record and joins the reader holds two declarations of one name.
Needed from the owner: types.lsrk imports PlanBytes (and any other
record shared/records.lsrk now declares) from shared/records.lsrk instead
of declaring its own. shapes (markup-row.rs) waits on it.
