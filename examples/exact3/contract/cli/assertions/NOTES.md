# Integration notes

## For the lead

The [combined probe](repro/probe.py) found conflicting plan records
when the lower and value providers share a K program. The lower
provider in `vendor/contract/lower/consumer/lower_ops.lsrk` declares
PlanLabel and PlanArg locally. The plan provider in
`vendor/plan/shared/records.lsrk` declares them publicly. Both
providers work in isolation. Please make the lowerer import the plan
declarations or give its private records distinct names. The wrapper
probe reaches phase 13 and requires a real builder to publish the
plan. The preset and route selector provide a request and ordinals.
The host compiler currently supplies a whole lowered plan, with no
separate leases for those callbacks.

The three vnext providers now cover source coordinates, file names,
providedBy, injectedBy and injector traversal. The syntax producer
still lends strings. We now build the two indexes once per query.
To reuse the syntax owner's interned keys, expose component IDs and separate
ordered provide/inject name ID slices per component, plus a shared
query-name lookup in that same ID space. We still need the parsed
file, checked types, expression and caller walks and JSON output
for the rest of the query. The checker and VM must also consume
the shared plan for assertion execution.

The assertions group now imports shared/scenario.lsrk and
shared/scenario_scope.lsrk. The six query tags are sufficient.
CliScenarioCell.allowed is bool, so the compiler rejects a direct
exported slice with LSR1003. See repro/rows/allowed.lsrk. To persist
the arenas between borrowed evaluator calls without rebuilding them,
please provide an ABI-safe read/write bridge for the cells, including
the allowed bit and staged value, or a numeric allowed field.
For now K stores the phase, cursor and value selections in a word loan
between calls. The VM still needs the actual typed plan, executable
steps, trap conversion and Value::conforms. The checked one-use
wrapper provider is still missing.
The shared context suffices for the two path aliases. To remove the
remaining Rust context conversion, the source loader needs to accept
CliCompileCx and its CliOverlay store directly for load_partial_in
and read_all_in and return the parsed file, types and source leases.
The shared source table resolves diagnostics. It does not publish
ASTs or a typed partial graph. For PureAssertScope the shared query
and memo operations suffice. Execution still requires a K plan and
evaluator supporting nested requests and typed results.

Both route entries in SEAMS.tsv are adopted. There is no missing
owner or slug operation. The route consumer uses the same shared
scope and memo via vnext.
Its missing provider is an executable plan for the selected attributes
with the checked types, VM traps and final route table checks.
Please expose a plan lease from checked route attributes, an evaluator
returning typed list values or trap details, and a table checker that
accepts those K slug leases and returns the first public diagnostic. The
published diagnostics suffice for all three consumers.

The exported functions here are
scalar queries, synchronous writers and request cursors over borrowed
evaluator and syntax data. They can run independently. The whole-plan passes in PLAN.md still
need their checked-file and plan producers. Treat cli_eval_scenarios as
one turn admission, cli_eval_asserts as one evaluated operand pair and
cli_eval_route_pages as one path completion. None accepts a CliStoreRow
root yet. No shared kind number has been added or repurposed.

Stage the shared schema once, then use the dependency list in
[oracle/join.py](oracle/join.py). It selects private declarations from
unchanged vendored files, normalizes indentation and lifts imports.
The local order is segment, location store and URL, route_pages, lower bytes and selector, num,
core_eval declarations, vnext, assert_scenarios, previews, why, snapshots,
page_errors, page_pass, assert_flow, turns, matches, payloads, links and
leases, seams and provenance_pass. Stage the base 007 files and payload_rows.lsrk as
siblings. Use stage_shared for shared.lsrk, scenario, scenario_scope,
diagnostics, pure_scope, pure_cache, source_table, context, provenance,
injectors, providers and paths/workspace_policy. The latter imports
the base text provider.
In an aggregate join use
one copy of each dependency declaration and keep the shared CeWriter
helpers in the same module. All group-owned definitions use cli_, CLI_
or test_cli_. Base, location, lower, number and evaluator symbols retain their
upstream names. The group checks build independently of the Rust tree
until the differential harvest.

The adapter uses the lead's scratch-copy helper and compiler wrapper.
It bypasses only the bodies listed in the [README](README.md). Do not
count this as a full replacement for any of the three source modules.
The ten tests in static_data_pages.rs include syntax-only work and
other driver paths outside this group. Their green native results do
not establish full K replay.

## Borrow and publication rules

A new cli_pages_step pass calls cli_page_begin once and keeps its store
across literal routes, redirects and evaluated segments in that order.
The inner path query returns 18 on short storage. The outer cursor returns
250 to grow and retry the completion. Slot actions retain both the
old and pending payloads until the final resume. A failed operation
does not publish the pending roots. A writer's result is usable only on
nonnegative length. A trap invalidates the attempt. The caller releases
the borrowed inputs after synchronous completion and clears scratch
before reusing it for an unrelated pass.

## Request cursors

Use `op=0` for initialization. Lend the same initialized control words
on each completion with its matching operation number. The numeric
requests below are local to the cursor. They never cross the shared
filesystem ABI. A caller must consume a terminal result before reusing
the control words. Status 254 rejects a malformed completion and 250
requests more backing space. Status 100 signals success and 101 signals
refusal or partial results. The route pass uses 102 for no plan.

| Entry | Control words | Outstanding requests |
|---|---:|---|
| cli_pages_step | 16 + route count | 1 lower, 2 literal, 3 redirect, 4 evaluate, 5 route row, 6 enum row, 7 list element, 8 materialize table row, 9 check table, 10 diagnostic |
| cli_assert_step | 6 | 1 lower, 2 left value, 3 right value, 4 emit error |
| cli_why_step | 4 | 1 read, 2 root, 3 canonicalize, 4 canonical overlay, 5 raw overlay, 6 partial load, 7 normalize, 8 check and match, 9 read units, 10 partial parse, 11 normalize, 12 match |
| cli_turn_step | 8 | 1 statement, 2 requirement, 3 argument, 4 invoke, 5 left value, 6 right value |

The scenario step cursor and the nested write transaction use separate
loans. Reuse an argument or expectation value only for the current
statement. Keep lowered page values alive through table checking.
After the table check, publish the Rust map only on 100. Rust still
owns the providers described in README.md, including the actual file
calls. The early-return checks target the generated bindings in the
linked oracle. They do not measure coverage of individual Cargo tests.

## Selection and query inputs

The lower selector reads rows of four u32 words giving route ordinal,
name offset, byte length and external-call bit. The returned ordinals
index attribute loans including the original spans. An empty selection
ends the pass. On a nonempty selection Rust still compiles the plan and
checks the item count before the K page cursor runs.

`cli_why_select` accepts mode 0 for bare names, 1 for a member with
optional owner and 2 for an API with optional endpoint. The adapter
passes names separately without building the dotted string.
`cli_why_refs` takes tagged AST events, a scratch u32 index and a byte
destination. Each event has one tag byte, a little-endian u32 length
and a UTF-8 name. Tag 0 is ignored, 1 denotes an identifier and 2 a
call. The output consists of sorted unique length-prefixed names.
The adapter supplies the walk and decodes those names into the caller's
Rust collection.

## Payload storage

Stage `payload_rows.lsrk` beside the join. Import its one numeric
`CliPayload` declaration. The first row holds the byte cursor. Other
rows contain a byte offset and length indexed by handle plus one. The
length of an absent value is zero. Unit occupies one byte. Initialized
slot rows can therefore share one Unit before any initializer runs.
The caller lends storage to K, can grow it on status 2 and can discard
the candidate on error. K validates and stores the original prefix
encoding including all number bits.

A scenario has a single payload bank for both the slot and derive
arenas. For n total entries, handles below n address committed bytes
and the next n hold pending writes. The shared cell lifecycle runs
inside `cli_machine`. Each plan triple supplies name, owner and code
IDs. The persistent loan uses four header words and three words per
cell. Its first two words are phase and next derive. The remaining
words supply a selection for `cli_payload_snapshot` and the committed
handles. Lend room for the used bytes plus one byte per slot, since
Unit slots can initially share a single byte. Selection and compaction
run only after publish. The borrowed `slot` API has one temporary
result, replaced on each call.

| Machine operation | Effect |
|---|---|
| 0 | Initialize both cell arenas |
| 1 through 6 | Dispatch slot, derive, executable, cut, parameter and store, respectively |
| 7 | Begin an action with allowed write IDs |
| 8 | Accept or reject VM and type results, and begin recomputation |
| 9 and 10 | Request and complete the next executable derive |
| 11 | Publish committed handles and the compaction selection |
| 12 and 13 | Find ownerless slots and derives |
| 14 | Lend a staged value to the type checker |

The constant scope uses a separate memo loan per invocation. Its
first three words are plan lease, cache lease and entry count. K
restores the sparse index/value pairs into an arena of CliPureMemo.
A miss requests a code lease. A failed evaluation publishes nothing.
The adapter gives each constant slot its own fresh memo. Derive calls
share the caller's memo.

The diagnostic publisher lends each batch a fresh suffix. The six
result words select pass, ID, message, span, file and related list.
Scenario and assertion IDs index the public strings. Page IDs borrow
the NUL-delimited K output of cli_pages_diagnostic. Message and span
leases live until conversion. The context holds both path aliases in
one overlay, with canonical lookup before authored fallback. Source
resolution replaces a prior primary path and preserves explicit
related paths.

## Provenance indexes

`cli_link_index` takes the projected, concatenated provider or injector
keys and their exclusive byte ends. It sorts row IDs by UTF-8 bytes
and then declaration ordinal. `cli_link_query` binary searches for the
first and past-last match. Its first ordinal identifies the spelling.
The adapter passes those ordinals and cumulative declaration counts
per component to `cli_component_links`. K drains each provider cursor
in mode 0 or validates each injector chain in mode 1. Mode 2 can walk
the injector links directly. Each result contains one component ID per
declaration. The two tables are immutable after construction. A later
lookup borrows the exact range returned by `cli_link_query`. Repeated
names retain source order and an absent key has an empty range.
Both injectedBy and blast propagation use the same injector table.
A false result invalidates the destination.

`cli_span_label` borrows the app root, concatenated source paths and
exclusive byte ends. The five result words give source index, line,
column, end column and rendered byte count. Only the absent index
(u32::MAX) suppresses the file field. The root itself has a present
empty name. K resolves relative names and replaces invalid UTF-8.
The adapter copies the fields to the public JSON object.
The Rust `PureAssertScope` bridge also uses the shared payload rows for
the values addressed by the K derive index.

## Evaluated page lists

The owner table is the K store passed to `cli_pages_step`. The
`cli_page_claim` chain checks the complete folded URL and returns
the original owner's row in word 3 on collision. The adapter borrows
that row's spelling for `cli_pages_diagnostic`. It keeps no owner map.

The route evaluator converts each VM result to the common K value
encoding. `cli_page_list` distinguishes malformed values, non-lists
and list counts. It indexes only top-level UTF-8 slugs. A zero range
means a non-string. Empty strings have nonzero starts and length zero.
The existing page cursor charges list counts before examining elements.
`cli_page_lease` resolves a validated row during publication. The table
checker borrows the resulting owned strings. Only its successful reply
permits conversion to the public BTreeMap. The refreshed lowerer copy
has an identical joined selector.
