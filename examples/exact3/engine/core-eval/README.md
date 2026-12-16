# Core evaluator in Laser K

Experimental interface at Exact3 fa6a2bcc. The table maps the public interface to K. See coverage.csv for implementation status. K files sharing
private records are concatenated in dependency order. Public test functions
keep the driver's required test_ prefix.

| Exact3 item | K counterpart and state owner |
|---|---|
| ValueSize (bounds::Size), container, remaining, add, add_value | CeSize, ce_container, ce_remaining, ce_add, ce_add_value. K counts expanded nodes, bytes and depth at construction, including repeated children. |
| ValueError, ONE_NAN, held_bits, check_value, one_nan | ce_check_value status, CE_NAN, ce_held_bits, ce_one_nan. K value storage owns normalized copies. |
| same, equal, equivalent | ce_same, ce_compare with numeric or bit comparison. Borrow immutable value handles. |
| QuestionSite, ReadSite, Trap, at, asking, request_message, constraint, message, refused | Leaf plus indexed context rows, ce_at, ce_asking, ce_chain, ce_constraint, ce_message, ce_refused. K owns failures with original byte position. |
| Demand (Observe, More, Retry, MoreOrRetry, Refresh), merge, ResourcePart | K tags, ce_merge. Scope owns committed demand and resource values. |
| Scope.slot, derive, component_prop, executable, cut, param, index, bound, item, resource, resource_failure, mutation, mutation_failure, routes, clock, geometry, reads | ce_drive issues scope requests after plan checks. The scope records observations. Caller owns external state and capability results. |
| Scope.store, demand, send, command, refuse, note_route_reset | ce_drive suspends once per effect in execution order. Caller owns integration with external services. |
| routes (exact_core_route re-export) | ce_routes and ce_resolve consume the current scope’s route rows, launch mode and typed redirects. |
| Step.run, pc, operand, projected_length | ce_lower dispatch tag, byte index and raw u64 operand, ce_projected_length, ce_delegate. K owns lowered program. |
| Frame.plan, scope, run, run_at_depth, run_with_locals, run_marked | ce_drive with plan tables, scope, initial depth, locals and marker inputs. K frame owns stacks, callbacks, shared fuel and result. |
| instruction, lower, linked_body, supported_opcode, supports, handler | ce_instruction, ce_lower, ce_linked_body, ce_opcode table. K checks wire reads, packing and jumps before evaluation. |
| op.number, string, load_slot, load_derive, store_slot, finish, native_props | ce_dispatch. Frame publishes at return. |
| op.load_resource, pending_resource, failure_resource, failed_resource, current_resource, has_more_resource, capped_resource, pending_more_resource, failed_more_resource, failure_more_resource, refresh, more, retry, pending_mutation, failed_mutation, failure_mutation, send, command | ce_dispatch with resource or mutation tag. Frame validates operands and depth before effects. |
| op.bind, local, drop_local, map, filter | ce_callback, ce_begin, ce_resume. Frame owns suspended caller, local floor, index and unpublished list. |
| op.unit, boolean, param, index, item, bound, field, concat, add, mul, div, neg, equal, jump, conditional, none, some, record, list, greater, not, if_none, pop, unwrap, sub, rem, less, at_most, at_least | ce_expression by opcode. Frame owns operands and next instruction. |
| calls.supports, handler | ce_roster checks arity, ce_handler selects the symbol at runtime and ce_lower packs its dispatch tag. |
| calls.top, push, go, select, stack, open, back, search_param, replace, reset, depth, params, fragment, encode_route_segment, encode_uri_component | ce_call routing and encoding cases. Scope owns refusal and reset observations. |
| calls.performance_now, frame, measure | ce_call scope capability reads. |
| calls.to_fixed, format_time, format_decimal, format_date, format_number, format_day, calendar_diff | ce_call formatter cases. K owns temporary digits and date fields. |
| calls.to_string, length, range, join, slice, includes, parse_number, concat, at, first, max, trim, min, floor, is_empty, index_of, round, ceil, starts_with, replace_all, escape_html, sort_by, split, ends_with, flat, sum, to_lower_case, to_upper_case, sin, cos | ce_call by roster tag. Frame owns arity checks, charge, new values and publication. |
| format_number (crate root), untyped, native_props.serialize | ce_number, ce_untyped, ce_serialize. K owns decimal conversion, JSON escaping and schema traversal. |
| format.formatting (also root), format_date, format_day, format_number, fixed, decimal | ce_format_plan, ce_format and date, day, number, fixed and decimal branches. Caller lends locale records. |
| strings.order, TooLong, slice, replace_all, index_of, pieces, split | ce_order, length refusal status, ce_slice, ce_replace_all, ce_index_of, ce_pieces, ce_split. K owns UTF-16 conversion and pending surrogate. |
| lists.JoinError, join_into, concat, slice, position, index_of, flat_len, flat, sum, sort_by | ce_join status, ce_list_concat, ce_list_slice, ce_find with SameValueZero or strict equality, ce_flat_len, ce_flat, ce_sum, ce_sort. K owns child indices and sort buffers. |

Slice offsets and lengths are u32. Host positions, indices, step operands,
numeric payloads and byte budgets cross the ABI in u64 words.
The caller lends input, scratch and destination slices. K owns the
layout and lifetime of entries in those slices. Only a successful return publishes output unless
the operation explicitly reports partial progress. Discard scratch and assume
unknown charge after a runtime trap. Rust stays in production. Files under
oracle/ are test scaffolding and do not implement evaluator behavior.

## Running the checks

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`
and `RUSTUP_TOOLCHAIN=1.100.1`. For oracle runs also set `RUST_TREE` to
the Exact3 checkout at fa6a2bcc. Export `K_PIN` or `LASER_PIN`
with the full commit of the installed K compiler. Installations need
Bash, Git, Python 3, Node, Clang, Cargo, rustc, the Wasm linker and the
pinned Cargo dependencies available offline.

```bash
./check.sh build    # native and Wasm K builds without the Rust source tree
./check.sh          # full evidence run including the pinned Rust oracle
```

The script joins the K sources in `modules` order, verifies with Lean
and runs both Wasm modules. It regenerates the reference corpus and
checks it against `oracle/vectors.gz`. Floating NaN results compare
by class, including nested results. Inputs and all other results retain
their bits. The native differential includes seeded million-input sweeps
and all Unicode scalars. The check replays the corpus under `laser test`,
checks deliberate faults in `oracle/mutate.py` and `oracle/guards.py`,
requires failure of a facade with disabled K bindings, then regenerates
the real facade for the original tests and runtime replay.

`oracle/base.py` compares each vendored base file, byte for byte, with
every published snapshot in a checkout. It prints the snapshots each
file equals and the newest one. It fails when a file equals none,
because an edited copy is a private fork. A later snapshot does not
fail a copy whose content is unchanged. An extracted crate can instead
use the committed SHA-256 hashes. The full check also
rebuilds the diagnostic escape ranges with the pinned rustc and compares
them byte for byte. See [the audit response](AUDIT-RESPONSE.md).

The shared ABI tests also write separate traces from the reference and
linked packages. The check compares them byte for byte, including caught
panic outcomes. The negative control has two parts:

- With every K binding skipped, ordering, recursive type validation and
  an adapter bounds test must fail.
- `oracle/adapter/each.py` then skips one binding at a time, and then
  every K call made inside one facade entry at a time. The entries are
  the facade's public functions and trait methods (`skip.py` lists
  them; the 115 handler trampolines generated from K's tables share one
  template and count as one entry). Each run must make the observed
  workload exit or write a different vector, or make a facade test fail
  that passes unskipped. A facade entry that calls K and then returns
  the Rust answer changes nothing when its K calls are skipped, so the
  check fails.

Bindings the facade does not call are listed with their reasons in
`oracle/adapter/unbound.tsv`, and the script refuses the list if the
facade calls one of them. `oracle/adapter/entries.tsv` lists entries
whose skipped build gives the unskipped answer on the entry's whole
input domain, each with the argument; each listed entry must survive.
The one listed is `bridge::supported_opcode`: the reference has a
handler for all 61 opcodes, so the answer is `true` everywhere, which
is also what a skipped `ce_instruction_width` gives (zero is not
`CE_BAD`). `audit_call_tables` in `oracle/adapter/abi.rs` asserts that
the reference answers `true` for every opcode.

Every cargo suite runs to the end (`oracle/suite.py`) and its failures
are compared by test name with the stock crates' own suite, which the
check runs first. A test may fail on the facade only where it fails in
the stock suite.

The Rust reference vectors (`collect.sh`) and the facade replay
(`adapter/run.sh`) are release builds, as shipped. A build with integer
overflow checks panics where release Rust wraps, for example at an
argument of `usize::MAX`. The facade measures that setting itself
(`overflow_checks` in `bridge.rs`) and passes it to K: Rust follows
`overflow-checks`, not `debug-assertions`. `oracle/adapter/settings.sh`
runs the audit tests on both sides with the two settings set
independently and compares the failures and the wide-field traces.

The proof counts in `oracle/proof-baseline.json` are measured separately
by running `./check.sh build` and then `python3 oracle/proofs.py --record`
with `oracle/env.sh` sourced and the same build directory. Review changes
to this file when updating the compiler or the K. A normal full run
checks the measured values against it and never rewrites it.

The final step writes `$CARGO_TARGET_DIR/ce-check/work/evidence.json`.
The checked-in report is a snapshot of a successful run. Binaries,
scratch manifests, bindings, vectors and logs stay in the target tree.
Expected panic-hook messages in harvest.log come from the deliberately
unchecked string lookup. Its test catches and counts them.

To repeat the independent seed samples, run `bash oracle/campaign.sh`
with `kmutate` on PATH. The script runs seed 1 with up to twelve faults
per local implementation file and the modified route codec, using
three workers. `KMUTATE_SEED`, `KMUTATE_MAX`, `KMUTATE_JOBS` and
`KMUTATE_OUT` override these values. The second sample used seed 2 on
the five files with seed 1 survivors (`lib`, `traps`, `expressions`,
`wire`, `callback`). For each copy, `oracle/km.py` compiles the joined
code in that copy and runs the embedded K tests. The evaluator also
replays every committed reference row. The independent redirect module
has its own embedded plan and expected URLs.
`python3 oracle/ledger.py DIR:1 DIR2:2` recomputes the exact offset of
every reported edit from the sources, seed and maximum, rebuilds each
initial survivor against the current suite and writes
`mutation-results.tsv`: seed, the compiler (first eight hex digits)
the sample ran under, the digest of its inputs, one-based source
position, JSON-encoded edit, initial and final result. The digest
(`oracle/inputs.py`) covers the mutated file, every K test and replay
module, the committed vectors, the suite runner, every vendored file
and the compiler pin. A row whose digest differs from
`python3 oracle/inputs.py FILE` records an earlier sweep, not the
current inputs. A file is sampled again when its text changes; rows of
unchanged files keep the compiler and digest they ran under (the digest
of kept rows is that of the commit that recorded them). `mutation-survivors.tsv` holds the
equivalence arguments. After sourcing `oracle/env.sh` from the crate
root, `python3 oracle/recheck.py` repeats all initial survivors, or
`--all` the entire sample. The runner rejects build errors and timeouts
as evidence of test failures. The detailed reports are under
`$CARGO_TARGET_DIR/ce-check/work/campaign`.

`./check.sh bench` runs only the named UTF-16 comparison workload after
building the reference and K libraries. See research.md for the single
recorded run. Use a separate target directory for concurrent jobs.

## Shared modules

EXPORTS.md lists what other crates vendor from this crate. The `Step and
Trap` export (schema v1) consists of three files:

- `shared/eval_types.lsrk`, which holds the `CeOutcome` and
  `CeTrapInfo` records.
- `shared/eval.lsrk`, the evaluator with the operations from
  `shared_api.lsrk`.
- `shared/redirect.lsrk`, the request 167 resolver.

`python3 oracle/share.py` regenerates the two generated files after any
source change. `check.sh` refuses stale copies and runs the two
`shared/*_example_test.lsrk` consumer tests on three arms.

## Wire and lifetimes

- Wire lowering produces one dispatch word and one operand per instruction.
  The high half holds the wire offset. For public Step inputs the adapter
  appends a parallel array of full u64 PCs after all the pairs. Dispatch
  reads the full PC, including for host calls and errors. The low bytes
  identify the opcode and call, with the next two bytes reserved for
  outer markers. K checks jumps and table references. Each step PC
  uses binary search in the sorted marker array. Code 32767 in the
  15-bit index field tells the adapter to ask K for the full index
  by PC when resuming the marker callback. Marker lookup uses the low
  32 bits as in the Rust wire protocol. The following byte is indexed by
  the full PC. Callback frames use 15 words, preserving both halves of
  the suspended position and branch destination. For caller-edited
  steps K takes the arity from the selected call handler. It compares
  table indices, list sizes and jump targets before narrowing them.
  Parameter and local handlers use the low 16 bits as in Rust.
- Text is counted UTF-8. A number holds its eight raw little-endian
  bytes. Each record or list carries a u32 count and consecutive tagged
  children. Values at the public boundary have to end exactly at the
  slice end. The plan projection starts with six table lengths, followed
  by record widths and an optional route table. The independent type
  projection is documented in value.lsrk.
- Start ce_drive with 23 zero u64 words, setting word 1 to the step
  count and word 2 to the call depth. Set word 22 for checked wire
  offset addition in debug builds. The first reply supplies outer
  locals. Keep the job’s slices and code intact across suspensions.
  Words 3 through 9 locate the operand stack, frame base, locals,
  callbacks, next step, append cursor and list charge. ce_enter and
  ce_leave transfer both work counters between nested frames.
- Status zero publishes bytes at the half-open range in words 12 and
  13. Ordinary failures 1 through 20 carry the PC, opcode and detail in
  words 10 through 12. Status 100 plus an opcode requests one scope
  operation. Codes 161 through 166 cover external handlers, projected
  reads, binding and observing markers, route refusal and successful
  reset. The host supplies a value or empty acknowledgement, or
  propagates its failure. No reply pointer survives the call.
- A plan that ends in one zero byte (the facade's) asks for the scope's
  route table with request 169 at each routing call, where Rust's call
  asks the scope. The host replies with the table, or Unit when the
  scope has no routes, and the call runs again with the reply on top of
  the stack. A plan without that byte carries its table, or none, after
  the type field counts and never asks (the replay and the shared API).
  Rust asks one to four times in one call; K asks once.
- Request 167 borrows the top string and the scope’s route metadata.
  ce_resolve in the second K module returns the canonical URL or raw
  fallback. The resumed instruction consumes this once. For request
  161 the host can invoke ce_delegate repeatedly on that live frame.
  Words 17 through 19 hold the delegated phase, instruction and operand.
  A delegated operation can issue its own requests before yielding 168.
- Word 20 counts copy metadata at the far end of the word loan. K
  traces a copied span to its original handle with ce_origin, even
  when two inputs have equal bytes. Short 17-word jobs support the
  original value-only replay protocol. A 22-word job uses the full PC
  array and reserves word 21 for a delegated handler's own PC.
- Before dispatch, ce_rebase saves the live words. CE_SPACE asks for
  more byte or temporary storage. CE_WORDS asks for a larger stack,
  local, callback and handle loan. Restore the saved state and call
  ce_rebase on the saved words to relocate them. Retry the same reply.
  Earlier effects have already completed. The heap is append-only and
  restoring the cursor discards unpublished bytes.

For value validation and untyped serialization, retry CE_WORDS with a
larger word loan. The 64-level budget applies to measured values in
the evaluator. Serialization and type validation use growable scratch.
The live trap protocol uses four u64 words for the leaf and each
context row. Word 1 holds the whole PC or slot. A nonfinite source
argument uses code 25 for an absent PC and 21 for a present PC. Word 3
holds the argument index, arity or other detail. Reader and question
rows preserve full indices. K selects whether a request prints an inner
Debug value or needs a plan name. Only the latter requires indexing
the corresponding plan table. The compact replay importer converts
historical split PCs to these rows.

## Accounting

All 11 source files (4,575 lines) have K counterparts. The three Rust
test files (610 lines) are replayed. Counts follow `wc -l`. All 14 rows have rung 3 integration evidence. See
coverage.csv and evidence.json for the per-file and per-run detail.

The adapter projects private fields from a scratch copy of the route
dependency with data visibility widened. The reference uses its
unmodified dependency. The evaluator adapter forwards operations to
K and provides Rust symbols for existing linked literals. The shim
owns borrowed buffers, values and the host’s Scope implementations.

The oracle has 2,138 script, source and manifest lines. The adapter
has 2,357 lines, including supplemental tests. check.sh adds 35 lines.
The two lockfiles add 1,608 and 1,627 lines. These `wc -l` counts exclude
the 275,521-byte compressed corpus, generated files and the copied original test bodies. All scaffolding
is excluded from the ported source count.
