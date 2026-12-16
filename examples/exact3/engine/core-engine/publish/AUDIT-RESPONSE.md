# Publication audit response

The audited base is 03cc742837. The checks used compiler 3214567e
and Exact3 fa6a2bcc0b30 on macOS arm64. The complete pins and source
digest are in [evidence.json](evidence.json). The six files remain
at rung 2. Both production files remain partial.

## G-1. A regression check that can pass

`./check.sh` runs the untouched stock contract, the aggregate
adapted engine and its contract target separately. The only known
failure is E0063 at core-link/tests/fixtures/body.expr line 1,
column 1. The initializer of Links omits clipboard. All three
invocations must agree on exit code, errors, diagnostics, failed
tests and failed targets. Other binaries run individually after the
aggregate build stops. The regression gate passed with no new
failures. The independent rung 3 flag remains false.

The gate rejected six changes to the results, including an extra
failed test, a different target and a failure in another suite.
No fixture or original test was edited.

## G-2. Skipped and discarded K results

The installed adapter contains 98 call sites for 79 operations.
The check compares those statements and the complete consuming
functions with [sites.json](oracle/sites.json) and
[consumers.json](oracle/consumers.json). This includes cfg branches
and detects later shadowing of a correct call. The check also
reverses the test instrumentation and compares the result with the
compiler's original Rust bindings.

* Each call site was independently removed and its result discarded
  in source controls. Both sets of 98 were rejected before Cargo.
  Restoring a complete stock module was also rejected.
* The three substitutions from F1 and F2 were compiled separately
  using the relevant installed predicates and the actual Rust
  expressions. All passed the boolean comparisons. All were rejected
  by the source check. The delta substitution retained its successful
  K trace. The other two omitted take_revision or effect.
* Each operation returned early in a separate Rust test process.
  Each of the 79 positive cases reached the operation. All 79 faults
  reached the injected return and failed the selected Rust test.
  The executable uses a runtime selector per process.
* Another 79 independent rustc metadata builds called the binding
  and discarded its answer in favor of a typed Rust result supplier.
  All 79 changed bodies were rejected. These are structural controls.
  The stock engine has no one-for-one equivalent for internal queue
  and view operations. They are not 79 executions of the stock engine.
  The unmodified stock comparisons run separately.
* `./check.sh projection` then `./check.sh answers` exercised three
  incorrect successful returns. The real K calls ran and the two original
  Rust assertions and the header guard failed. See [answers.json](answers.json).

The development capture exercises mark, forget and stamp. The
receipt probe covers generation, empty and reset. The cfg guard
probe checks take_revision and both effect branches. The full
drawing product remains outside this run.

## G-3. Surviving integrated K mutations

`./check.sh commands` then `./check.sh intmut` link each changed
K archive separately into a scratch engine. The six additional
library guards passed on the original build. M02 failed the receipt
with both identifiers wrong. M09 failed a change of zero sign alone.
M10 failed the repeated receipt with a newer revision in flight.
Each failed the expected assertion with exit 101. The test names
and outcomes are in [integrated-mutants.json](integrated-mutants.json).
The [mutation log](oracle/mutation/README.md) covers the independent
source sweeps and targeted replays. The ordering sample exposed
six edits. Four failed after adding probes within existing cases.
Two equivalent edits are explained in
[mutation-survivors.tsv](mutation-survivors.tsv). The updated K-only
and unit runs kept the same production digest, test count and Lean
totals as the full run.

## G-4. Scene matcher

The vendored row-pair matcher now matches the scene provider byte
for byte. The vendor check also verifies the engine collector and
compares base text with the newest snapshot by content. The added order.lsrk also matches 007. In the K
suite the matcher probe compares each completed lookup schedule
with a direct scene call, checking reads, work, pair count and the
pairs themselves. The extra scan uses separate workspace. The Rust
row-pair tests include the explicitly enabled benchmark.

## G-5. Malformed revisions

The new deferred-revision case failed on the original owner, with
231 of 232 passing. A malformed typed revision now remains queued
with its original bytes and offsets. Ordered reads hand it to
Snapshot. Multi-part fold preparation refuses the invalid span.
Malformed transport metadata still fails on admission.

`./check.sh commands` checks short roots, an invalid child offset,
invalid UTF-8 and an invalid text offset. Stock and adapted runs
agreed on all eight error strings from ordered application and the
isolated fold. See [commands.json](commands.json). The default
[span check](spans.json) retained and read back a million inputs.
The following two-part fold refused 683093 and accepted 316907.

## G-6. Checkout and evidence hygiene

No runner sources a lane file or embeds a lane path. Outputs go to
the caller's build directory. The K-only command uses a fresh
temporary directory even when concurrent copies share a parent.
A standalone copy sets CE_ENGINE_ROOT to the sibling provider
directory. The [README](README.md) gives the exact command.
The checked-in evidence files are snapshots copied after verification.

## Additional limits

The sorted-prefix insertion in covered headers took quadratic time
on descending input. K now traverses ascending or descending runs
directly and obtains the mixed permutation from base_sort64. The
header order test checks empty, equal, ascending, descending and
mixed input, including duplicate keys. The set difference reuses
the temporary permutation buffer. The [research notes](research.md)
describe the measurement boundary.

The matcher caps buffer growth at u32::MAX. A larger aggregate
packet still needs a segmented interface. Work charges defer
overflowing expressions to the original rustc arithmetic setting.
The comparison used all four combinations of overflow checks and
debug assertions. All 2400 results matched, including the counters
after a caught panic. See [overflow.json](overflow.json).

`./check.sh edges` compared node geometry equality and covered-header
sets against Rust on two seeds, one million inputs per operation per
seed. [All comparisons matched](edges.json). Geometry uses equality
and raw storage. No floating-point minimum or maximum is computed.
The Rust-owned payloads, typed operations and callback still needed
for the production rows are listed in [NOTES.md](NOTES.md).

## Prior recheck after the route and projection merge

The joined provider build now consumes K visit rows and URL spans
and finishes the projection epoch with the actual encoding outcome.
Its call manifest preserves every publication site. It adds four
route and projection sites and checks the adapted consumer bodies.
All 17 cases passed. Both incorrect successful results were rejected.
The complete 254-input K graph passed laser check. The lead has since
integrated the view bindings and shared header store.

## Covered headers

One K session now retains the live prefix across publication, scroll
and reset. The installed adapter calls five new view operations.
[The generated comparison](edges.json) covers two million stateful
updates and lookups. It compares membership after removals and resets
with Rust. The K suite exercises each short grant independently.
The [successful-answer probe](answers.json) calls header_update,
substitutes unchanged for changed and observes the expected failing
Rust assertion. The controller sweep uses the fixed controller and
pair cases first. The default check verifies its input stamp.
