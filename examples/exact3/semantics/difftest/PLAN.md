# Contract difftest implementation plan

The pinned crate contains 41 files and 16,113 physical Rust lines.
[GROUPS.tsv](GROUPS.tsv) assigns each path exactly once. A group has one
writer and its own directory, coverage, research, evidence and oracle.
The lead maintains the root files and lead/ implementation. The root
coverage.csv lists the lead's five paths only, following the coordination
rule R6. Combine coverage by Rust path at integration. Do not copy rows
between writers. A ready group can start with captured inputs and the
interfaces here. Needs lists prerequisites for integration. Open groups
are for coordinator assignment. The lead implementation is closed to
further assignment. Its evidence stops at rung 2. [aggregate.csv](aggregate.csv)
is the handoff snapshot of all 41 files and should be regenerated when
integrating group results. Only coverage.csv files are input ledgers.

## Frozen declarations

[shared.lsrk](shared.lsrk) is the single source of the 42 shared layouts,
including every tagged union across groups. Its SHA-256 is
`39321ca65f332809e260b9490e25610f7914e8adb316e49e75c6449ccec360c5`.
Only the lead changes this contract. No functions in this file. Stage it
unchanged beside the consumer in scratch. Use direct named imports at
both ends of a native call that shares a flat public record on 2f0700f0.
Every field is a fixed-width integer. Keep checked constructors, private
state and specialized scratch inside the implementing group. Use dt_ for
functions, Dt for types, DT_ for constants and test_dt_ for tests.
Use the group name after the prefix for private helpers.

Use scalar and slice exports at the ABI. A K function may use a directly
imported flat record internally. Join sources in scratch when private
constructors or helpers, arenas, owners, nested types or private sums
cross files. In particular join the generator's recursive work stack and
emitters, the oracle and runner session, settle and script expansion, and
the comparison and shrink controllers within their respective groups.
Put shared declarations once before bodies if joining instead of importing.
Stage provider dependencies before consumers in table order, with tests
last. Use separate foreign libraries for incompatible module graphs.
Never edit a vendor layout to make it fit. The common schema requires
no source generation from Rust.

## Data and calls

A session owns byte storage, a span table, ordered u32 edges and typed
row tables. IDs and indices are zero-based u32. Reserve 0xffffffff for
absent IDs. Text IDs address DtSpan in validated UTF-8 bytes. Path or
binary spans retain raw bytes. List IDs address DtSpan in edges. A pair
or tuple is a list in field order. An empty present list or string has
a valid span. Maps and sets publish in Rust iteration order, including
sorted keys for BTreeMap and BTreeSet. Floating payloads are raw bits.
Flags are 0 or 1. Sums use the listed tag, with unused IDs absent and
other unused scalars zero. A typed external ID is scoped to the pinned
plan, syntax tree or session that produced it. Never retain a loan across
a suspension. Containing rows own the holds on external objects.

A general operation takes its input IDs, immutable stores, disjoint edit
loans for its output stores and a result. For a packed ABI use one u64
cell per declared field in order, small fields zero-extended. DtResult
is status (0 success, 1 request, 2 refused, 3 short storage, 4 canceled),
value (row, error or request ID), progress and remaining (u64). A short
store means retry with new backing, preserving only published entries.
Reserve before publication. Charge attempts where Rust consumes them.
Return completed prefix and balance on ordinary refusal. A trap discards
the unpublished job with unknown charge. A retry begins at the last
published version. Pure queries can return a scalar or a byte span
packed start high and length low in u64, all ones for missing.

For an effect the K job publishes exactly one DtRequest and suspends.
Require the same session, generation and sequence in DtCompletion.
Operation 1 grows backing, 2 through 20 follow the filesystem protocol,
21 reads an environment variable, 22 runs argv in a directory, 23 reads
a clock, 24 gets thread/process identity and 25 emits bytes. The payload
names an immutable argument tuple or returned bytes and status details.
The shim holds only OS resources and executes the requested operation.
K chooses paths, encoding, flags, retries, command line, scheduling and
cleanup. Keep the first error while draining handles and staging files
on failure or cancellation. Preserve already visible renames. Discard
stale completions and reopen from visible state after a crash. See
[delivery](../../delivery/README.md) and [filesystem](../../filesystem/README.md).

## Writers in dependency order

The [interface](README.md) gives the full public names. Inputs below are
loans unless the operation explicitly takes a hold.

| Group | Lines | K interface, state, publication and release |
|---|---:|---|
| lead | 754 | dt_rng_new(seed) and dt_rng_next_u64, below, chance, pick, range, weighted take one editable u64 stream. The calling case drops it. dt_state_value(plan projection, lines, path) returns a span. dt_mirror_apply, test_id, preorder own node, text, ID and child updates in runner storage until runner drop. dt_census_observe(lines) accumulates classes, unique names, steps and ordered findings for the verification job. Caller retires them after reporting. The lead supplies dt_refusal_class and step boundary scanning for reuse by compare. |
| generate | 2,969 | dt_gen_case(seed, size) owns one stream, type, scope, read and write tables, targets, source and events. Restart from seed for a send-twice rewrite. Publish one DtCase and drop scratch. dt_gen_input(edit stream) publishes a string for walks. |
| driver | 2,580 | dt_oracle_for_case(plan, case) creates a store, facts and an ordered transcript shared across handles, including failed boot. dt_driver_new, step, controls and dt_observe_run own session, held input, mirror, queues, journal, clocks, requests and trace. Publish each observation and retain the oracle until the last consumer drops it. Use DtEvent directly to avoid a scripts dependency. |
| scripts | 1,000 | dt_script_test_case(source, test, plan) and dt_settle_expand(edit scripted, plan) own launch cache, delivery cursor, bounds, spans and generated events. Publish the exact delivered prefix, including a failed wait's landing. Drop driver and clocks after expansion. Start with labels, Lean terms and directives. |
| properties | 1,517 | dt_property_evaluate(declarations, lines) yields DtReport. dt_predicates and dt_predicate_holds preserve failure identity. dt_suggestions_observe and dt_suggestions_blocks own sets of observed values and frames through precision reporting. Drop scratch per script, totals at verification end. Start from canonical lines. |
| semantics | 1,746 | dt_leanrun_module(cases), memo, run and run_module own digest, miss ordering, staging and batch parsing. Publish whole entries by rename. Retire temps on failure. dt_arith_run and dt_types_run own operand and mutation jobs until output or failure. Start with module and cache work. |
| compare | 1,702 | dt_compile, dt_prepare, dt_check and dt_expectations_on own complete plan and pair leases, corpus sidecars, first differing line and batch order. dt_shrink_divergence and dt_shrink_runner retain the best candidate and release rejected ones. dt_gate_run owns digest and recording. Drop batches after result transfer. |
| validation | 1,221 | dt_lowering_run and dt_expansion_check consume case IDs and batch size, own emission tables, report counts, projections and reproductions. Preserve case order and drop comparison loans after copying outcomes. |
| verification | 1,665 | dt_walk_generate(plan, prefix, seed, steps), dt_verify_run(file, options), dt_receipt_print own adaptive input counts, locations, evidence, candidates and receipt denominators. Release walks after confirmation and all holds after receipt publication. |
| commands | 959 | dt_quick_run(args) selects paths and seeds. dt_main(args) owns parsed options, job queue, output ordering, reproduction requests and exit status. End the session after cleanup and output. |

The compare writer owns lib.rs, including wiring the shared classifier,
and credits that file only once. Use lifted functions for seed_of, compile
and clone_case before their callers when joining. Break callback cycles
with explicit candidate/response pairs. No Rust callback decides a K
predicate. Scripts and properties can replay captured observations before
driver integration. Leave recorded tests unchanged. The brief counts
zero normal dependents. Use the dev-dependency in exact-core-difftest
for integrated evidence. Its operator fixtures directly call rng::Rng.
