# Publication facts

This group owns the seven implementation files and two test inputs
assigned to facts in [GROUPS.tsv](../GROUPS.tsv). Names here specify
the target interface. See [coverage.csv](coverage.csv) for actual progress.
Each function name below has the prefix `web_`. Use the single shared
[types.lsrk](../types.lsrk) from the lead for cross-group descriptors.

| Rust items | K entry points and ownership |
| --- | --- |
| plan::Plan, new, Deref, unselected, selection, for_projection, select_timers | plan_new and plan_* views borrow immutable exact_plan rows and establish an owner for every publication's WebFacts, WebTimers, locations and idref tables. Release view-local state at publication end. |
| Timers, iter, is_empty, Index, TimerIter | timers_* maps each view index to a row in input order. The plan retains the rows. |
| RouterCache, for_publication, evaluation_router, boot, route_table, route_index, route_pattern | router_* and plan_* retain a router for an equal publication key and memoize route lookups. Release on key change. |
| Facts, copy_to_selection, local_style_turn, ConstantDerives, new, hash, Deref, ColdRegion | facts_*, constants_* select which immutable tables to share, retain digest and cold-region rows, and own per-view flags. |
| handler, baked_arms, route_arm, baked_arm, baked_site, baked_path, view_nodes, view_bindings, view_handlers | plan_* filters the indexed view using guard and handler overrides without changing source IDs. |
| children_all, children, uses_at, slots_at, nodes_at, regions_at | plan_* reads ordered child, component and binding indexes populated once by the plan owner. |
| snapshot::MonospacePlatform, Platform and StyledPlatform measure, open_engine, Snapshot::read and settle, navigation | snapshot_* computes metrics, requests engine and input reads, owns settlement and navigation results and releases on refusal or cancellation. The host performs requested reads only. |
| baked_arms::mark, branch | baked_mark and baked_branch select immutable Boolean answers and guard projections. The publication owns the ordered marker table and releases it after applying the plan edits. |
| list_maximum::Carrier, runtime, route_helpers, limit, contains, admit, write, without_carrier, visit | list_maximum and list_* own the checked-list writer and helper demand. The script owner publishes complete output. |
| list_hint::Hint, Cache, collect_cached, attach | list_hint_* owns the ordered hint table and invalidation. The result owner consumes edits. |
| address_check::Sink, PROPERTIES, url_arguments, carries, diagnostics | address_* owns the URL argument and diagnostic tables in plan order. |
| address_payloads::has_credential_events, control, seeds, attach | address_payloads_* walks endpoint dependencies and emits graph edits. The graph owner applies them on success. |

The tests in baked_arrangement.rs and list_decl.rs remain unmodified Rust.
A check limited to a guard or a writer cannot claim the surrounding
publication tests as replayed.

## Baked guards

Run `./check.sh` with the environment in the parent README for Rust
differential checks, Lean, K replay, Wasm and seeded faults. `./check.sh k`
uses committed vectors without the Rust checkout. The harness has
1,370 lines of code plus 111 JSON lines and no integration adapter.

Supply a single byte store and word arrays. A byte span is an offset and
length. Derives use two spans for name and body. Resources use one span
for the initial value and one selected byte in a parallel array. Regions
use a When flag and one span for the subject. web_baked_branch returns
-1 for an unknown guard and otherwise the arm index. web_baked_mark
returns the number of triples written or -1 on refusal. Each triple is
a region ID, a Boolean and a derive ID. On its first occurrence, call
web_baked_guard with that Boolean and derive ID. Its last nine bytes
encode the constant body (three) and reference (six). The prefix is the
derive name. Discard output on a negative result.

## Selection and indexes

Import the WebPlan, WebTimers and WebRouterCache descriptors from the
shared file. web_plan_new takes a plan handle and fresh timer and facts
handles. web_plan_selection and web_plan_projection take the source
descriptor, a new owner for the output and, in projection, the booted
plan handle. The returned descriptor has no source map. The projection
drops the source router cache. Reissue timer rows in selection order
including repeats, with a separate presence bit for an empty selection.

For web_plan_baked_path the nodes are pairs of parent ID and arm ID.
Region rows contain parent ID, arm ID, first arm, arm count and baked
ordinal. The arms array gives each arm's region. Use 0xffffffff for
absent nodes, arms and ordinals. web_plan_view_nodes returns original
indices in source order. web_plan_route_arm borrows sorted pairs and
the unmatched-name decision from the regions owner.

For web_plan_children_index concatenate the parent and arm pairs for
nodes, regions, uses and slots. Supply the four counts and one component
flag per region from exact-plan. Output is sorted in place in the reserved
word slice and contains the key, table ordinal and source ID. Retain the
returned word count for all later web_plan_children calls. The resulting
IDs remain in input order within a table and key. The publication owns
and frees the backing slices. A negative count never publishes a prefix.

web_constants_hash takes strictly increasing (derive ID, offset, length)
triples and an immutable UTF-8 byte store. It returns 32 when the digest
is available and 0 on invalid input or insufficient space.

## Checked list values

A type row has five words. The first is a scalar (0), list (1), option
(2) or record (3). Next come the element ID or 0xffffffff, the first
field index, field count and maximum (zero for none). Each field has a
type ID, name offset and byte length. All names are UTF-8. These are
immutable projections of the exact-plan rows.

web_list_maximum takes a type ID, tables and a value and path. Mode
0 emits an unnamed limit, 1 a named limit, 2 a typed write, 3 an admission
and 4 the reason for an unsupported carrier. For mode 4 pass the reason
as the value. web_list_visit takes slot triples like the field triples
and a list of positions to skip. The demand byte is sticky across calls.
Publish only the returned byte count. Negative results discard the
output and do not set demand.

web_list_runtime takes slot type IDs, demand, development, the resource
owner's extended decision and a carrier ID (transaction 0, resource 1,
route 2, scalar region 3). web_list_route_helpers prepends the expression
owner's finite helper bytes. web_list_contains reports whether a type
needs any check, including checks inside nested fields or elements.

Run `./check.sh bench` to time mixed public-guard and ordinary derive
reads on the same deterministic plan. The checked-in harness supplies
the same input table to each implementation before timing starts.

## Long-list hints

web_list_hints takes the plan tables documented at the top of
list_hint.lsrk, one route entry per published document (file span,
pair count, then region and arm pairs in ascending region order) and
writes the `long_list_hints` object as the release build prints it, or
nothing when no row is hinted. A route whose selection equals an
earlier route's reuses its regions, as list_hint::Cache does. The
expression owner supplies the constant of each region subject, the
styles owner the printed pixel length of each written Height and
MinHeight binding, and the contract owner the source locations. The
regions owner supplies whether a region is an indexed route-name guard.

## Snapshot navigation

web_snapshot_navigation answers snapshot::navigation for one node: 1
when its only handler is the router's single transition
`nav = push(nav, url)` fed by a navigate event, or on an anchor by a
press whose one argument is the same code as the node's first Href
binding; 0 otherwise or without a router; -1 for a reference outside
the tables. The caller passes the handlers the release lowered as route
inputs (routes::lowered_inputs), which read as presses.

## Credential address sinks

address.lsrk carries web/src/address_check.rs. web_address_carries says
whether a standard call's result carries its arguments (all but the
seven length, flag and index functions). web_address_property and
web_address_property_name list the eight URL properties and their
names. web_url_arguments returns, per source in ascending string id
(the BTreeMap key is the StrId, not the name), the fetch parameters its
URL template reads; a later fetch of a source
replaces an earlier one, and a template with an unclosed brace or an
undeclared name refuses with the fetch's index, for which
web_url_template_refusal writes the message. web_address_unique drops
repeated mutation leaks, and web_address_field, web_address_sink,
web_address_message and web_address_hint write the finding text.

The callers keep what other owners compute: the leaks themselves
(visit_writes::addresses), source ranges (provenance) and the
accessibility label in Rust's `{:?}` form (projection props).

## Credential payloads

payloads.lsrk carries web/src/address_payloads.rs except the graph.
web_address_credential_events answers has_credential_events from the
handler, action and event-disposition tables. web_address_seeds returns,
for each credential field, the action parameters its input, change and
keyboard receivers fill, walking the field and its containing nodes.
web_address_attach returns, in the order the Rust pass applies them, the
edges the visit_writes graph adds: scroll keys of windowed lists (tag 1,
region), then the shown properties and select options of each control
and the href of each link under its navigate owner or every live
navigation handler (tag 0, binding). The graph owner turns each request
into an expression value and an edge.

The plan arrives as web's shared view (../shared/plan_view.lsrk), and
every walk, lookup, literal and parameter goes through its functions.
The callers supply what other owners compute: each event's lowered
disposition (events), the windowed-scroll bit of a node (list_window),
each region's baked arm ordinal (Plan::baked_arms) and component flag
(the plan crate), and the route inputs the release presents as presses.
K finds the keyed region of a windowed list itself
(web_view_first_region). The linked adapter (oracle/adapter/
address_payloads.rs) does only that conversion, then turns each request
into a graph edge.
