# Engine state group

The four assigned files have passed differential checks. Only the journal
is complete on the K row interface. The other three contain Rust-owned
paths listed in [BLOCKERS.md](BLOCKERS.md). No dedicated test file belongs
to this group. Counts are assigned source lines, including unported work.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 1,434 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Checks

Both native64 and wasm32 verified with Lean and built in release mode.
The state join has 149 functions, 525 approved sites and 303 residual
sites on each target. Each row below passed on optimized native, forced
ASan/UBSan, Pilot and Wasm. Test counts include private state and misuse
tests. A test may check more than one observation.

| Suite | Rust observations | Tests per arm | Targeted faults refused |
| --- | ---: | ---: | ---: |
| Clock clamp | 56 | 7 | 2 |
| Refusals | 24 | 29 | 4 |
| Journal | 39 | 44 | 4 |
| Engine state | 62 | 72 | 5 |
| Clock and carrier | 42 | 29 | 4 |
| Total | 223 | 181 | 19 |

The locked Rust oracle reharvested all 167 non-clamp observations in a
scratch test module. The other 56 pairs also matched the native library
directly. Eight scaled metric results were bit-identical to libm and
the Linux platform (`ceilf`, zero differing results and zero maximum ULP).

The separate kmutate run used seed 1 and 40 mutations per file. There
were 157 refusals, zero timeouts and three equivalent survivors. These
results include mutations refused by the compiler. The 19 targeted faults
above required an actual failing K test. See [faults](oracle/mutations.tsv)
and [equivalence arguments](mutation-survivors.tsv).

The native sibling import and ring transfer probe passed on all three
arms. The unmodified lead assembly at 95645d51d failed its first
verification with 14 LSR0102 errors for six missing dependency names.
[The diagnostics](oracle/combined-errors.txt) and [lead notes](NOTES.md)
identify the omitted declarations. Including the reachable vendor
declarations from those groups in scratch let all 452 functions verify
and build on both targets, with 1,898 approved and 1,628 residual sites
each. See [the diagnostic build](oracle/combined.json). This leaves the
shared files unchanged.

The repository gate passed, including 22 budget tests. The optimized
clamp benchmark ran ten pairs of 458,752 calls. Median Rust and K times
were 1.554 and 2.175 ms. A separate measurement gave 2,204 KiB combined
peak RSS. See research.md for the control and limitations.

## Integration

The pinned stock contract target failed with E0063 in the links fixture.
The dependent exact-engine-worker passed all 41 tests. The engine
library tests are running. Fixture regeneration cannot count towards
rung 3. Logs stay under `$CARGO_TARGET_DIR/ce-state`.
