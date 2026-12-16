# Contract difftest integration

All ten groups have code. The lead took each remaining row individually
and kept the published assignments and dependency order. A state of
`lead` means the group remains blocked with partial ownership. See
[the report](REPORT.md) for blockers and [the ledger](aggregate.csv)
for each remaining Rust responsibility.

[The plan](PLAN.md) and [shared declarations](shared.lsrk) remain frozen.
The round trip exercises 42 record types and 194 fields on four builds.
Group sources are joined in GROUPS.tsv order. Each group can declare
an explicit `order` and additional sibling `imports`. The root stages
the provider type files, the base snapshot and the Exact Num
helpers used for observation formatting. All copies are checked against
the integration tree.

Run `./check.sh build` to check the joined production code on native and
wasm32. It runs no tests. Use `./check.sh joined` to include record
and shared module probes, or `./check.sh` for the full comparisons.
The new mode uses the same group order. No group interface changed.

## Calls across groups

* Generator and walk consume the K RNG. The final public stream check
  still exercises weighted selection through the original public API.
* Driver renders typed values. Scripts and properties use captured and
  live traces. Rust retains the live session and delivery loop.
* Compare provides the scheduler, projections, ordered path indices,
  corpus, companion, shrink and gate logic. Validation reuses line
  splitting. Verification reuses path ordering.
* Commands dispatches to the original jobs with those adapters active.
  The scratch binary and library share the generated interface. The
  gate still fingerprints the original source directory.
* Preserve the Caltrain assertion and all opt-in checks. Do not refresh
  the recording to address an integration failure.

## Update 7

The navigation implementation now uses the read tracker and RNG.
The generator still requests expressions and literals from adjacent
modules. The default and opt-in suites must agree with stock Rust on
every named outcome. The raw failures remain blockers for rung 3.
Use [the report](REPORT.md) to distinguish the two results.

## Update 6 handoff

[SEAMS.tsv](SEAMS.tsv) records the initial partial rows. Lines are
physical lengths at the Rust pin. They overlap and never sum to crate
coverage. Published means tested across a K module boundary. Adopted
means at least one production adapter now uses the K implementation.
[Exports](EXPORTS.md) fixes the API. [Needs](NEEDS.md) lists foreign
owners. The row lists below give paths relative to `semantics/difftest/src`.
Each import removes only the named dependency. The Update 6 rules
for borrowing arenas, passing nested records and calling named operations
apply to the new modules. The assembly notes in PLAN.md reflect the
import checks repeated with compiler 3214567e. Stage
`shared.lsrk` alongside the modules and import its v1 records directly.
Map keys described as ranks must follow Rust byte order. Inserting a
new map key can shift ranks, so look up the key again after an insertion.

### generate

Navigation uses `generate/nav.lsrk` for the table, declarations,
verb, argument jobs and statement rendering. The `gen/nav.rs` entries
below record the initial dependency inventory. Its K job uses opaque
external argument slots and requires no Rust navigation state.

For `gen/reads.rs`, `gen/mod.rs`, `gen/action.rs`, `gen/root.rs`,
`gen/expr.rs` and `gen/view.rs`, replace `Gen.reads` with nested
`DtStrings` via `shared/strings.lsrk`. Use `dt_gen_names` and
`dt_gen_note` from the generator to publish definitions. Use
`dt_gen_stale`, `dt_gen_wrote`, `dt_gen_join`, `dt_gen_readable` and
`dt_gen_lets` for the remaining operations on paths and bindings. The read
row is complete. Its callers still own other generator work.

Import `shared/strings.lsrk` for `gen/action.rs`, `gen/expr.rs`, `gen/mod.rs`, `gen/reads.rs`, `gen/root.rs`, `gen/ty.rs`, `gen/view.rs`. Use include for slots and snapshots, find for stale roots, next for branch unions, push and close for per-name read lists. The reads row now uses these calls via generate/imports. The other rows can migrate send lists, literals, parameters and target IDs. The short operation names here have the `dt_strings_` prefix.
* For `gen/mod.rs`, replace `script::Case` with `DtCase` via `shared/cases.lsrk`. Use `dt_case_` with add, find, events, variant. Retain the original seed on stored variants, keep the event list editable and refuse a second prerender.
* For `gen/mod.rs`, replace `script::Event` with `DtEvent` via `shared/cases.lsrk`. Use `dt_event_row_` with add, find, set. Select Tap, Type, Clock, TestClock, Land or InputLand in Rust order. Keep clock bits unchanged.
* For `gen/action.rs`, `gen/expr.rs`, `gen/mod.rs`, `gen/nav.rs`, `gen/reads.rs`, `gen/root.rs`, `gen/ty.rs`, `gen/view.rs`, replace `gen::Size` with `DtSize` via `shared/generator.lsrk`. Use `dt_size_row_` with add, find, set, default. Store the five generator bounds and scheduling flag. Use the original defaults.
* For `gen/action.rs`, `gen/expr.rs`, `gen/mod.rs`, `gen/nav.rs`, `gen/reads.rs`, `gen/root.rs`, `gen/ty.rs`, `gen/view.rs`, replace `gen::Gen` with `DtGenState` via `shared/generator.lsrk`. Use `dt_gen_row_` with add, find, set. Hold separate normal and persistence RNG streams, declaration tables and branch state by handle.
* For `gen/action.rs`, `gen/expr.rs`, `gen/mod.rs`, `gen/nav.rs`, `gen/root.rs`, `gen/ty.rs`, `gen/view.rs`, replace `gen::Ty` with `DtGenTy` via `shared/generator.lsrk`. Use `dt_gen_ty_` with add, find, set, persistable, needs_list. Represent Num, Str, Bool, Opt, List and Rec. Child names an earlier type or a shape index.
* For `gen/action.rs`, `gen/expr.rs`, `gen/mod.rs`, `gen/nav.rs`, `gen/root.rs`, `gen/view.rs`, replace `gen::Env` with `DtGenEnv` via `shared/generator.lsrk`. Use `dt_gen_env_` with add, find, set. Store a scoped variable list, clock permission and count of callable functions.
* For `gen/mod.rs`, replace `walk::Inputs` with `DtWalkInputs` via `shared/walk_rows.lsrk`. Use `dt_walk_inputs_` with add, find, set. Keep authored test inputs distinct from source literals.
* For `gen/expr.rs`, `gen/mod.rs`, `gen/root.rs`, `gen/view.rs`, replace `gen::FnSig` with `DtGenFn` via `shared/generator.lsrk`. Use `dt_gen_fn_` with add, find, set. Resolve function parameter type lists and result types by interned name.
* For `gen/expr.rs`, `gen/mod.rs`, `gen/ty.rs`, replace `gen::Shape` with `DtGenShape` via `shared/generator.lsrk`. Use `dt_gen_shape_` with add, find, set. Resolve the ordered field list of a declared shape.
* For `gen/action.rs`, `gen/mod.rs`, `gen/root.rs`, `gen/view.rs`, replace `gen::ActionSig` with `DtGenAction` via `shared/generator.lsrk`. Use `dt_gen_action_` with add, find, set. Resolve names to ordered typed argument lists.
* For `gen/mod.rs`, `gen/root.rs`, `gen/view.rs`, replace `gen::Root` with `DtGenRoot` via `shared/generator.lsrk`. Use `dt_gen_root_` with add, find, set. Keep each scope distinct when composing state, resource and view declarations.
* For `gen/mod.rs`, `gen/root.rs`, `gen/view.rs`, replace `gen::Targets` with `DtGenTargets` via `shared/generator.lsrk`. Use `dt_gen_targets_` with add, find, set. Separate press, input and inert IDs and the timer flag.
* For `gen/action.rs`, `gen/root.rs`, `gen/view.rs`, replace `gen::Writes` with `DtGenWrites` via `shared/generator.lsrk`. Use `dt_gen_writes_` with add, find, set. Borrow a slot list with independent send and navigation permissions.
* For `gen/action.rs`, `gen/mod.rs`, `gen/root.rs`, replace `Gen.sends` with `DtGenSends` via `shared/generator.lsrk`. Use `dt_gen_sends_` with add, find, set. Retain each action’s ordered mutation list by declaration index.
* For `gen/action.rs`, `gen/mod.rs`, `gen/root.rs`, replace `Gen.writes` with `DtGenWriteSet` via `shared/generator.lsrk`. Use `dt_gen_write_set_` with put, find. Map action names to their ordered write lists by name rank.
* For `gen/action.rs`, `gen/mod.rs`, `gen/root.rs`, replace `gen::Mutation` with `DtGenMutation` via `shared/generator.lsrk`. Use `dt_gen_mutation_` with add, find, set. Keep the slot, source name, argument types and queue permission.
* For `gen/mod.rs`, `gen/view.rs`, replace `gen::Child` with `DtGenChild` via `shared/generator.lsrk`. Use `dt_gen_child_` with add, find, set. Retain ordered props, optional callback signature, initializer names and control suffixes.
* For `gen/expr.rs`, replace `gen::expr.item` with `DtListItem` via `shared/visitors.lsrk`. Use `dt_list_item_` with next. Choose leaf or recursive expression requests, carry the environment and pin every element after the first.
* For `gen/view.rs`, replace `gen::Ctx` with `DtGenContext` via `shared/generator.lsrk`. Use `dt_gen_context_` with add, find, set. Keep all four view scopes, including the more restricted head scope and enclosing indices.

### driver

Import `shared/strings.lsrk` for `observe.rs`, `oracle.rs`. Use push and next for ordered observations, trace lines, source lists and transcript labels. Keep repeated outputs. The short operation names here have the `dt_strings_` prefix.
* For `oracle.rs`, replace `script::Case` with `DtCase` via `shared/cases.lsrk`. Use `dt_case_` with add, find, events, variant. Retain the original seed on stored variants, keep the event list editable and refuse a second prerender.
* For `observe.rs`, `oracle.rs`, replace `oracle::Oracle` with `DtOracle` via `shared/oracles.lsrk`. Use `dt_oracle_row_` with add, find, set, bind. Attach a case to an oracle, preserving shared fact and transcript handles.
* For `observe.rs`, replace `script::Event` with `DtEvent` via `shared/cases.lsrk`. Use `dt_event_row_` with add, find, set. Select Tap, Type, Clock, TestClock, Land or InputLand in Rust order. Keep clock bits unchanged.
* For `observe.rs`, replace `observe::Driver` with `DtDriver` via `shared/runner.lsrk`. Use `dt_driver_row_` with add, find, set. Keep plan, optional live runner, oracle and current step together.
* For `observe.rs`, replace `observe::Control` with `DtControl` via `shared/runner.lsrk`. Use `dt_live_control_` with add, find, set. Index currently rendered controls by test ID. Keep press and change labels separate.
* For `observe.rs`, `oracle.rs`, replace `Oracle.stored` with `DtStoredFact` via `shared/oracles.lsrk`. Use `dt_stored_fact_` with add, find, set. Keep persisted names and their typed values in plan order.
* For `observe.rs`, `oracle.rs`, replace `Oracle.transcript` with `DtTranscriptEntry` via `shared/oracles.lsrk`. Use `dt_transcript_` with add, find, set. Append calls without coalescing repeated source names. Find subsequent calls by offset.
* For `observe.rs`, `oracle.rs`, replace `oracle::Call` with `DtCall` via `shared/oracles.lsrk`. Use `dt_oracle_call_` with add, find, set. Point to the ordered typed argument list and a single typed answer.
* For `observe.rs`, replace `CoreRunner.persisted` with `DtPersistedSlot` via `shared/runner.lsrk`. Use `dt_persisted_slot_` with put, find. Store a slot byte list keyed by the name rank, replacing existing slots even at capacity.
* For `observe.rs`, replace `CoreRunner.trace_commits` with `DtCommitTrace` via `shared/visitors.lsrk`. Use `dt_trace_` with start, emit, finish. Open a trace for one apply, append in commit order and close before the next dispatch.
* For `observe.rs`, replace `observe::CoreRunner` with `DtCoreRunner` via `shared/runner.lsrk`. Use `dt_core_runner_` with add, find, set. Track each linked session, host queues, persisted map, held input and optional trace.
* For `observe.rs`, replace `observe::DeliveryError` with `DtDeliveryError` via `shared/runner.lsrk`. Use `dt_delivery_error_` with add, find, set. Distinguish a runner error from HeldInputLimit.
* For `observe.rs`, replace `observe::HeldInput` with `DtHeldInput` via `shared/runner.lsrk`. Use `dt_held_input_` with add, find, set. Retain the target generation, optional value, clock bits and remaining fire budget across calls.
* For `observe.rs`, replace `observe::ObserveError` with `DtObserveError` via `shared/runner.lsrk`. Use `dt_observe_error_` with add, find, set. Keep the 16 observation error variants and their original payload order.
* For `observe.rs`, replace `observe::Stepped` with `DtStepped` via `shared/runner.lsrk`. Use `dt_stepped_row_` with add, find, set. Retain receipt count, optional error and pending-apply flag.
* For `oracle.rs`, replace `Oracle.facts` with `DtHostFact` via `shared/oracles.lsrk`. Use `dt_host_fact_` with add, find, set. Keep ordered source names and typed boot answers separate from stored values.
* For `oracle.rs`, replace `Oracle.signatures` with `DtSignature` via `shared/oracles.lsrk`. Use `dt_oracle_signature_` with add, find, set. Resolve an ordered source signature to parameter and result types by name.

### scripts

`script.rs` now uses the Contract writer for Lean literals.
The root adapter replaces `contract::lean::string` with `cli_string` from
`vendor/contract/cli/proof/literal.lsrk`.

Import `shared/strings.lsrk` for `script.rs`, `settle.rs`. Use push and next for expectation lists, settlement observations and expanded steps. Use find for state membership. The short operation names here have the `dt_strings_` prefix.
* For `script.rs`, `settle.rs`, replace `script::Case` with `DtCase` via `shared/cases.lsrk`. Use `dt_case_` with add, find, events, variant. Retain the original seed on stored variants, keep the event list editable and refuse a second prerender.
* For `script.rs`, `settle.rs`, replace `oracle::Oracle` with `DtOracle` via `shared/oracles.lsrk`. Use `dt_oracle_row_` with add, find, set, bind. Attach a case to an oracle, preserving shared fact and transcript handles.
* For `script.rs`, `settle.rs`, replace `script::Event` with `DtEvent` via `shared/cases.lsrk`. Use `dt_event_row_` with add, find, set. Select Tap, Type, Clock, TestClock, Land or InputLand in Rust order. Keep clock bits unchanged.
* For `script.rs`, replace `gen::Size` with `DtSize` via `shared/generator.lsrk`. Use `dt_size_row_` with add, find, set, default. Store the five generator bounds and scheduling flag. Use the original defaults.
* For `script.rs`, `settle.rs`, replace `script::Scripted` with `DtScripted` via `shared/cases.lsrk`. Use `dt_scripted_row_` with add, find, set. Associate one program with interleaved authored items and delivery progress.
* For `script.rs`, `settle.rs`, replace `script::Delivery` with `DtDelivery` via `shared/cases.lsrk`. Use `dt_delivery_row_` with add, find, set. Retain stop location, ordered event spans, clock counts and expansion state.
* For `settle.rs`, replace `observe::Driver` with `DtDriver` via `shared/runner.lsrk`. Use `dt_driver_row_` with add, find, set. Keep plan, optional live runner, oracle and current step together.
* For `script.rs`, replace `walk::Inputs` with `DtWalkInputs` via `shared/walk_rows.lsrk`. Use `dt_walk_inputs_` with add, find, set. Keep authored test inputs distinct from source literals.
* For `script.rs`, `settle.rs`, replace `script::Item` with `DtItem` via `shared/cases.lsrk`. Use `dt_script_item_` with add, find, set. Preserve Event, Expect, Observe, Settle and Until, including the literal and full wait bound.
* For `script.rs`, `settle.rs`, replace `script::Expect` with `DtExpect` via `shared/cases.lsrk`. Use `dt_expect_row_` with add, find, set. Select State, Text or Tree with the operator and ordered value list.
* For `settle.rs`, replace `settle::MutationClock` with `DtMutationClock` via `shared/walk_rows.lsrk`. Use `dt_clock_row_` with add, find, set. Resume the device clock at the last request count using the full counter width.
* For `launch.rs`, replace `launch::Cache` with `DtLaunchEntry` via `shared/oracles.lsrk`. Use `dt_launch_entry_` with put, find. Cache both launch handles and error strings by ranked epoch and zone.

### properties

Import `shared/strings.lsrk` for `property.rs`, `suggest.rs`, `finding.rs`. Use push and next for printed lines, captured triples and previous observations. Use include for writers where only membership matters. A lexical set still needs ordering. The short operation names here have the `dt_strings_` prefix.
* For `finding.rs`, replace `script::Case` with `DtCase` via `shared/cases.lsrk`. Use `dt_case_` with add, find, events, variant. Retain the original seed on stored variants, keep the event list editable and refuse a second prerender.
* For `finding.rs`, replace `oracle::Oracle` with `DtOracle` via `shared/oracles.lsrk`. Use `dt_oracle_row_` with add, find, set, bind. Attach a case to an oracle, preserving shared fact and transcript handles.
* For `property.rs`, `suggest.rs`, replace `BTreeSet<String>` with `DtStrings` via `shared/ordered.lsrk`. Use `dt_set_` with insert, rank. Insert unique byte strings in lexical order and return the rank. Import DtStrings from strings.lsrk.
* For `finding.rs`, replace `Oracle.stored` with `DtStoredFact` via `shared/oracles.lsrk`. Use `dt_stored_fact_` with add, find, set. Keep persisted names and their typed values in plan order.
* For `property.rs`, `finding.rs`, replace `property::Report` with `DtReport` via `shared/property_rows.lsrk`. Use `dt_property_report_` with add, find, set. Group the per-property counters, failures and judged map.
* For `property.rs`, replace `property::Count` with `DtCount` via `shared/property_rows.lsrk`. Use `dt_property_count_` with add, find, set. Retain checked, counted and false totals independently at full width.
* For `suggest.rs`, replace `suggest::Precision` with `DtPrecision` via `shared/property_rows.lsrk`. Use `dt_suggest_precision_` with add, find, set. Retain drop counts and details together with counters and original time bits.
* For `property.rs`, replace `Report.judged` with `DtJudgment` via `shared/property_rows.lsrk`. Use `dt_judged_` with put, find. Insert or replace a property, line and step result in tuple order.
* For `property.rs`, replace `property::Failure` with `DtFailure` via `shared/property_rows.lsrk`. Use `dt_property_failure_` with add, find, set. Retain the failing step, observed text and optional prior text.
* For `suggest.rs`, replace `suggest::Suggestions` with `DtSuggestions` via `shared/property_rows.lsrk`. Use `dt_suggestions_` with add, find, set. Retain independent value and writer maps with script and step counts.
* For `property.rs`, `suggest.rs`, replace `property::Step` with `DtPropertyStep` via `shared/property_rows.lsrk`. Use `dt_property_step_` with add, find, set. Hold original lines, label, ran triples, configuration and omission flags.
* For `property.rs`, `suggest.rs`, replace `property::slots` with `DtSlotValue` via `shared/property_rows.lsrk`. Use `dt_slot_value_` with put, find. Keep one observation per slot name in key order.
* For `finding.rs`, replace `BTreeSet<Predicate>` with `DtPredicate` via `shared/property_rows.lsrk`. Use `dt_pred_` with insert, rank. Order by variant and tuple, placing absent actions first. Duplicate insertions return the existing rank.
* For `finding.rs`, replace `finding::Predicate` with `DtPredicate` via `shared/property_rows.lsrk`. Use `dt_finding_predicate_` with add, find, set. Distinguish property and refusal identities and retain optional action.
* For `property.rs`, replace `property::ObsVal` with `DtObservedValue` via `shared/property_rows.lsrk`. Use `dt_observed_value_` with add, find, set. Distinguish numbers, booleans, decoded strings and raw observations.
* For `suggest.rs`, replace `Precision.dropped` with `DtDropCount` via `shared/property_rows.lsrk`. Use `dt_drop_count_` with put, find. Replace the count for a ranked rule name without creating another entry.
* For `suggest.rs`, replace `Suggestions.frames` with `DtFrame` via `shared/property_rows.lsrk`. Use `dt_frame_row_` with put, find. Keep trigger counts and changed-slot sets by handler name rank.
* For `suggest.rs`, replace `Suggestions.values` with `DtSuggestionValues` via `shared/property_rows.lsrk`. Use `dt_suggest_values_` with put, find. Update observed values, writers and transition sets for a ranked slot name.

### semantics

`leanrun.rs` now uses the Contract writer for Lean literals.
The root adapter replaces `contract::lean::string` with `cli_string` from
`vendor/contract/cli/proof/literal.lsrk`.

Import `shared/strings.lsrk` for `leanrun.rs`, `arith.rs`, `types.rs`. Use push and next to preserve per-job output order in arithmetic, Lean batches and type edits. Close a framed sublist per case. The short operation names here have the `dt_strings_` prefix.
* For `leanrun.rs`, replace `oracle::Oracle` with `DtOracle` via `shared/oracles.lsrk`. Use `dt_oracle_row_` with add, find, set, bind. Attach a case to an oracle, preserving shared fact and transcript handles.
* For `types.rs`, replace `gen::Size` with `DtSize` via `shared/generator.lsrk`. Use `dt_size_row_` with add, find, set, default. Store the five generator bounds and scheduling flag. Use the original defaults.
* For `leanrun.rs`, replace `Vec<PathBuf>` with `DtPaths` via `shared/ordered.lsrk`. Use `dt_paths_` with new, push, find, next. Preserve path bytes and duplicates. Traverse a copy to retain the original list.
* For `leanrun.rs`, replace `Oracle.stored` with `DtStoredFact` via `shared/oracles.lsrk`. Use `dt_stored_fact_` with add, find, set. Keep persisted names and their typed values in plan order.
* For `leanrun.rs`, replace `leanrun::LeanCase` with `DtLeanCase` via `shared/outcomes.lsrk`. Use `dt_lean_case_row_` with add, find, set. Retain the program, oracle text and ordered event strings for each Lean job.
* For `leanrun.rs`, replace `Oracle.transcript` with `DtTranscriptEntry` via `shared/oracles.lsrk`. Use `dt_transcript_` with add, find, set. Append calls without coalescing repeated source names. Find subsequent calls by offset.
* For `leanrun.rs`, replace `oracle::Call` with `DtCall` via `shared/oracles.lsrk`. Use `dt_oracle_call_` with add, find, set. Point to the ordered typed argument list and a single typed answer.
* For `leanrun.rs`, replace `leanrun::memo` with `DtMemo` via `shared/jobs.lsrk`. Use `dt_memo_` with start, finish. Reuse cache hits, request the module only on miss or bypass, and write successful misses exactly once.
* For `leanrun.rs`, replace `Oracle.facts` with `DtHostFact` via `shared/oracles.lsrk`. Use `dt_host_fact_` with add, find, set. Keep ordered source names and typed boot answers separate from stored values.
* For `types.rs`, replace `types::Item` with `DtTypeItem` via `shared/semantic_rows.lsrk`. Use `dt_type_item_` with add, find, set. Keep mutation description, optional Rust failure and generated program together.
* For `types.rs`, replace `types::Kind` with `DtKind` via `shared/semantic_rows.lsrk`. Use `dt_type_kind_` with add, find, set. Select Literal, Field, ArgDrop, ArgAdd, ArgType, Eq or Cond in original order.
* For `types.rs`, replace `types::Role` with `DtTypeRole` via `shared/semantic_rows.lsrk`. Use `dt_type_role_` with add, find, set. Preserve Plain, Cond and HostArg contexts for the visitor.
* For `types.rs`, replace `types::walk_expr.visitor` with `DtVisitSite` via `shared/visitors.lsrk`. Use `dt_visit_site_` with step. Count eligible nodes first, then stop on the selected node without consuming later sites.
* For `arith.rs`, replace `arith::Case` with `DtArithmeticCase` via `shared/semantic_rows.lsrk`. Use `dt_arithmetic_case_` with add, find, set. Retain both operands bit for bit with natural, decimal and date parameters.
* For `leanrun.rs`, replace `leanrun::Digest` with `DtDigest` via `shared/semantic_rows.lsrk`. Use `dt_digest_row_` with add, find, set. Hold both digest lanes between calls to the existing digest operations.

### compare

Import `shared/strings.lsrk` for `lib.rs`, `property_corpus.rs`, `gate.rs`. Use push and next for corpus keys, omitted paths, runner and Lean lines, gate records and diagnostics. Close per-script lists before batching. The short operation names here have the `dt_strings_` prefix.
* For `lib.rs`, `property_corpus.rs`, `gate.rs`, replace `script::Case` with `DtCase` via `shared/cases.lsrk`. Use `dt_case_` with add, find, events, variant. Retain the original seed on stored variants, keep the event list editable and refuse a second prerender.
* For `lib.rs`, replace `oracle::Oracle` with `DtOracle` via `shared/oracles.lsrk`. Use `dt_oracle_row_` with add, find, set, bind. Attach a case to an oracle, preserving shared fact and transcript handles.
* For `lib.rs`, replace `script::Event` with `DtEvent` via `shared/cases.lsrk`. Use `dt_event_row_` with add, find, set. Select Tap, Type, Clock, TestClock, Land or InputLand in Rust order. Keep clock bits unchanged.
* For `lib.rs`, `gate.rs`, replace `Vec<PathBuf>` with `DtPaths` via `shared/ordered.lsrk`. Use `dt_paths_` with new, push, find, next. Preserve path bytes and duplicates. Traverse a copy to retain the original list.
* For `lib.rs`, `property_corpus.rs`, `gate.rs`, replace `script::Scripted` with `DtScripted` via `shared/cases.lsrk`. Use `dt_scripted_row_` with add, find, set. Associate one program with interleaved authored items and delivery progress.
* For `lib.rs`, `gate.rs`, replace `compare::Outcome` with `DtOutcome` via `shared/outcomes.lsrk`. Use `dt_outcome_row_` with add, find, set. Pair a case and verdict with optional observation lists.
* For `lib.rs`, `gate.rs`, replace `compare::Verdict` with `DtVerdict` via `shared/outcomes.lsrk`. Use `dt_verdict_row_` with add, find, set. Preserve the six comparison alternatives and separate raw and projected Lean output.
* For `lib.rs`, replace `script::Delivery` with `DtDelivery` via `shared/cases.lsrk`. Use `dt_delivery_row_` with add, find, set. Retain stop location, ordered event spans, clock counts and expansion state.
* For `lib.rs`, replace `leanrun::LeanCase` with `DtLeanCase` via `shared/outcomes.lsrk`. Use `dt_lean_case_row_` with add, find, set. Retain the program, oracle text and ordered event strings for each Lean job.
* For `lib.rs`, replace `script::Item` with `DtItem` via `shared/cases.lsrk`. Use `dt_script_item_` with add, find, set. Preserve Event, Expect, Observe, Settle and Until, including the literal and full wait bound.
* For `property_corpus.rs`, replace `property::Report` with `DtReport` via `shared/property_rows.lsrk`. Use `dt_property_report_` with add, find, set. Group the per-property counters, failures and judged map.
* For `lib.rs`, replace `shrink::seen` with `DtSeen` via `shared/visitors.lsrk`. Use `dt_seen_` with apply. Tag 0 discards observations. Tag 1 queues each observed candidate for the suggestion pass.
* For `lib.rs`, replace `script::Expect` with `DtExpect` via `shared/cases.lsrk`. Use `dt_expect_row_` with add, find, set. Select State, Text or Tree with the operator and ordered value list.
* For `lib.rs`, replace `compare::Batch` with `DtCompareBatch` via `shared/outcomes.lsrk`. Use `dt_compare_batch_` with add, find, set. Retain parallel verdict slots and the compact prepared sequence.
* For `lib.rs`, replace `compare::Prepared` with `DtPrepared` via `shared/outcomes.lsrk`. Use `dt_prepared_row_` with add, find, set. Keep runner lines beside component metadata and the associated Lean job.
* For `gate.rs`, replace `gate::record` with `DtGateRecord` via `shared/outcomes_gate.lsrk`. Use `dt_gate_record_` with add, find, set. Associate input digest, version, program order and case list. Use the existing gate functions for framing.

### validation

`expansion.rs` and `lowering.rs` now use the Contract writer for Lean literals.
The root adapter replaces `contract::lean::string` with `cli_string` from
`vendor/contract/cli/proof/literal.lsrk`.

Import `shared/strings.lsrk` for `lowering.rs`, `expansion.rs`. Use push and next for projected lines, opcode labels, categories and batch diagnostics. Keep first divergence order. The short operation names here have the `dt_strings_` prefix.
* For `lowering.rs`, `expansion.rs`, replace `script::Case` with `DtCase` via `shared/cases.lsrk`. Use `dt_case_` with add, find, events, variant. Retain the original seed on stored variants, keep the event list editable and refuse a second prerender.
* For `lowering.rs`, `expansion.rs`, replace `oracle::Oracle` with `DtOracle` via `shared/oracles.lsrk`. Use `dt_oracle_row_` with add, find, set, bind. Attach a case to an oracle, preserving shared fact and transcript handles.
* For `lowering.rs`, `expansion.rs`, replace `script::Event` with `DtEvent` via `shared/cases.lsrk`. Use `dt_event_row_` with add, find, set. Select Tap, Type, Clock, TestClock, Land or InputLand in Rust order. Keep clock bits unchanged.
* For `lowering.rs`, replace `leanrun::LeanCase` with `DtLeanCase` via `shared/outcomes.lsrk`. Use `dt_lean_case_row_` with add, find, set. Retain the program, oracle text and ordered event strings for each Lean job.
* For `lowering.rs`, replace `lowering::Entry` with `DtLowerEntry` via `shared/validation_rows.lsrk`. Use `dt_lower_entry_` with add, find, set. Pair a case with its optional ready or preparation failure handles.
* For `lowering.rs`, replace `lowering::PrepFailure` with `DtPrepFailure` via `shared/validation_rows.lsrk`. Use `dt_prep_failure_` with add, find, set. Distinguish refused input, emission failure and unsupported lowering.
* For `lowering.rs`, replace `lowering::Ready` with `DtLowerReady` via `shared/validation_rows.lsrk`. Use `dt_lower_ready_` with add, find, set. Associate emitted Lean with its plan text.
* For `lowering.rs`, replace `lowering::Report` with `DtLowerReport` via `shared/validation_rows.lsrk`. Use `dt_lower_report_` with add, find, set. Hold output lines, the seven counter totals and the boot-refusal flag.
* For `lowering.rs`, replace `lowering::categories` with `DtLowerCategory` via `shared/validation_rows.lsrk`. Use `dt_lower_category_` with put, find. Maintain category counts and examples in name order.
* For `expansion.rs`, replace `expansion::Outcome` with `DtExpansionOutcome` via `shared/validation_rows.lsrk`. Use `dt_expansion_outcome_` with add, find, set. Attach a separately optional type note to each expansion verdict.
* For `expansion.rs`, replace `expansion::Prepared` with `DtExpandedProgram` via `shared/validation_rows.lsrk`. Use `dt_expanded_program_` with add, find, set. Keep both Lean modules, oracle text, reference observations, component flag and event text.
* For `expansion.rs`, replace `expansion::Verdict` with `DtExpansionVerdict` via `shared/validation_rows.lsrk`. Use `dt_expansion_verdict_` with add, find, set. Select Agree, Refused, Emit, ExpandError, Structure or Diverge with ordered projections.

### verification

Import `shared/strings.lsrk` for `walk.rs`, `receipt.rs`, `verify.rs`. Use push and next for observation prefixes, receipt lines and walk inputs. Use include for first-seen rendered labels only. The short operation names here have the `dt_strings_` prefix.
* For `walk.rs`, `verify.rs`, replace `script::Case` with `DtCase` via `shared/cases.lsrk`. Use `dt_case_` with add, find, events, variant. Retain the original seed on stored variants, keep the event list editable and refuse a second prerender.
* For `walk.rs`, `verify.rs`, replace `oracle::Oracle` with `DtOracle` via `shared/oracles.lsrk`. Use `dt_oracle_row_` with add, find, set, bind. Attach a case to an oracle, preserving shared fact and transcript handles.
* For `walk.rs`, `verify.rs`, replace `script::Event` with `DtEvent` via `shared/cases.lsrk`. Use `dt_event_row_` with add, find, set. Select Tap, Type, Clock, TestClock, Land or InputLand in Rust order. Keep clock bits unchanged.
* For `verify.rs`, replace `Vec<PathBuf>` with `DtPaths` via `shared/ordered.lsrk`. Use `dt_paths_` with new, push, find, next. Preserve path bytes and duplicates. Traverse a copy to retain the original list.
* For `walk.rs`, `verify.rs`, replace `script::Scripted` with `DtScripted` via `shared/cases.lsrk`. Use `dt_scripted_row_` with add, find, set. Associate one program with interleaved authored items and delivery progress.
* For `verify.rs`, replace `compare::Outcome` with `DtOutcome` via `shared/outcomes.lsrk`. Use `dt_outcome_row_` with add, find, set. Pair a case and verdict with optional observation lists.
* For `verify.rs`, replace `compare::Verdict` with `DtVerdict` via `shared/outcomes.lsrk`. Use `dt_verdict_row_` with add, find, set. Preserve the six comparison alternatives and separate raw and projected Lean output.
* For `walk.rs`, `verify.rs`, replace `script::Delivery` with `DtDelivery` via `shared/cases.lsrk`. Use `dt_delivery_row_` with add, find, set. Retain stop location, ordered event spans, clock counts and expansion state.
* For `walk.rs`, `verify.rs`, replace `observe::Driver` with `DtDriver` via `shared/runner.lsrk`. Use `dt_driver_row_` with add, find, set. Keep plan, optional live runner, oracle and current step together.
* For `walk.rs`, `receipt.rs`, `verify.rs`, replace `BTreeSet<String>` with `DtStrings` via `shared/ordered.lsrk`. Use `dt_set_` with insert, rank. Insert unique byte strings in lexical order and return the rank. Import DtStrings from strings.lsrk.
* For `walk.rs`, `verify.rs`, replace `observe::Control` with `DtControl` via `shared/runner.lsrk`. Use `dt_live_control_` with add, find, set. Index currently rendered controls by test ID. Keep press and change labels separate.
* For `walk.rs`, `verify.rs`, replace `walk::Inputs` with `DtWalkInputs` via `shared/walk_rows.lsrk`. Use `dt_walk_inputs_` with add, find, set. Keep authored test inputs distinct from source literals.
* For `walk.rs`, replace `script::Item` with `DtItem` via `shared/cases.lsrk`. Use `dt_script_item_` with add, find, set. Preserve Event, Expect, Observe, Settle and Until, including the literal and full wait bound.
* For `receipt.rs`, `verify.rs`, replace `property::Report` with `DtReport` via `shared/property_rows.lsrk`. Use `dt_property_report_` with add, find, set. Group the per-property counters, failures and judged map.
* For `verify.rs`, replace `shrink::seen` with `DtSeen` via `shared/visitors.lsrk`. Use `dt_seen_` with apply. Tag 0 discards observations. Tag 1 queues each observed candidate for the suggestion pass.
* For `receipt.rs`, `verify.rs`, replace `property::Count` with `DtCount` via `shared/property_rows.lsrk`. Use `dt_property_count_` with add, find, set. Retain checked, counted and false totals independently at full width.
* For `receipt.rs`, `verify.rs`, replace `verify::Options` with `DtOptions` via `shared/receipts.lsrk`. Use `dt_verify_options_` with add, find, set. Retain optional proof text and explicit walk seed separately from their absence.
* For `receipt.rs`, `verify.rs`, replace `suggest::Precision` with `DtPrecision` via `shared/property_rows.lsrk`. Use `dt_suggest_precision_` with add, find, set. Retain drop counts and details together with counters and original time bits.
* For `verify.rs`, replace `Report.judged` with `DtJudgment` via `shared/property_rows.lsrk`. Use `dt_judged_` with put, find. Insert or replace a property, line and step result in tuple order.
* For `verify.rs`, replace `property::Failure` with `DtFailure` via `shared/property_rows.lsrk`. Use `dt_property_failure_` with add, find, set. Retain the failing step, observed text and optional prior text.
* For `verify.rs`, replace `suggest::Suggestions` with `DtSuggestions` via `shared/property_rows.lsrk`. Use `dt_suggestions_` with add, find, set. Retain independent value and writer maps with script and step counts.
* For `verify.rs`, replace `leanrun::memo` with `DtMemo` via `shared/jobs.lsrk`. Use `dt_memo_` with start, finish. Reuse cache hits, request the module only on miss or bypass, and write successful misses exactly once.
* For `walk.rs`, replace `property::Step` with `DtPropertyStep` via `shared/property_rows.lsrk`. Use `dt_property_step_` with add, find, set. Hold original lines, label, ran triples, configuration and omission flags.
* For `receipt.rs`, `verify.rs`, replace `receipt::Delivery` with `DtReceiptDelivery` via `shared/receipts.lsrk`. Use `dt_receipt_delivery_` with add, find, set. Keep delivery counts and ordered partial and skipped details.
* For `receipt.rs`, `verify.rs`, replace `receipt::Identity` with `DtIdentity` via `shared/receipts.lsrk`. Use `dt_receipt_identity_` with add, find, set. Retain the app, tests, embedding and commit digests independently.
* For `receipt.rs`, `verify.rs`, replace `receipt::Receipt` with `DtReceipt` via `shared/receipts.lsrk`. Use `dt_receipt_row_` with add, find, set. Group the full replay inputs and summary handles with original elapsed time bits.
* For `receipt.rs`, `verify.rs`, replace `receipt::Semantics` with `DtReceiptSemantics` via `shared/receipts.lsrk`. Use `dt_receipt_semantics_` with add, find, set. Keep opt-out reason, counts, outside cases and trace disagreement.
* For `walk.rs`, `verify.rs`, replace `Inputs.authored` with `DtAuthoredInput` via `shared/walk_rows.lsrk`. Use `dt_authored_input_` with put, find. Replace an input list by ranked name while retaining ordered alternatives.
* For `walk.rs`, `verify.rs`, replace `walk::Walk` with `DtWalk` via `shared/walk_rows.lsrk`. Use `dt_walk_row_` with add, find, set. Tie a walk to its script, observation list and rendered set.
* For `verify.rs`, replace `BTreeSet<Predicate>` with `DtPredicate` via `shared/property_rows.lsrk`. Use `dt_pred_` with insert, rank. Order by variant and tuple, placing absent actions first. Duplicate insertions return the existing rank.
* For `verify.rs`, replace `finding::Predicate` with `DtPredicate` via `shared/property_rows.lsrk`. Use `dt_finding_predicate_` with add, find, set. Distinguish property and refusal identities and retain optional action.
* For `verify.rs`, replace `shrink::runner.predicate` with `DtPredicate (v1)` via `shared/visitors.lsrk`. Use `dt_holds_` with test. Match a property and line exactly, or match the refusal class with an optional action.
* For `verify.rs`, replace `verify::Found` with `DtFound` via `shared/receipts.lsrk`. Use `dt_found_row_` with add, find, set. Attach observations and predicate to the located script, preserving store-only findings.
* For `verify.rs`, replace `verify::Located` with `DtLocated` via `shared/receipts.lsrk`. Use `dt_located_row_` with add, find, set. Retain path and span pairs for each delivered step.
* For `walk.rs`, replace `settle::MutationClock` with `DtMutationClock` via `shared/walk_rows.lsrk`. Use `dt_clock_row_` with add, find, set. Resume the device clock at the last request count using the full counter width.
* For `walk.rs`, replace `walk::visits` with `DtVisitCount` via `shared/walk_rows.lsrk`. Use `dt_walk_visits_` with put, find. Retain ranked test-ID visit counts with replacement at capacity.

### commands

Import `shared/strings.lsrk` for `main.rs`, `quick.rs`. Use push and next for argv, selected paths and printed results. Preserve repeated arguments and keep ordering decisions in the job. The short operation names here have the `dt_strings_` prefix.
* For `main.rs`, `quick.rs`, replace `script::Case` with `DtCase` via `shared/cases.lsrk`. Use `dt_case_` with add, find, events, variant. Retain the original seed on stored variants, keep the event list editable and refuse a second prerender.
* For `main.rs`, `quick.rs`, replace `gen::Size` with `DtSize` via `shared/generator.lsrk`. Use `dt_size_row_` with add, find, set, default. Store the five generator bounds and scheduling flag. Use the original defaults.
* For `main.rs`, `quick.rs`, replace `Vec<PathBuf>` with `DtPaths` via `shared/ordered.lsrk`. Use `dt_paths_` with new, push, find, next. Preserve path bytes and duplicates. Traverse a copy to retain the original list.
* For `main.rs`, `quick.rs`, replace `compare::Outcome` with `DtOutcome` via `shared/outcomes.lsrk`. Use `dt_outcome_row_` with add, find, set. Pair a case and verdict with optional observation lists.
* For `main.rs`, `quick.rs`, replace `compare::Verdict` with `DtVerdict` via `shared/outcomes.lsrk`. Use `dt_verdict_row_` with add, find, set. Preserve the six comparison alternatives and separate raw and projected Lean output.
* For `main.rs`, replace `verify::Options` with `DtOptions` via `shared/receipts.lsrk`. Use `dt_verify_options_` with add, find, set. Retain optional proof text and explicit walk seed separately from their absence.
* For `main.rs`, replace `main::run_expansion_fn` with `DtCommandJob` via `shared/jobs.lsrk`. Use `dt_expansion_job_` with start, finish. Issue the expansion request with its chosen batch and reject script errors.
* For `main.rs`, replace `main::run_lean_fn` with `DtCommandJob` via `shared/jobs.lsrk`. Use `dt_lean_job_` with start, finish. Request build and comparison in batches of 64. Reject both expectation and script failures.
* For `main.rs`, replace `main::run_lowering_fn` with `DtCommandJob` via `shared/jobs.lsrk`. Use `dt_lowering_job_` with start, finish. Request strict lowering in batches of 16. Reject script failures even on success.
