# Attribute lowering

The table gives the group interface and allocation boundary. See coverage.csv
for which operations actually exist. Names in the K column omit cl_. A
synchronous call borrows one checked generation. The caller retains text,
syntax occurrences, spans, type and Plan IDs until return. Attribute indices
always refer to the supplied sequence, including repeated names. The job
discards unpublished results on failure and retries capacity with fresh
storage. No pointers survive return.

| Rust in contract/lower/src | K | State owner |
|---|---|---|
| attrs::compile_positional_prop | compile_positional_prop | Expression assembler, attribute conversion and builder code |
| Lowerer::attr | attrs | Attribute dispatch and ordered explicit binding rows, job owns surface and font handles |
| attrs::check_owner_clearance, check_layout_pan | check_owner_clearance, check_layout_pan | First conflicting attribute and source occurrence |
| handlers::unheard_toggle, Lowerer::handler | unheard_toggle, handlers | Handler validation and argument order, job lends action and signature tables |
| tables::tag, is_div | tables_tag, tables_is_div | Static tag descriptors and wrapper classification |
| tables::check, implied_bodies | tables, tables_implied_bodies | Content errors and synthetic body ranges, caller retains child trees |
| scroll_bounds::check, stacks, insets_bound, shrinking_scroll, bounded_column | scroll_bounds, scroll_bounds_stacks, scroll_bounds_insets_bound, scroll_bounds_shrinking_scroll, scroll_bounds_bounded_column | Per-element fold and parent flags, values supplies numeric and flex semantics |
| routes::DeclaredRoutesMeta {slot, back, scrolls}, from_file, scroll_expr | ClDeclaredRoutesMeta, routes_from_file, routes_scroll_expr | Job owns slot, back and ordered scroll expression handles |
| routes::top_id_expr, entry_id_expr, is_stack_list, route_arm_match | top_id_expr, entry_id_expr, is_stack_list, route_arm_match | Synthetic syntax and route arm recognition |
| Lowerer::declare_routes, compile_route_guards, compile_path | declare_routes, compile_route_guards, compile_path | Ordered route metadata, deduplication and path instructions in private builder |
| routes::NavPlace {Outside, RootChild, TabbedRootChild, PanelChild, InRoot, InRoute} | ClNavPlace | Element stack owns path, tab links and primary id |
| routes::split_placeholder, matches_id | split_placeholder, matches_id | First index and closed choice fold |
| NavPlace::unnamed, grouped_page, sheet_page, primary_scroll, is_route, enter | routes_unnamed, routes_grouped_page, routes_sheet_page, routes_primary_scroll, routes_is_route, routes_enter | Implied rows, navigation transitions and refusal, elements restores ancestor state |
| match_view::MatchSubject {Resource, Mutation, TaggedEnum, StringEnum}, classify_subject | ClMatchSubject, classify_subject | Subject kind and payload in checked scope |
| match_view::ArmBindingSource {Subject, MutationOk, ResourceFailure, MutationFailure, EnumField}, resolve_arm_bindings | ClArmBindingSource, resolve_arm_bindings | Ordered bindings and field operands |
| match_view::emit_pattern_cond, emit_guarded_unwrap, emit_arm_binding_value | emit_pattern_cond, emit_guarded_unwrap, emit_arm_binding_value | Per-body labels and assembly requests |
| Lowerer::push_unsettled_derive, lower_match_arms | push_unsettled_derive, match_view | Builder owns derives, sites and arm scopes |
| Lowerer::lower_let_node, lower_with_style_node, with_style_defaults | lower_let_node, lower_with_style_node, with_style_defaults | Lexical frame stack, shadowing and inherited row selection |

Run `bash check.sh` with the environment in PORTING.md and RUST_TREE
set to the pinned workspace. The benchmark workload is repeated table
wrapper classification over the same mixed names. Report raw paired
elapsed times and memory with both builds optimized.

## Implemented boundary

The first table is the interface plan. A name there can denote work
still waiting on a producer. See [coverage.csv](coverage.csv) for the
six Rust paths. Only tables and scroll bounds are complete.

* Tables and scroll bounds replace their whole Rust modules. The tree
  projection supplies kinds, child-list identities and exclusive subtree
  ends. K classifies wrappers, checks structure, folds each region and
  determines the runs that need a body. The caller reconstructs the
  selected nodes. Scroll calculations use the values group's flex
  expansion and basis checks, including invalid shorthand fallback.
* Attributes implement special dispatch, positional text conversion,
  transfer-field ordering and refusal, owner clearance, pan admission
  and two ordered tag checks around the external shorthand and field
  checks. The surrounding visitor still handles geometry, list mapping,
  special-property rewrites, ordinary style and property compilation,
  control checks, font state and final binding publication.
* Handlers implement event validation, toggle advice, signature choice,
  parameter naming, arity, diagnostic generation, payload rules and
  argument progress. The adapter lends the active component's action
  lookup, typed parameter projections, argument inference, the expression
  compiler and event IDs. K selects each next argument and publishes
  the action ID only after all offsets and lengths are present.
* Routes implement the first back and scroll field selection, declarative
  mode, stack and arm recognition, policy validation and navigation
  predicates. Guard deduplication and path operation flags have local
  tests. Rust still synthesizes syntax, registers routes and guards,
  expands paths with checked types, handles linked tabs, validates
  scroll placement and walks navigation context.
* View matches implement subject classification and refusal, inherited
  default selection, pattern programs and binding loads. Local checks
  also exercise binding ordinals, field overflow, branch order and
  shadowed reads. Rust supplies scope, inference, field resolution,
  assembler, zero emission, unsettled derives, site and node publication
  and the recursive let, style and arm visits.

## Calls and storage

Use [sources.txt](sources.txt) with the parent join. The group driver
uses that manifest and selects live declarations from the same providers.
Only the parent defines Cl records. The types event and algebra files
under vendor are unchanged copies. The parent supplies the base, syntax,
kernel style, number and Plan sources. The group has no host requests.

The tags stream contains a kind byte followed by little-endian u32 name
and value lengths, then the two byte ranges. Kinds 0 through 8 represent
opaque, string, false, true, numeric, odd and even negation, call and
template. Numbers carry the innermost f64 bits. Route policy uses kind 1
for identifiers. The source owner keeps offsets and spans parallel to
the borrowed stream. Diagnostics use zero for acceptance and otherwise
an offset in the upper 32 bits and byte count in the lower 32. The
payload is a diagnostic ID, NUL and UTF-8 message. CL_NONE selects
the enclosing location where applicable. An all-ones status is a bad
projection or insufficient scratch. Drop private output before retry.

A table tree row has one kind byte, a u32 list ID and a u32 end.
The route directory has u32 stream lengths and one flag byte per row.
The result starts with the back offset, then alternating route indices
and scroll offsets. Render, activation and paint use the enum orders
in oracle/adapter/routes.rs. Inherited frames run outer to inner and
return selected attribute ordinals from the end. Match programs use
the opcode key in match_view.lsrk and six labels private to each call.
The handler publication buffer holds completed count, pending or final
action ID and pairs of code offsets and lengths. Release all scratch
at synchronous return. The caller retains earlier committed bindings
if a later transfer field fails.

## Reproduction

Run `./check.sh` with the compiler, Lean checker, pins, caches and
Rust workspace from PORTING.md. It reharvests the vectors in a private
copy, checks exact equality, runs all three test arms and Wasm, verifies
and builds the static library, then runs the Rust suites and bypass
probes. The last step samples eight kmutate edits per implementation
file with seed 1153. Logs and audit.tsv are under
`$CARGO_TARGET_DIR/lower_attributes_check/group`. A successful run
writes [evidence.json](evidence.json).

`./check.sh replay` needs no Rust source. `./check.sh harvest` writes
a candidate ledger in scratch. `./check.sh sweep` reruns the sampled
mutation check. `./check.sh bench` records six alternating optimized
pairs in [oracle/baseline.json](oracle/baseline.json), with the ordinary
generated bindings and no tracing.

The oracle has 1,791 lines of Rust, Python, K and JavaScript outside
the adapter and 1,028 adapter lines, including installer and forwarding
fragments. There are 969 separate vector rows. These counts exclude
generated bindings, data files, vendored code and the shell launcher.
None contributes to ported Rust coverage.
