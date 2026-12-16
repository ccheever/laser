# Contract types parallel implementation

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The lead owns the root
files, vendor snapshots, aggregate evidence and lead/ implementation.
Each other group has one writer in the directory of its group name.
Include its oracle, seeded mutations, ordered sources, check command and
proposed coverage rows there. The lead joins by Rust path. No shared
file edits by group writers. Inline Rust tests belong to their source.
Start with constructed inputs on the frozen schema while producers land.

## Group launch

[GROUPS.tsv](GROUPS.tsv) assigns all 67 files. Its needs column gives
assembly order. The lead takes one open group at a time after its dependencies
pass. Separate group writers can use constructed inputs on the frozen schema.
For driver begin with the stores and scope.
The lead combines its three completed files (397 lines) with the original
records group (1,238). Records had the most direct consumers among the
open groups. This keeps the existing lead/ paths and gives the 12 other
groups a single provider for field lookup, sink and frame operations.
The completed URL and frame slice needs only shared and base text.
The full list and counts live in inventory.tsv. The lead records only
its own ten rows in coverage.csv per WORKAROUNDS R6. Each other group
keeps its own coverage.csv and check.sh. Put requests for
shared layout changes in the group's NOTES.md under "For the lead".
Read [LEAD-NOTES.md](LEAD-NOTES.md) for decisions and integration issues.

## Frozen interface

Use [shared.lsrk](shared.lsrk), SHA-256
`8e94807c58c8192811cf95c046b166eae329db2149f2319bad72dc5d7ff6051a`.
It defines the frozen layouts. Tagged integer records encode
all shared sums. The comments fix tag numbers and payload meanings.
The layouts are public projections. Validate IDs, flags, ranges, tags
and tag-specific fields at entry. Private constructors and the arenas
that establish validity stay inside their owner. The [API map](README.md)
includes methods across Rust modules and re-exports.

On compiler 3214567e, `./check.sh imports` passed all 40 records
and 153 fields of the frozen schema and the 13 public service
records with 84 fields under [shared/](shared/). The [probe](oracle/schema.py)
builds a reader and a client for each set. Each client passes its
record to the reader, receives it back and checks every field.
Native O3, ASan/UBSan, Pilot and Wasm passed. See [the results](oracle/imports.json).

Stage the original modules as siblings. Import the record from its
defining module in both the provider and the client, including
nested types. For example, `from "shared.lsrk" import CtFrame`.
Shared records and borrowed arenas of these records can cross
a K call. Keep the arena owner in the calling module. Pass a
scalar ID for a handle and integer tags for sum choices, or keep
the typed operation in its defining file. A single file cannot
import two definitions of the same name. Use separate clients
for the two CtSignature declarations. Keep the original names
and layouts. See [BLOCKERS.md](BLOCKERS.md) for isolated examples.
Prefix public names with Ct, ct_, CT_ or test_ct_. Order private
helpers before callers and tests last.

Use the unchanged syntax and plan schemas from vendor when a joined
call consumes their rows. Do not join whole vendors with duplicate
dependencies. Stage their one canonical provider per graph. The lead stages
PlanText and the message scanner with strings.lsrk. With shadows.lsrk
it includes plan_schema_span and plan_schema_vocabulary from the
original runtime. It now selects the syntax declarations for method
names and argument messages, plus the two spelling comparisons. The
join normalizes two-space indentation to tabs in scratch. Keep the
vendored original files unchanged. Reuse these providers when joining
another group.

## Assembly

`./check.sh build` stages all landed groups in GROUPS.tsv order.
It adds the Plan, route, branch and expansion inputs for the
build-only graph. The expansion reader imports four syntax modules
directly. The caller lends writable text and keeps a separate
arena of diagnostic IDs with the normalized lease. On success
read the errors in encounter order and continue with the surviving
root. Discard both on a capacity or unsupported result. To preserve both sets of public layouts, only the staged
flat source qualifies the two service names as CtSignatureRow and
CtInputExpansion. Arena services stay public in their defining
module and private in the staged root so a Wasm host never
receives an arena. Neither defining file changes. The compiler
verifies the native and Wasm targets with Lean. No test or Rust
build runs in this mode.

The full check also runs reference comparisons, the lead and
combined suites and each independent group before publishing
evidence. It keeps the original joined comparison and the newer
provider experiment separate so both remain reproducible.

Each group can list its production inputs in sources.txt in compiler
order, one relative .lsrk path per line. Otherwise use the group's
production .lsrk files in dependency order. Keep fixtures in oracle/.
The lead stages one copy of shared.lsrk, the required vendors and the
production sources for the native and wasm32 joined builds. It strips
sibling imports after checking their providers, rejects duplicate
definitions and verifies with Lean before compiling. The group tests
also exercise the native modules with their real imports.

## Stores, publication and release

* One K check owns one generation. The caller lends the immutable
  syntax document, a style-name predicate table for the names in that
  document and optional strings for the duration of the check. A
  Checked publication retains the document owner through the last read.
  Syntax owns the expanded file. IDs in one document or generation
  never name rows in another. No borrowed slice lives inside a record.
* The check allocates typed arenas, passed explicitly with edit for
  writers. For freestanding entry points K carves disjoint caller loans
  with the same indices. IDs are u32 positions, zero valid, 0xffffffff
  absent. Counts are u32, total bytes and credits u64. A vector ID indexes
  a CtRange of contiguous u32 edges. A map ID indexes a CtRange of
  CtEntry rows. An optional scalar with the full u32 domain uses a
  present row. Sort maps by Rust keys and preserve file and field order.
  The store writer interns validated UTF-8 by bytes and compares full
  values on hash collision. Use canonical text IDs for frame keys.
  CtSpan keys compare source coordinates as in syntax, ignoring expression.
* The algebra writer appends immutable CtTy rows after their children.
  The check owns the text, types and edge arenas. A branch owns its
  stack of frame IDs, write-ID stack, flags and capture/pagination lists.
  A frame owns its ordered binding range and optional first-position
  index. Clones share immutable frames. Extend or retype into fresh
  storage before switching a branch. Pop drops only that reference.
  CtFrame.names and slots are direct offsets, unlike a vector ID.
* Declarations build CtShapes privately. The check owns fields, names,
  route and collection indexes, signatures, literal data and the four
  observation tables for length, updates, id printing and comparisons.
  Keep one writer, even for observations made while reading a shape.
  Freeze observations for readers. The components pass owns provisional
  CtComponentTypes per file position and publishes the settled root last.
  Source signatures commit only after all parameters and result agree.
* The driver owns a CtWork stack and transient inference memo by syntax
  expression identity. Use explicit continuations for recursive edges.
  The sink owns ordered errors, hole candidates and surface arguments.
  Keep the first equivalent error at a span, cap ordinary refusals at
  20 and preserve the hole exception. Publish the ordered diagnostic
  result and hole map on semantic failure. Publish CtChecked only on
  success after hygiene. Keep errors alive even when the candidate drops.
* Check capacity before commit. Roll back an attempted suffix on a
  storage failure. CtResult carries status and output ID. CtProgress
  adds completed count and remaining budget for resumable work. Preserve
  charges already spent. Cancellation drops private work. Trap discards
  the entire candidate with unknown charge. Retry from the previous
  publication and fresh scratch. The generation owner releases all
  arenas, expanded storage and its document hold after the last reader.
  Stateless URL calls publish only the reported prefix of a caller loan.

## File groups in dependency order

All paths below are relative to contract/types/src unless prefixed
tests/. Append .rs to each stem. The interface column uses logical
stores, passed as explicit loans. Name, type, expression, scope and
shape arguments are u32 IDs unless identified as slices or rows.
For mutually dependent expression rules implement leaf decisions first,
then handlers over already evaluated child IDs. The driver supplies
ct_infer through the work stack at assembly. This separates link order
from ownership of Rust files.

| Writer | Exclusive files | Needs | Provides |
|---|---|---|---|
| algebra | ids, enums, bounds, held, tagged_enums, list_maximum, lists | shared, syntax | ct_ty_unify(a,b), ct_ty_matches_roster(ty,spec), ct_ty_from_roster(spec), ct_shapes_resolve_value, ct_shapes_bounded, ct_enums_accepts_expr, ct_lists_infer_call, ct_list_maximum_fits. Own type construction, range and length proofs and ID marks. |
| lead | url, frame, frames, records, placeholder, sink, surface_arguments, strings, shadows, literals | algebra, plan, base text | ct_admit_url_scheme(raw,sink,custom,ends,edit dst), ct_normalize_http_origin(url,edit dst), policy writers. ct_frame_find by interned name, ct_frame_push_name, ct_scope_push_each_of, ct_scope_push_some_of, ct_scope_push_none, ct_scope_push_let, ct_shapes_member. Frame publication and lookup. ct_records_index, ct_records_field(w,text,name), ct_records_step, ct_records_update, ct_records_nominal, ct_placeholder_materialize, ct_sink_push, ct_sink_keep, ct_strings_step, ct_shadows_declare, literal checks. Own ordered field indexes and issue deduplication. |
| events | payload, selection, failure, geometry, decorations, frame_commands, media, activities, pages, mutations, account | lead | ct_event_record(attr), ct_handler_accepts, ct_handler_arity_message, ct_selection_declare, ct_scope_status_ref, ct_page_status, ct_shapes_page_cursor, ct_account_partition and module-specific command and shape checks. |
| routes | routes, routes_guards, routes_pages | algebra, lead, route | ct_routes_table(routes), ct_routes_check_table, ct_routes_declare, ct_routes_expand_path, ct_routes_query_calls, ct_check_route_guards. Own route and query order, guards and external page purity. |
| collections | collections, collections/bindings, tests/origin_collections, tests/origin_row_fields | lead, events | ct_collection_count_error, ct_collections_declare, ct_collections_status(name,span), ct_collections_check_placements, ct_collections_check_write, ct_collections_check_bindings. Own site maps, write results and all origin suite replay. |
| data | static_data | lead, plan values, num | ct_static_data_declare(file,edit shapes), checked JSON parsing, canonical values and refinement validation. Publish bytes with the resolved type. |
| checks | checks, checks/list_maximum_tests, checks/midi, checks/observe, checks/open_url, checks/permission, checks/sounds, checks/values | algebra, lead, events | ct_can_unify(want,have), ct_check_shape_cycles, ct_check_function_cycles, ct_check_command, ct_check_view, ct_check_attr and owner scopes. Keep directional compatibility separate from symmetric unification. |
| calls | calls, actions, posts, tasks, tasks/sequences | checks, collections | ct_infer_call, ct_calls_refine, ct_actions_check_body, ct_posts_check_targets, ct_tasks_check_tasks, sequence, capture and local write checks. |
| patterns | match_arms, each, properties, persist, owned, injects | checks, calls | ct_match_classify, ct_match_check_exhaustive, ct_infer_expr_match, ct_each_args_scope, ct_check_injects, ct_check_component_properties, ct_persist_check, ct_host_rows_by_placement. |
| components | component, component/derives, closed, uses | patterns, calls | ct_check_component_with, ct_derives_settle, ct_select_unexpanded, ct_check_uses, ct_prefer_call_sites. Own scope refresh, reachability and selective expansion policy. |
| facts | refinements/domain, refinements/eval, refinements/mod | algebra, components | ct_interval_join, ct_eval_fact, ct_narrow_true, ct_narrow_false, ct_refinements_check. Own interval and sequence facts, branch joins and ingress checks. |
| holes | holes, vnext | components, facts, events | ct_hole_info_format_message, ct_hole_info_from_message, ct_collect_and_report, ct_vnext_check_children, ct_vnext_check_root, ct_vnext_check_file. Own candidate ranking, assertions and previews. |
| driver | lib, scope_tests, tests/pages | shared first, all groups for assembly | ct_scope_lookup, ct_scope_push, ct_types_component_scope, ct_ty_is_complete, ct_infer(expr,scope,shapes), ct_ascribe, ct_check_declarations and all ct_check variants. Own stores, syntax bridge, expansion, work stack and final publication. Begin store and scope operations immediately. |

Driver supplies ct_intern(bytes), ct_vector(edge_start,length),
ct_map(entry_start,length) and ct_span(syntax_span) returning CtResult.
Algebra supplies ct_ty_put(row) returning CtResult. The remaining passes
borrow those stores, issue CtWork requests or return CtResult. Absence
without a diagnostic is success with an absent value. Passes emitting
more than one error take an editable sink. Retain unmodified Rust tests
as oracles. Use ordered outputs, refusals, retries, seeded wrong rules
and all three K builds before integrating any group into coverage.
