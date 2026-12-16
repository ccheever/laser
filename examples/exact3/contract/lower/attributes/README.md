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
| Lowerer::attr | attrs_select, attrs_validate | Attribute dispatch and ordered explicit binding rows, job owns surface and font handles |
| attrs::check_owner_clearance, check_layout_pan | check_owner_clearance, check_layout_pan | First conflicting attribute and source occurrence |
| handlers::unheard_toggle, Lowerer::handler | unheard_toggle, handlers_dispatch, handlers_kind, handlers_event | Handler validation and argument order, job lends action and signature tables |
| tables::tag, is_div | tables_tag, tables_is_div | Static tag descriptors and wrapper classification |
| tables::check, implied_bodies | tables, tables_implied_bodies | Content errors and synthetic body ranges, caller retains child trees |
| scroll_bounds::check, stacks, insets_bound, shrinking_scroll, bounded_column | scroll_bounds, scroll_bounds_stacks, scroll_bounds_insets_bound, scroll_bounds_shrinking_scroll, scroll_bounds_bounded_column | Per-element fold and parent flags, values supplies numeric and flex semantics |
| routes::DeclaredRoutesMeta {slot, back, scrolls}, from_file, scroll_expr | ClDeclaredRoutesMeta, routes_from_file, routes_scroll_expr | Job owns slot, back and ordered scroll expression handles |
| routes::top_id_expr, entry_id_expr, is_stack_list, route_arm_match | top_id_expr, entry_id_expr, is_stack_list, route_arm_match | Synthetic syntax and route arm recognition |
| Lowerer::declare_routes, compile_route_guards, compile_path | declare_routes, routes_guard_names, routes_guards, routes_expand, routes_fragment | Checked path pieces and guard requests use the current typed file and builder |
| routes::NavPlace {Outside, RootChild, TabbedRootChild, PanelChild, InRoot, InRoute} | ClNavPlace | Element stack owns path, tab links and primary id |
| routes::split_placeholder, matches_id | split_placeholder, matches_id | First index and closed choice fold |
| NavPlace::unnamed, grouped_page, sheet_page, primary_scroll, is_route, enter | routes_unnamed, routes_grouped_page, routes_sheet_page, routes_primary_scroll, routes_is_route, routes_enter | Implied rows, navigation transitions and refusal, elements restores ancestor state |
| Scope::lookup, infer for subjects and arguments | attributes_scope | K interns spellings and types, builds frames and reads the scoped check. The checker supplies misses. |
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
  The paging protocol and large-field tests are in
  [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).
* Attributes dispatch special names, rewrite link targets and tab
  accessories, parse literal and template inset geometry, select drag
  instructions, check transfer fields in order and publish the
  successfully compiled prefix through a K Plan batch. The ordered tag
  checks now call the K shorthand and field providers. K also checks owner
  clearance, pan admission and numeric text conversion. The shared
  element frame selects the catalogue ordinal, tracks control presence
  and checks placeholder eligibility. K stores messages with their
  original span handles and patches the drag loop at the current
  assembler position. Each ordinary or transfer batch borrows its code
  window, checks Return and materializes Plan rows with the original
  offsets via cl_admit_bindings. Rust lends the element context,
  checks style and font rules, compiles typed values and applies edits.
* Handlers index unordered action names with open addressing. Lifted
  action properties use binary search on ascending action IDs. K runs the
  event checks, selects the signature, validates arity before payload,
  renders type names, emits errors and commits the action when all code
  ranges are present. K classifies raw parameter tags, records diagnostic
  inference replies by occurrence and emits closed literal bodies through
  cl_checked_emit. K calls cl_admit_pending with a projection of the
  current code pool and active body index. The host applies the K-selected
  append or reuses the admitted range. K creates the ordered PlanArgsRow
  values and one PlanHandlersRow. Rust supplies the sharing and inline
  budget decisions, computed checks, general expression compilation and
  node attachment. K rechecks the selected event through the active
  element before consulting the action table. K looks up the event in a committed copy of the
  Plan wire roster. The adapter converts the returned wire ID to the
  corresponding Rust enum variant.
* Routes select metadata, sort and deduplicate query keys, map redirect
  names and select split settings. K builds ClViewRow links from raw
  subtree widths and walks the sealed tree to link tabs. K schedules
  ancestor guards outermost first. The shared ClRouteGuards cursor
  requests predicate compilation, compares interned ranges, asks for
  resource names only on a miss, and waits for route_guard_full before
  advancing. K selects the slot, pending name and sorted unique resource
  IDs. cl_routes_guard_names uses the original postorder expression ID
  and syntax document to trace resource roots in K. Rust supplies syntax,
  registration and navigation context. The isolated
  cl_compile_route_guards helper has local tests.
  The live adapter uses cl_routes_guards.
* cl_routes_expand calls cl_route_path with the typed route table.
  Rust resolves requested inference in the caller's scope. K orders
  and validates all parts before the first assembler edit. After each
  expression compilation cl_routes_fragment uses cl_route_encoding and
  PlanAsm to emit the load or suffix without terminating the expression.
  The retained bytes and triples of kind, input and length belong to one
  call. A text input is a byte offset. Other inputs index the original
  expression array with the route name at zero.
* View matches classify subjects, resolve binding ordinals and sources,
  issue pattern and load instructions, select inherited defaults, plan
  regions and count unshadowed reads through ClScopeWalk. ClValueScope
  keeps the queried capture, and ClOccurrence tracks each resolution.
  K loads the component and child frames and resolves subject names,
  mutation payloads and handler argument types. A computed miss requests
  a scoped check before sealing the query. K assembles leaf operands
  and drives each match receipt through the
  subject, key, region, optional site and both arm callbacks. Rust owns
  the live branch labels, shape and scope handles, derive, site and node
  edits. Child, let and style visits still use the Rust job.

## Calls and storage

Use [sources.txt](sources.txt) with the parent join. The group driver uses
that manifest and selects live declarations from the same providers. The
parent owns shared Cl records. The group uses the parent builder_sources
selector and the components region schedule. ClAttributesTab is private to
the group. The types event and algebra files under vendor are unchanged
copies. The parent supplies the base, syntax, kernel style, number and Plan
sources. The group has no host requests.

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

A table tree row has one kind byte, a u32 list ID and a u32 end. The parent
presence bit distinguishes an absent parent (default view) from a present
parent whose spelling is empty. The route directory has u32 stream lengths
and one flag byte per row. The result starts with the back offset, then
alternating route indices and scroll offsets. Render, activation and paint
use the enum orders in oracle/adapter/routes.rs. Inherited frames run outer
to inner and return selected attribute ordinals from the end. Match programs
use the opcode key in match_view.lsrk and six labels private to each call. A
guard ledger holds its count followed by triples of target, code offset and
code length. Resource indices use Plan order. The private tab arena retains
parent and panel links by preorder index. The geometry reader returns two
pairs of u64 words, each containing either f64 bits or an expression ordinal
followed by its splice flag. It parses pixels at f32 precision before exact
widening. The handler publication buffer holds completed count, pending or
final action ID and pairs of code offsets and lengths. Release all scratch
at synchronous return. The caller retains earlier committed bindings if a
later transfer field fails. A transfer queue starts with the accepted count
and failing ordinal, then schema indices and list flags in source order. The
binding batch holds kind, property ID, offset, length and written bit. The
batch and its generation are private to a single call. Rebuilding the body
index for each literal costs time proportional to the current code pool and
index size. The host retains its canonical pool between calls. The job owns
the actual admitted code ranges and the destination Plan.

## Reproduction

Run `./check.sh` with the compiler, Lean checker, pins, caches and
Rust workspace from PORTING.md. It reharvests the vectors in a private
copy, checks exact equality, runs all three test arms and Wasm, verifies
and builds the static library, then runs the Rust suites and bypass
probes. The geometry comparison regenerates a million cases in both
the reference and control runs. The test binary also compares the two
complete modules to their original Rust on a million generated inputs
each, including public errors, spans and full edited forests. The binary answers stay in scratch.
NaN numeric results compare by class. Other numbers compare by bits,
including signed zero. A splice compares by original ordinal.
Logs and fresh evidence go to
`$CARGO_TARGET_DIR/lower_attributes_check/group`. The driver leaves
tracked inputs and reports untouched. For the parent check it creates
a report in a private stage when the parent has removed the old one.
After a successful check, publish `evidence.json` and `mutation-pins.json`
from the output directory and save `audit.tsv` as `mutation-audit.tsv`.
The committed [evidence](evidence.json) includes the observed compiler
and rustc versions, hashes, Lean counts, vector families and runtime hits.

* With `RUST_TREE` unset, `./check.sh k-only` builds and verifies the
  K library, runs native, sanitizer, Pilot and Wasm replay and checks
  the seeded faults. `./check.sh replay` runs just the three-arm suite.
* `./check.sh harvest` writes candidate vectors in scratch. After harvest,
  `./check.sh probe` runs just the integrated observations and bypasses.
* `./check.sh sweep` checks recorded samples and sweeps changed modules.
  Optional filenames assert the exact set of stale samples. Both full and
  K-only checks verify the ledger and [input hashes](mutation-pins.json).
  Changed files use seed 1153, up to 40 edits and two workers. See
  [equivalent edits](mutation-survivors.tsv). Run `./check.sh audit-edits`
  for the four independent audit mutations and their passing controls.
* `./check.sh bench` records six alternating optimized pairs with
  uninstrumented bindings under `$CARGO_TARGET_DIR/lower_attributes_check/bench`.
  See [baseline.json](oracle/baseline.json) for the published run.

The oracle and repros contain 7,880 lines of Rust, Python, K and
JavaScript including 2,661 adapter lines. The ledger contains 1,722
vector rows. These counts exclude generated bindings, data files,
vendored code and the shell launcher. None contributes to ported Rust
coverage.
