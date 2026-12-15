# Web events port

The lane covers 13 files and 3,675 Rust lines. Shipping Rust stays in
place. The linked publisher still uses substantial Rust outside the
two press implementations. No review was convened under the lane rules.

| Highest evidence | Status | Files | Rust lines |
|---|---|---:|---:|
| 2 | Complete press modules | 2 | 108 |
| 2 | Partial source modules | 6 | 1,988 |
| 0 | Replayed test files | 3 | 267 |
| 0 | Partially replayed test files | 2 | 1,312 |

No rows stop at rung 1 or reach rungs 3 or 4. Every source row passed
Lean and has differential evidence for the behavior named in coverage.csv.
Line counts are the size of the source files, not a measure of how many
lines have been replaced.

## Differential checks

The Rust oracle regenerated 1,867 observations byte for byte.
The 1,893 checks including hand-written boundary cases passed in
optimized native, ASan/UBSan, Pilot and wasm32. Two additional joined
census consumers passed on the same four paths. Lean approved 702
of 938 sites on each target. The other 236 retain runtime checks.
The embed, facts and events join passed both targets with 1,776
approved and 783 retained.

The final sampled mutation sweeps rejected 648 of 656 faults across 17
files. The ledger explains eight equivalent changes. The binding check
rejected 31 early returns. The four generated comparisons each matched
Rust on a million inputs and caught the corresponding skipped call.
These checks sample behavior and do not cover the whole publisher.

## Linked checks

| Unchanged Rust tests | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Four assigned integration targets, including hourly cases | 32 | 4 | 0 |
| Command unit cases including both popover tests | 9 | 0 | 0 |
| Native controls | 49 | 0 | 0 |
| exact-web-routes-check | 86 | 5 | 21 |
| Full exact-static-web run before the last press changes | 1,041 | 43 | 250 |

Counts overlap. The assigned hourly subset alone passed two and failed
two. Of 36 assigned integration test threads, 31 called the K bindings.
Both dialog targets and dynamic controls reached K in every case.
The draft engine and synthetic growth tests, loopback assertion, engine
scroll case and synthetic reach check bypass the event implementation.
No input or acceptance bound was changed.

## Remaining work

The assigned failure set consists of draft.raw at 7,138 bytes against
6,916 and three publication comparisons. The five dependent failures
concern two missing publication records, a split byte delta, a keyboard
fixture and the tabs source ceiling. See oracle/failures for the
original output, including missing playwright-core in the web run.
The full group join fails on duplicate dg_boundary in records, including
in the control that omits events.

Full command, event and focus ownership still needs coordinated
expression, idref, region and census publication state. Destructive ink
depends on the Rust snapshot and traversal. Shortcuts and tooltip
policies still depend on Rust manifest shape, storage and diagnostics.
The six partial rows identify the remaining work by file. See NOTES.md
for the consumer contract and research.md for the measurement limits.
The disposition benchmark alone cannot establish publication parity.

## Controls and handoff

Stock Rust reproduced the 43 web, five dependent and four assigned
failures by name and panic location. Each control selected only the
failing cases. The 89 publication-change lines and the draft size line
in the assigned run also matched after sorting. This isolates existing
failures but cannot rule out other changes in output. The report step
exits nonzero for web, dependent, assigned and hourly. See evidence.json
for counts, linked calls, command lines and controls.

The latest 15 paired samples put median K disposition time 20.0% below
Rust, with order-statistic bounds of 12.3% to 28.1% below. The Rust
control shifted by 0.81%. The process peaked at 2,523,136 bytes and the
native archive was 340,728 bytes. The timed loop allocates no heap
storage. Measure publication again once the shared owners are available.

The repository check exceeded its 60-second budget during reference
checking, including on retry. All four components passed separately.
Budgets covered seven categories, all 22 caps tests passed, issue
format passed and the reference check found zero errors in 1,978
references across 299 LLP documents. See oracle/repository-checks.txt
and oracle/failures/repository-retry.txt.

Resolve the records duplicate and agree on the action-expression
result in NOTES.md before integrating the remaining owners. Repeat
the full publisher and dependent checks with those providers and
working browser fixtures. Keep the pinned tests and acceptance bounds.
