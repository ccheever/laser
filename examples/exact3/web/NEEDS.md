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

Rows waiting: web/src/plan.rs, web/src/address_payloads.rs, web/src/derive.rs, web/src/leaf_updates.rs, web/src/events.rs, web/src/destructive.rs, web/src/focus.rs, web/src/idref.rs, web/src/nodes.rs, web/src/props.rs, web/src/literal_regions.rs, web/src/regions.rs, web/src/regions/eligibility.rs, web/src/regions/name_guards.rs, web/src/route_requests.rs, web/src/shapes.rs, web/src/mutation_gates.rs, web/src/mutation_host.rs, web/src/drawing.rs, web/src/provenance.rs, web/src/grouped.rs, web/src/list_window.rs, web/src/list_window_lazy.rs, web/src/height_drag.rs, web/src/viewport_pointer.rs, web/src/viewport_list.rs, web/src/resource_heading.rs, web/src/regions/data_arms.rs, web/src/dataset.rs, web/src/css_sheet.rs, web/src/visit_writes.rs, web/src/baked_arms.rs, web/src/list_hint.rs. Lines: 17916.

## exact-plan: `Value` and its canonical encoding

`exact_plan::Value` (plan/src/value.rs) is the result of web's
expression evaluator: `expr::constant` returns `Option<Value>` and
`expr::finite` visits each alternative `Value` (SEAMS.tsv `expr-eval`).
The evaluator is web's, but the value type is the plan crate's. Needed
from examples/exact3/plan: the canonical value encoding (`Writer` and
`Reader` in value.rs) in K, so an evaluator in K can return a value as
bytes that every consumer reads the same way, and a K equality that
matches `PartialEq for Value` (text by bytes, numbers by `==`).

Rows waiting: web/src/destructive.rs, web/src/focus.rs, web/src/grouped.rs, web/src/list_hint.rs, web/src/height_drag.rs, web/src/binding-styles.rs, web/src/expr_alternatives.rs, web/src/expr_analysis.rs, web/src/expr_finite.rs. Lines: 3122.

## exact-diag: `Diagnostic`

The diagnostic object web builds, orders and formats (SEAMS.tsv
`diagnostic`). Needed from examples/exact3/diag: a published record for
a diagnostic (id, class, severity, message span, file and span) and the
K that orders and renders a list of them.

Rows waiting: web/src/admission.rs, web/src/census.rs, web/src/app_data_rust.rs, web/src/app_data_types.rs, web/src/witness.rs, web/src/tx_patch.rs, web/src/visit_writes.rs, web/src/chunk_closure.rs, web/src/diagnostic.rs, web/src/static_pages.rs. Lines: 3074.

## contract: `SourceMap`, `CompileSession`, checker facts

Source maps, symbol edges, the type checker's declarations and the
lowering settlement builder (SEAMS.tsv `contract-session`). Needed from
examples/exact3/contract: records for a source location and a symbol
edge, and K lookups of a file, line and column by span.

Rows waiting: web/src/binding-stops.rs, web/src/drawing_layout.rs, web/src/app_data_types.rs, web/src/app_data.rs, web/src/list_hint.rs, web/src/admission.rs. Lines: 2281.

## exact-core-engine and exact-core-eval: the engine

`CoreEngine` boot and settle, snapshots, `DevStyleSnapshot`, and the
evaluator `exact_core_eval::run` (SEAMS.tsv `engine`). Needed from
examples/exact3/engine: a K entry that settles a plan from its initial
state and returns the snapshot rows web reads.

Rows waiting: web/src/snapshot.rs, web/src/head.rs, web/src/native_route.rs, web/src/plan.rs. Lines: 2295.

## exact-route: `Table` and `PatternIndex`

Route matching over the route table (SEAMS.tsv `route-table`, together
with web's own route rows). Needed from examples/exact3/route: records
for a route pattern row and a K match of a path against the table.

Rows waiting: web/src/region_drafts.rs, web/src/literal_regions.rs, web/src/static_pages.rs, web/src/route_requests.rs, web/src/routes.rs. Lines: 3547.

## External crates

serde_json values, Oxc, Brotli and wasmparser (SEAMS.tsv `json-value`,
`js-ast`, `brotli`, `wasm-parse`) have no Exact3 owner. Per the brief K
owns that work: web uses examples/exact3/base where a port exists (JSON)
and otherwise ports the part it uses locally.
