# Engine state group

All four assigned Rust files have complete K implementations on the
shared row interface. All reached rung 2. Rung 3 remains blocked.
There are no test file assignments in this group.

| Highest rung | Files | Assigned Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 1,434 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Verification

The default check reharvested the Rust answers with rustc 1.100.1.
Laser 91ed8193 verified and built 175 functions for native64 and wasm32.
Lean approved 728 sites and left 345 residual sites per target. A fresh
scratch copy also built both targets without a Rust tree or preconfigured
lane caches. Source pins and commands are in evidence.json.

| Suite | Rust observations | Tests per mode | Targeted faults refused |
| --- | ---: | ---: | ---: |
| Clock clamp | 56 | 7 | 2 |
| Refusals | 151 | 159 | 8 |
| Journal | 41 | 48 | 5 |
| Engine state | 67 | 81 | 9 |
| Clock and carrier | 52 | 45 | 7 |
| Total | 367 | 340 | 31 |

All 340 tests passed on optimized native, forced ASan/UBSan, Pilot and
wasm32. All 31 targeted faults failed a value test. The native K Unicode
classifier matched Rust for all 1,112,064 scalar values. The 11 scaled
measurements had zero differences from libm 0.2.16 and Linux platform
math, comparing NaNs by class and all other results by bits.

[The default run](evidence.json) covered 339 tests per mode and
30 targeted faults.
The first journal mutation pass then exposed an unguarded switch to
scientific notation. A new test uses four output pairs from the same
Rust stream. The journal rerun covered 48 tests and five targeted
faults. The table reports [the complete subsequent replay](oracle/replay.json)
from a fresh build directory. Both runs used identical K implementation,
reference source and compiler hashes.

The native comparison matched one million generated Debug names,
one million navigation keys and one million journal values. The
single and batch writers both matched the stock evaluator. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the queue and carriage
return mutations, the depth 65 mismatch and the K arena fix.

The separate kmutate audit used seed 1 and 40 faults per implementation.
159 of 160 were refused, with zero timeouts. All 40 were refused in each
of clock_arm, refusal and state. For journal the sole survivor compares
equal offsets one step earlier. A missing value already fails before any
prefix bytes are written. See oracle/mutations.tsv and mutation-survivors.tsv.

The repository command `npm run check` exited 1 after 60.05 seconds.
It reported `ETIMEDOUT` and `Gate exceeded its 60-second budget.`
The prescribed individual runs passed the seven budget categories,
22 budget tests, issue format and reference checks. The reference
check covered 310 LLP documents and 2,121 references.
Ten pairs of 458,752 calls to the live clock clamp gave medians of
1.236 ms Rust and 1.719 ms K. The combined benchmark used 2,120 KiB peak
RSS. These measurements only describe the clamp workload.

## Integration

`./check.sh` exits 1. Both the stock and adapter-backed contract builds
exit 101 before the contract tests can run.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

| Adapter-backed suite | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| exact-engine-worker | 41 | 0 | 0 |
| exact-core-engine library | 89 | 0 | 4 |
| 19 engine integration targets with original fixtures | 155 | 4 | 2 |
| Contract with regenerated fixture, diagnostic only | 78 | 0 | 0 |

The adapter then matched all 311 engine observations in the fixed
harvest. The 56 clamp observations run separately. All 25 seeded
adapter bypasses were caught, with 19 changing output and six failing
the test.

The four original-fixture failures report `lake build: No such file or directory (os error 2)`.
The reference interpreter requires Lake and Lean 4.36.0. Their installation
is outside lane permissions. The scratch fixture was restored and checked
against the original. Apple host callbacks were exercised as K request and
completion tests on Linux. A native AppKit runtime was unavailable.

At integration revision 7ed7c602af the direct lead assembly built
all 1,779 functions on both targets with 10,803 approved and 6,757
residual sites each. The native record import and FIFO wrap test
passed in all three modes.
`./check.sh ring-worker` linked this archive to the lead's FIFO and
grant transforms and passed all 41 worker tests again. These diagnostic
results are in oracle/combined.json.

## Remaining work

Rung 3 requires a corrected Links fixture in the reference and an
environment with the pinned Lean reference toolchain. The independent
audit host had Lake and passed all 159 runnable tests in the other
19 targets. It reproduced the same contract compilation error. The earlier dependency and duplicate coverage warnings
are resolved. Only the state group directory changed in the checkout
apart from the required integration merges.
