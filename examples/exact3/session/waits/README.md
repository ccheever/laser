# Session waits

Interface for the five paths in [coverage.csv](coverage.csv). The caller lends
UTF-8 bytes and scalar tables for one synchronous step. K checks bounds before
publishing. A refused wait preserves the reader's checkpoint. No step writes
to the app, engine or journal.

| Rust in session/src | K entry | State and publication |
|---|---|---|
| condition::compile, compile_checked, operands | ses_wait_read, ses_wait_source, ses_wait_probe, ses_wait_prepare, ses_wait_shape, ses_wait_operands, ses_wait_augment, ses_compile_wait, ses_wait_resolve, ses_wait_admit, ses_wait_freeze | Wait owns the expression, probe, operand spans, declaration names and augmented text. Publish the observation only after type, schema and path checks. Discard failed candidates. |
| condition::values | ses_values | Check the wait variant before using the answer. Preserve successful ordered results or qualify the failure with the expression. |
| condition::evaluate | ses_evaluate | Evaluate a fresh answer for the retained observation. Return the last value and comparison detail on success or miss. |
| condition::observation | ses_observation | K owns formatting and exact truth recognition. The caller receives the published bytes. |
| condition::presented | ses_presented | Borrow SesRevisions, wanted and host mode. Compare the presentation revision and report all four counters. |
| observed::paths, derive | ses_wait_paths, ses_wait_derive | K owns a work stack, visited set and sorted unique slot names. Publish all paths together or the first refusal. |
| observed::observed, ObservedScope | ses_observed, ses_wait_next, ses_wait_handles, ses_wait_loan, ses_wait_scope, ses_wait_execute, ses_wait_result | K binds slots to first matching paths, requests fresh decodes, lowerings, routes and executions, checks the first value and orders the output. Scratch dies on return. |

## Publication and ownership

The K routines are synchronous. For the group interface and retry rules
see [NOTES](NOTES.md). Use one immutable snapshot throughout a call.
The resident owns the final observation until refusal, timeout, success
or close. The current adapter retains this storage as Rust Until::State.
K issues a read of app.contract into one borrowed SesRequest row.
It validates the pending operation and the completion identity, status
and byte count against that row, then publishes one immutable region with SesObservation
offsets. The host supplies a fresh session identity and calls std::fs::read.
K validates the file bytes and returns the invalid UTF-8 diagnostic
before the adapter borrows them as a string.
The bridge calls Rust contract_syntax::parse twice and
contract::compile_path_source once. K validates the probe before the
app parse and carries both operand ranges in a SesWaitDraft row.
K selects the insertion line, builds the augmented text and packed name
table, rejects collisions and resolves the derive kind. The path walk
borrows this same table without a Rust list of temporary strings.
Only the final Until projection converts it into owned strings. The K Plan codec encodes and decodes each wait image. Rust projects
typed rows between that codec, the compiler and the evaluator. Other
callers of exact-plan retain their ordinary Rust API.

Each string table contains N+1 little-endian u32 byte offsets followed
by UTF-8 bytes. The first offset includes the header. Each derive row
contains bytecode offset and length, owner or u32::MAX, unsettled bit
and type index. Names and slot indices stay local to their input table.
K allocates the lookup work list, visited bits and sorted path indices.
The adapter supplies output buffers and holds dense pools of Value,
Rc and route objects for the lifetime of a single evaluation. K owns
the mapping of slots, executable derives and the optional router to
these loans. Slot zero in the value pool is Unit. A zero executable
or route handle means absent. Routes are validated, indexed and
resolved by K core-route. The bridge projects fields and Rust error
variants, then drops the loans on return.

For a new scope call ses_observed once. Pass the resulting bindings,
the same counts and the number of completed operations to ses_wait_next.
Its upper word requests 1 Unit, 2 decode by answer index, 3 lower by
derive index, 4 build routes or 5 execute by observation index. Zero
publishes the whole answer. Six rejects a step past the end. On a
failure drop unpublished results and the scope. The K observation codec
checks the schema and value constraints. The K evaluator lowers and runs
the bytecode, then writes untyped JSON. The handler and route callbacks
use the evaluator's existing host interface.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.
Use a private Cargo target for one reference tree. For the full run
also set RUST_TREE to the Exact3 checkout, EXACT3_PIN and K_PIN to
the selected commits and RUSTUP_TOOLCHAIN to the pinned Rust version.
The runner uses Python 3, Node, Clang, Cargo, rustc and kmutate.

* `./check.sh build` needs no Rust tree. It checks every base copy
  against snapshot 007, builds four archives and checks every named
  test in the version 2 report for native O3, sanitizers and Pilot.
  Node runs the same tests on wasm32 plus four iOS argv checks.
  The latter cannot run the dedicated simulator case.
* `./check.sh mutations` checks the [pinned sample](oracle/mutation-pins.json)
  against the compiler pin, sources, shared and vendored files, replay
  scripts, tests, vectors and ledger. A changed input triggers a fresh
  sample with seed 41, up to 40 faults per file and two jobs. Direct
  K tests run first. An accepted edit also gets the full mutation replay.
  The two audit sets and [equivalent changes](mutation-survivors.tsv)
  have a separate targeted replay.
* `./check.sh` includes both gates, fresh Rust vector comparisons,
  generated inputs, adapter controls and unfiltered Cargo tests of
  exact-session and exact-session-host-engine. It also runs the two
  ignored web wait tests. Success requires matching the complete
  [control](oracle/stock.json), including each failing test name.
  [Evidence](evidence.json) separates `matches_stock` from `passed_gate`.
  Only a successful Rust suite qualifies for rung 3. Cargo logs and
  generated bindings stay under CARGO_TARGET_DIR/waits.
* `./check.sh stock` runs the same Cargo checks on the control and
  returns the Cargo status. Neither suite installs packages. The web
  tests use the package already in the checkout or the same version
  from Bun's local cache.
* `./check.sh bench` prints raw paired samples for 20,000 presentation
  decisions per batch, including full diagnostic construction and
  alternating order. See [the raw pairs](oracle/samples.csv).

The generated Rust comparison uses two executables. The original writes
the ordered answers for derive lookup, paths and observed. The adapted
executable checks each answer, including every refusal, against that file.
An independent counter measures each generator. The table corruption
checks cover private invariants. They are separate from Rust lookup
comparisons. Float comparisons use NaN class and otherwise compare bits,
including signed zero. A third executable injects early returns and Rust
substitutions. It also changes successful K results in the generated
bindings and requires the public answers to change. A control that
discards those results recovers the original answers at the same call counts.
See [the audit response](AUDIT-RESPONSE.md) for what each fault proves.

The five implementation files contain 642 K lines. Scaffolding includes
443 Rust lines in oracle/adapter, 96 lines for the route projection and
1,035 other Rust lines including the 88-line measurement harness. There
are 1,154 Python lines, 41 JavaScript lines and 488 K test lines. The
unchanged observation adapter has 200 lines. The scratch evaluator bridge
has 1,772 lines including the route projection. The Plan projection has
1,261 lines across its five modules and six lines appended to the pool
module. These counts exclude compiler bindings. No harness or vendor
lines count towards the five Rust paths.
