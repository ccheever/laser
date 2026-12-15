# Independent audit response

[Coverage](coverage.csv) retains three partial sources at rung 2 and
one untouched test file at rung 0. [Evidence](evidence.json) records
the host, reference, compiler, Rust version, commands and outcomes.
The independent audit found no incorrect unmutated answer. Its three
findings concerned what the checks could establish.

## F1 · Same-bucket route keys

The private table compares the full key. The old corpus never made the
last byte decisive. I added the reviewer's `/p/:slug` fixture to
[the Rust harvest](oracle/harvest_pages.rs). The pinned compiler admits
`ek` and `e0` together. Adding either `EK` or `E0` produces
`route-pages-duplicate`. The six new claims also check the existing
owner on a collision with a different route.

I replayed the expanded route tests with the final-byte comparison
removed. The seeded edit passed 191 of 192 checks and failed
`test_cli_page_claims`. Restoring the comparison passed all 192.
The full check retains this as `mutant_claim_last_byte`. Canonical
paths here begin with a slash, so `mutant_claim_first_byte` has a
separate private-state test with a corrupted stored first byte.
[The generator](oracle/generated.rs) also chooses equal-length pairs
by bucket and compares six successive claims with Rust canonicalization,
ICU folding and a map indexed by the whole key. The bucket hash only
selects inputs. A hit on the earlier entry has to traverse the chain.

## F2 · Runtime calls in the adapted suite

[The suite harness](oracle/suites.py) still runs both unmodified test
suites with the same Cargo arguments. Equal failed names cannot show
that a test exercised the adapter. [Runtime instrumentation](oracle/runtime.py)
now records each binding only after its FFI call returns a successful
status. The full run and every focused process have fresh directories.
The controls reuse the executables printed by Cargo. Each exact test
must pass on stock and adapted runs, pass in isolation and record the
required K returns. Every isolated return must also appear in the
full adapted run.

For each binding reached by these tests a second process returns a
marked error before that call. The control requires the specific
omission marker, one failed test, nonzero exit and no success record
for the omitted binding. The separate differential control returns
a default value from each generated binding in turn and requires a
comparison panic. Neither control changes the reference tests.

## F3 · Repository gate

`./check.sh gate` runs `npm run check` at the checkout root with
offline npm settings. The default check runs it after the suites,
including when Cargo reports failing tests. The `repository_gate`
entry stores the command, working directory, exit status and output
tail. Missing the success message or a nonzero exit fails the check.
The full output stays in `$CARGO_TARGET_DIR/assertions/repository_gate.log`.

## Dependencies and further work

All six base files match snapshot 006. The four older core evaluator
files were refreshed. Their joined declarations were unchanged.
The committed Debug ranges are compared with the pinned Rust table.
`./check.sh k` builds directly from committed K and replays the
committed corpus without consulting a Rust source tree.

K now checks bare, member and API names and collects distinct sorted
references from tagged expression events. The CLI uses the lowerer's
K selector for pure route pages. Rust still supplies the syntax walk,
source graph, query JSON, checked expression lowering, VM and route
table. Scenario wrappers still require Rust analysis, compilation and
recomputation. A directly invoked syntax formatter and other driver
tests prevent complete K replay of the test file. See the [provider
probes](repro/README.md) for the interface checks.
