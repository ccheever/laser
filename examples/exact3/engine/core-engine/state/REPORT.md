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

`./check.sh` exits 1. The stock and adapter-backed contract builds both
exit 101 with the same error.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

| Adapter-backed suite | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| exact-engine-worker | 41 | 0 | 0 |
| exact-core-engine library | 89 | 0 | 4 |
| 19 engine integration targets on original fixtures | 155 | 4 | 2 |
| Contract target with regenerated fixture, diagnostic only | 78 | 0 | 0 |

The four failures require Lake. The Rust oracle reports
`lake build: No such file or directory (os error 2)`. See BLOCKERS.md
for the affected cases. Neither the generated fixture nor the partial
adapter qualifies the group for rung 3. The fixture is restored after
the diagnostic. Logs stay under `$CARGO_TARGET_DIR/ce-state`.

The remaining ownership work needs the live session, data, input and
publication interfaces, plus the nested external Debug formatters.
Only the state directory changed in the Laser checkout. No upstream
Rust file, compiler, sibling group or shared declaration was edited.
