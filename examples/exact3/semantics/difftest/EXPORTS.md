# Stable difftest K interfaces

Copy the listed files unchanged as siblings. Import a record from its
defining file. Keep IDs within the current session. A published layout
is permanent. New layouts get new names. The frozen v1 declarations
in [shared.lsrk](shared.lsrk) remain at the crate root.

[The interface ledger](shared/interface.tsv) lists exact signatures,
field types and declaration order for every new public record and
function. The joined check compares it against the modules. Bring
`strings.lsrk` with `ordered.lsrk` and import `DtStrings` directly
when using either path cursors or sorted sets.

## Ordered strings

Import [strings.lsrk](shared/strings.lsrk). `DtStrings(start: u32, end: u32)`
is a half-open range within one caller loan. Its elements have a four-byte
little-endian length and that many bytes. There is no terminator or
implicit Unicode normalization. Handles survive growth if the prefix
is retained. Publish only the range returned by a successful operation.

| Function | Contract |
|---|---|
| `dt_strings_new(at)` | Empty cursor at the requested offset. |
| `dt_strings_push(edit data, edit rows, value)` | Append, preserving duplicates. Short storage returns false with both arguments unchanged. |
| `dt_strings_include(edit data, edit rows, value)` | Append on first occurrence only. Duplicate is success even when full. |
| `dt_strings_find(data, rows, value)` | First zero-based index or 0xffffffff on a miss or malformed prefix. |
| `dt_strings_next(data, edit rows)` | Return the unframed byte range, advance the cursor. Exhaustion and truncation return two 0xffffffff fields without consuming input. |
| `dt_strings_close(edit data, edit rows, inner)` | Patch a reserved empty final frame with the length of the adjacent nested list and publish its end. False leaves both arguments unchanged. |

Each cursor passed with storage requires `start <= end <= data.len`.
Use a well-framed live prefix for insertion and membership. Close only
a placeholder created with an empty push. Copy a cursor to traverse
without consuming it. Drop the loan to release all entries.

The generator adopts this storage for `Vec<String>` and the nested
`Gen.reads` map. Its domain-specific closure and stale-path operations
remain in [generate/reads.lsrk](generate/reads.lsrk).

## Session rows

The table lists public functions by suffix after their common prefix.
Use the named file together with the defining module for each record.
The v1 types come from `shared.lsrk`. Other rows are defined in the listed
file. Values that address a string, child list, typed value, plan, span or
host result are session-local IDs. Intern equal keys before lookup.
0xffffffff denotes absence. Row indices survive arena growth and expire
at session release for append-only sequences. For sorted collections
pass keys as byte-order ranks, with all equal names sharing a rank.
An insertion can move later rows, so map and set indices last only until
the next insertion. The find operations take a starting index, inclusive.
The add operations append, set replaces a known row and put inserts or
updates by key. Always check insertion for allocation or budget
failure. A successful replacement keeps the index. The test module
beside each source shows exact call labels and imports.

| Rust seam | Module | Record or operation | Public prefix | Suffixes | Meaning |
|---|---|---|---|---|---|
| `script::Case` | [cases](shared/cases.lsrk) | `DtCase` | `dt_case_` | add, find, events, variant | Retain the original seed on stored variants, keep the event list editable and refuse a second prerender. |
| `oracle::Oracle` | [oracles](shared/oracles.lsrk) | `DtOracle` | `dt_oracle_row_` | add, find, set, bind | Attach a case to an oracle, preserving shared fact and transcript handles. |
| `script::Event` | [cases](shared/cases.lsrk) | `DtEvent` | `dt_event_row_` | add, find, set | Select Tap, Type, Clock, TestClock, Land or InputLand in Rust order. Keep clock bits unchanged. |
| `gen::Size` | [generator](shared/generator.lsrk) | `DtSize` | `dt_size_row_` | add, find, set, default | Store the five generator bounds and scheduling flag. Use the original defaults. |
| `Vec<PathBuf>` | [ordered](shared/ordered.lsrk) | `DtPaths` | `dt_paths_` | new, push, find, next | Preserve path bytes and duplicates. Traverse a copy to retain the original list. |
| `script::Scripted` | [cases](shared/cases.lsrk) | `DtScripted` | `dt_scripted_row_` | add, find, set | Associate one program with interleaved authored items and delivery progress. |
| `compare::Outcome` | [outcomes](shared/outcomes.lsrk) | `DtOutcome` | `dt_outcome_row_` | add, find, set | Pair a case and verdict with optional observation lists. |
| `compare::Verdict` | [outcomes](shared/outcomes.lsrk) | `DtVerdict` | `dt_verdict_row_` | add, find, set | Preserve the six comparison alternatives and separate raw and projected Lean output. |
| `script::Delivery` | [cases](shared/cases.lsrk) | `DtDelivery` | `dt_delivery_row_` | add, find, set | Retain stop location, ordered event spans, clock counts and expansion state. |
| `gen::Gen` | [generator](shared/generator.lsrk) | `DtGenState` | `dt_gen_row_` | add, find, set | Hold separate normal and persistence RNG streams, declaration tables and branch state by handle. |
| `observe::Driver` | [runner](shared/runner.lsrk) | `DtDriver` | `dt_driver_row_` | add, find, set | Keep plan, optional live runner, oracle and current step together. |
| `gen::Ty` | [generator](shared/generator.lsrk) | `DtGenTy` | `dt_gen_ty_` | add, find, set, persistable, needs_list | Represent Num, Str, Bool, Opt, List and Rec. Child names an earlier type or a shape index. |
| `BTreeSet<String>` | [ordered](shared/ordered.lsrk) | `DtStrings` | `dt_set_` | insert, rank | Insert unique byte strings in lexical order and return the rank. Import DtStrings from strings.lsrk. |
| `observe::Control` | [runner](shared/runner.lsrk) | `DtControl` | `dt_live_control_` | add, find, set | Index currently rendered controls by test ID. Keep press and change labels separate. |
| `gen::Env` | [generator](shared/generator.lsrk) | `DtGenEnv` | `dt_gen_env_` | add, find, set | Store a scoped variable list, clock permission and count of callable functions. |
| `walk::Inputs` | [walk_rows](shared/walk_rows.lsrk) | `DtWalkInputs` | `dt_walk_inputs_` | add, find, set | Keep authored test inputs distinct from source literals. |
| `Oracle.stored` | [oracles](shared/oracles.lsrk) | `DtStoredFact` | `dt_stored_fact_` | add, find, set | Keep persisted names and their typed values in plan order. |
| `leanrun::LeanCase` | [outcomes](shared/outcomes.lsrk) | `DtLeanCase` | `dt_lean_case_row_` | add, find, set | Retain the program, oracle text and ordered event strings for each Lean job. |
| `script::Item` | [cases](shared/cases.lsrk) | `DtItem` | `dt_script_item_` | add, find, set | Preserve Event, Expect, Observe, Settle and Until, including the literal and full wait bound. |
| `property::Report` | [property_rows](shared/property_rows.lsrk) | `DtReport` | `dt_property_report_` | add, find, set | Group the per-property counters, failures and judged map. |
| `Oracle.transcript` | [oracles](shared/oracles.lsrk) | `DtTranscriptEntry` | `dt_transcript_` | add, find, set | Append calls without coalescing repeated source names. Find subsequent calls by offset. |
| `oracle::Call` | [oracles](shared/oracles.lsrk) | `DtCall` | `dt_oracle_call_` | add, find, set | Point to the ordered typed argument list and a single typed answer. |
| `shrink::seen` | [visitors](shared/visitors.lsrk) | `DtSeen` | `dt_seen_` | apply | Tag 0 discards observations. Tag 1 queues each observed candidate for the suggestion pass. |
| `script::Expect` | [cases](shared/cases.lsrk) | `DtExpect` | `dt_expect_row_` | add, find, set | Select State, Text or Tree with the operator and ordered value list. |
| `gen::FnSig` | [generator](shared/generator.lsrk) | `DtGenFn` | `dt_gen_fn_` | add, find, set | Resolve function parameter type lists and result types by interned name. |
| `property::Count` | [property_rows](shared/property_rows.lsrk) | `DtCount` | `dt_property_count_` | add, find, set | Retain checked, counted and false totals independently at full width. |
| `verify::Options` | [receipts](shared/receipts.lsrk) | `DtOptions` | `dt_verify_options_` | add, find, set | Retain optional proof text and explicit walk seed separately from their absence. |
| `suggest::Precision` | [property_rows](shared/property_rows.lsrk) | `DtPrecision` | `dt_suggest_precision_` | add, find, set | Retain drop counts and details together with counters and original time bits. |
| `Report.judged` | [property_rows](shared/property_rows.lsrk) | `DtJudgment` | `dt_judged_` | put, find | Insert or replace a property, line and step result in tuple order. |
| `property::Failure` | [property_rows](shared/property_rows.lsrk) | `DtFailure` | `dt_property_failure_` | add, find, set | Retain the failing step, observed text and optional prior text. |
| `suggest::Suggestions` | [property_rows](shared/property_rows.lsrk) | `DtSuggestions` | `dt_suggestions_` | add, find, set | Retain independent value and writer maps with script and step counts. |
| `gen::Shape` | [generator](shared/generator.lsrk) | `DtGenShape` | `dt_gen_shape_` | add, find, set | Resolve the ordered field list of a declared shape. |
| `leanrun::memo` | [jobs](shared/jobs.lsrk) | `DtMemo` | `dt_memo_` | start, finish | Reuse cache hits, request the module only on miss or bypass, and write successful misses exactly once. |
| `gen::ActionSig` | [generator](shared/generator.lsrk) | `DtGenAction` | `dt_gen_action_` | add, find, set | Resolve names to ordered typed argument lists. |
| `property::Step` | [property_rows](shared/property_rows.lsrk) | `DtPropertyStep` | `dt_property_step_` | add, find, set | Hold original lines, label, ran triples, configuration and omission flags. |
| `CoreRunner.persisted` | [runner](shared/runner.lsrk) | `DtPersistedSlot` | `dt_persisted_slot_` | put, find | Store a slot byte list keyed by the name rank, replacing existing slots even at capacity. |
| `CoreRunner.trace_commits` | [visitors](shared/visitors.lsrk) | `DtCommitTrace` | `dt_trace_` | start, emit, finish | Open a trace for one apply, append in commit order and close before the next dispatch. |
| `observe::CoreRunner` | [runner](shared/runner.lsrk) | `DtCoreRunner` | `dt_core_runner_` | add, find, set | Track each linked session, host queues, persisted map, held input and optional trace. |
| `observe::DeliveryError` | [runner](shared/runner.lsrk) | `DtDeliveryError` | `dt_delivery_error_` | add, find, set | Distinguish a runner error from HeldInputLimit. |
| `observe::HeldInput` | [runner](shared/runner.lsrk) | `DtHeldInput` | `dt_held_input_` | add, find, set | Retain the target generation, optional value, clock bits and remaining fire budget across calls. |
| `observe::ObserveError` | [runner](shared/runner.lsrk) | `DtObserveError` | `dt_observe_error_` | add, find, set | Keep the 16 observation error variants and their original payload order. |
| `observe::Stepped` | [runner](shared/runner.lsrk) | `DtStepped` | `dt_stepped_row_` | add, find, set | Retain receipt count, optional error and pending-apply flag. |
| `receipt::Delivery` | [receipts](shared/receipts.lsrk) | `DtReceiptDelivery` | `dt_receipt_delivery_` | add, find, set | Keep delivery counts and ordered partial and skipped details. |
| `receipt::Identity` | [receipts](shared/receipts.lsrk) | `DtIdentity` | `dt_receipt_identity_` | add, find, set | Retain the app, tests, embedding and commit digests independently. |
| `receipt::Receipt` | [receipts](shared/receipts.lsrk) | `DtReceipt` | `dt_receipt_row_` | add, find, set | Group the full replay inputs and summary handles with original elapsed time bits. |
| `receipt::Semantics` | [receipts](shared/receipts.lsrk) | `DtReceiptSemantics` | `dt_receipt_semantics_` | add, find, set | Keep opt-out reason, counts, outside cases and trace disagreement. |
| `Inputs.authored` | [walk_rows](shared/walk_rows.lsrk) | `DtAuthoredInput` | `dt_authored_input_` | put, find | Replace an input list by ranked name while retaining ordered alternatives. |
| `walk::Walk` | [walk_rows](shared/walk_rows.lsrk) | `DtWalk` | `dt_walk_row_` | add, find, set | Tie a walk to its script, observation list and rendered set. |
| `property::slots` | [property_rows](shared/property_rows.lsrk) | `DtSlotValue` | `dt_slot_value_` | put, find | Keep one observation per slot name in key order. |
| `gen::Root` | [generator](shared/generator.lsrk) | `DtGenRoot` | `dt_gen_root_` | add, find, set | Keep each scope distinct when composing state, resource and view declarations. |
| `gen::Targets` | [generator](shared/generator.lsrk) | `DtGenTargets` | `dt_gen_targets_` | add, find, set | Separate press, input and inert IDs and the timer flag. |
| `BTreeSet<Predicate>` | [property_rows](shared/property_rows.lsrk) | `DtPredicate` | `dt_pred_` | insert, rank | Order by variant and tuple, placing absent actions first. Duplicate insertions return the existing rank. |
| `finding::Predicate` | [property_rows](shared/property_rows.lsrk) | `DtPredicate` | `dt_finding_predicate_` | add, find, set | Distinguish property and refusal identities and retain optional action. |
| `gen::Writes` | [generator](shared/generator.lsrk) | `DtGenWrites` | `dt_gen_writes_` | add, find, set | Borrow a slot list with independent send and navigation permissions. |
| `Gen.sends` | [generator](shared/generator.lsrk) | `DtGenSends` | `dt_gen_sends_` | add, find, set | Retain each action’s ordered mutation list by declaration index. |
| `Gen.writes` | [generator](shared/generator.lsrk) | `DtGenWriteSet` | `dt_gen_write_set_` | put, find | Map action names to their ordered write lists by name rank. |
| `gen::Mutation` | [generator](shared/generator.lsrk) | `DtGenMutation` | `dt_gen_mutation_` | add, find, set | Keep the slot, source name, argument types and queue permission. |
| `compare::Batch` | [outcomes](shared/outcomes.lsrk) | `DtCompareBatch` | `dt_compare_batch_` | add, find, set | Retain parallel verdict slots and the compact prepared sequence. |
| `compare::Prepared` | [outcomes](shared/outcomes.lsrk) | `DtPrepared` | `dt_prepared_row_` | add, find, set | Keep runner lines beside component metadata and the associated Lean job. |
| `shrink::runner.predicate` | [visitors](shared/visitors.lsrk) | `DtPredicate (v1)` | `dt_holds_` | test | Match a property and line exactly, or match the refusal class with an optional action. |
| `verify::Found` | [receipts](shared/receipts.lsrk) | `DtFound` | `dt_found_row_` | add, find, set | Attach observations and predicate to the located script, preserving store-only findings. |
| `verify::Located` | [receipts](shared/receipts.lsrk) | `DtLocated` | `dt_located_row_` | add, find, set | Retain path and span pairs for each delivered step. |
| `Oracle.facts` | [oracles](shared/oracles.lsrk) | `DtHostFact` | `dt_host_fact_` | add, find, set | Keep ordered source names and typed boot answers separate from stored values. |
| `gen::Child` | [generator](shared/generator.lsrk) | `DtGenChild` | `dt_gen_child_` | add, find, set | Retain ordered props, optional callback signature, initializer names and control suffixes. |
| `gen::expr.item` | [visitors](shared/visitors.lsrk) | `DtListItem` | `dt_list_item_` | next | Choose leaf or recursive expression requests, carry the environment and pin every element after the first. |
| `lowering::Entry` | [validation_rows](shared/validation_rows.lsrk) | `DtLowerEntry` | `dt_lower_entry_` | add, find, set | Pair a case with its optional ready or preparation failure handles. |
| `lowering::PrepFailure` | [validation_rows](shared/validation_rows.lsrk) | `DtPrepFailure` | `dt_prep_failure_` | add, find, set | Distinguish refused input, emission failure and unsupported lowering. |
| `lowering::Ready` | [validation_rows](shared/validation_rows.lsrk) | `DtLowerReady` | `dt_lower_ready_` | add, find, set | Associate emitted Lean with its plan text. |
| `lowering::Report` | [validation_rows](shared/validation_rows.lsrk) | `DtLowerReport` | `dt_lower_report_` | add, find, set | Hold output lines, the seven counter totals and the boot-refusal flag. |
| `lowering::categories` | [validation_rows](shared/validation_rows.lsrk) | `DtLowerCategory` | `dt_lower_category_` | put, find | Maintain category counts and examples in name order. |
| `types::Item` | [semantic_rows](shared/semantic_rows.lsrk) | `DtTypeItem` | `dt_type_item_` | add, find, set | Keep mutation description, optional Rust failure and generated program together. |
| `types::Kind` | [semantic_rows](shared/semantic_rows.lsrk) | `DtKind` | `dt_type_kind_` | add, find, set | Select Literal, Field, ArgDrop, ArgAdd, ArgType, Eq or Cond in original order. |
| `types::Role` | [semantic_rows](shared/semantic_rows.lsrk) | `DtTypeRole` | `dt_type_role_` | add, find, set | Preserve Plain, Cond and HostArg contexts for the visitor. |
| `types::walk_expr.visitor` | [visitors](shared/visitors.lsrk) | `DtVisitSite` | `dt_visit_site_` | step | Count eligible nodes first, then stop on the selected node without consuming later sites. |
| `property::ObsVal` | [property_rows](shared/property_rows.lsrk) | `DtObservedValue` | `dt_observed_value_` | add, find, set | Distinguish numbers, booleans, decoded strings and raw observations. |
| `arith::Case` | [semantic_rows](shared/semantic_rows.lsrk) | `DtArithmeticCase` | `dt_arithmetic_case_` | add, find, set | Retain both operands bit for bit with natural, decimal and date parameters. |
| `main::run_expansion_fn` | [jobs](shared/jobs.lsrk) | `DtCommandJob` | `dt_expansion_job_` | start, finish | Issue the expansion request with its chosen batch and reject script errors. |
| `main::run_lean_fn` | [jobs](shared/jobs.lsrk) | `DtCommandJob` | `dt_lean_job_` | start, finish | Request build and comparison in batches of 64. Reject both expectation and script failures. |
| `main::run_lowering_fn` | [jobs](shared/jobs.lsrk) | `DtCommandJob` | `dt_lowering_job_` | start, finish | Request strict lowering in batches of 16. Reject script failures even on success. |
| `expansion::Outcome` | [validation_rows](shared/validation_rows.lsrk) | `DtExpansionOutcome` | `dt_expansion_outcome_` | add, find, set | Attach a separately optional type note to each expansion verdict. |
| `expansion::Prepared` | [validation_rows](shared/validation_rows.lsrk) | `DtExpandedProgram` | `dt_expanded_program_` | add, find, set | Keep both Lean modules, oracle text, reference observations, component flag and event text. |
| `expansion::Verdict` | [validation_rows](shared/validation_rows.lsrk) | `DtExpansionVerdict` | `dt_expansion_verdict_` | add, find, set | Select Agree, Refused, Emit, ExpandError, Structure or Diverge with ordered projections. |
| `Precision.dropped` | [property_rows](shared/property_rows.lsrk) | `DtDropCount` | `dt_drop_count_` | put, find | Replace the count for a ranked rule name without creating another entry. |
| `Suggestions.frames` | [property_rows](shared/property_rows.lsrk) | `DtFrame` | `dt_frame_row_` | put, find | Keep trigger counts and changed-slot sets by handler name rank. |
| `Suggestions.values` | [property_rows](shared/property_rows.lsrk) | `DtSuggestionValues` | `dt_suggest_values_` | put, find | Update observed values, writers and transition sets for a ranked slot name. |
| `settle::MutationClock` | [walk_rows](shared/walk_rows.lsrk) | `DtMutationClock` | `dt_clock_row_` | add, find, set | Resume the device clock at the last request count using the full counter width. |
| `leanrun::Digest` | [semantic_rows](shared/semantic_rows.lsrk) | `DtDigest` | `dt_digest_row_` | add, find, set | Hold both digest lanes between calls to the existing digest operations. |
| `gen::Ctx` | [generator](shared/generator.lsrk) | `DtGenContext` | `dt_gen_context_` | add, find, set | Keep all four view scopes, including the more restricted head scope and enclosing indices. |
| `Oracle.signatures` | [oracles](shared/oracles.lsrk) | `DtSignature` | `dt_oracle_signature_` | add, find, set | Resolve an ordered source signature to parameter and result types by name. |
| `gate::record` | [outcomes_gate](shared/outcomes_gate.lsrk) | `DtGateRecord` | `dt_gate_record_` | add, find, set | Associate input digest, version, program order and case list. Use the existing gate functions for framing. |
| `walk::visits` | [walk_rows](shared/walk_rows.lsrk) | `DtVisitCount` | `dt_walk_visits_` | put, find | Retain ranked test-ID visit counts with replacement at capacity. |
| `launch::Cache` | [oracles](shared/oracles.lsrk) | `DtLaunchEntry` | `dt_launch_entry_` | put, find | Cache both launch handles and error strings by ranked epoch and zone. |
