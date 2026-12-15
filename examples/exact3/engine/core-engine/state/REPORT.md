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
Laser 378c10b8 verified and built 176 functions for native64 and wasm32.
Lean approved 724 sites and left 358 residual sites per target. A fresh
scratch copy also built both targets without a Rust tree or preconfigured
lane caches. Source pins and commands are in evidence.json.

| Suite | Rust observations | Tests per mode | Targeted faults refused |
| --- | ---: | ---: | ---: |
| Clock clamp | 56 | 7 | 2 |
| Refusals | 142 | 150 | 7 |
| Journal | 39 | 44 | 4 |
| Engine state | 67 | 81 | 9 |
| Clock and carrier | 46 | 39 | 6 |
| Total | 350 | 321 | 28 |

All 321 tests passed on optimized native, forced ASan/UBSan, Pilot and
wasm32. All 28 targeted faults failed a value test. The native K Unicode
classifier matched Rust for all 1,112,064 scalar values. The 11 scaled
measurements had zero differences from libm 0.2.16 and Linux platform
math, comparing NaNs by class and all other results by bits.

The separate kmutate audit used seed 1 and 40 faults per implementation.
159 of 160 were refused, with zero timeouts. All 40 were refused in each
of clock_arm, refusal and state. For journal the sole survivor compares
equal offsets one step earlier. A missing value already fails before any
prefix bytes are written. See oracle/mutations.tsv and mutation-survivors.tsv.

The repository gate passed all four checks, including 22 budget tests.
Ten pairs of 458,752 calls to the live clock clamp gave medians of
1.294 ms Rust and 1.904 ms K. The combined benchmark used 2,376 KiB peak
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

The four failures report `lake build: No such file or directory (os error 2)`.
The reference interpreter requires Lake and Lean 4.36.0. Their installation
is outside lane permissions. The scratch fixture was restored and checked
against the original. Apple host callbacks were exercised as K request and
completion tests on Linux. A native AppKit runtime was unavailable.

At integration revision 57ddbe47c, `./check.sh combined` fails on the
window group's missing text path. Fixing that path alone exposes a
duplicate BASE_HEX. With the separate dependency selection in NOTES.md,
`./check.sh combined --vendors` built all 1,147 functions on both
targets with 6,656 approved and 7,312 residual sites each. The native
record import and FIFO wrap probe passed all three native modes.
`./check.sh ring-worker` linked this archive to the lead's FIFO and
grant transforms and passed all 41 worker tests again. These diagnostic
results are in oracle/combined.json.

## Remaining work

The reference owner needs to refresh the external Links fixture and
provide the Lean reference toolchain before the unchanged suites can
pass. The lead owns the shared manifests, dependency settings and
duplicate coverage rows listed in NOTES.md. Rerun the default and
combined checks after those changes. Only the state group directory
changed in the checkout apart from the required integration merges.
