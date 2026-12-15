# Scalar math audit response

The arithmetic in all twelve K files is unchanged. The Linux reviewer
reported 254,572,885,828 optimized comparisons against libm 0.2.16
and Rust std with no numeric or NaN-class disagreement. The changes
here address reproducibility and missing tests. The local reruns below
used macOS arm64. Linux results are attributed to the original audit.
I could not run the revised checkout on Linux from this lane.

## F1. Offline check and architecture-dependent tests

The audit hit `error: no matching package named no-panic found`.
[The overlay](oracle/adapter/overlay.py) now removes that dev dependency
from the two disposable manifests and regenerates their lockfiles
offline. Its only use requires the disabled `assert_no_panic` cfg.
Upstream tests are intact. Cargo resolves the original reference
through the locked [oracle package](oracle/Cargo.toml). No dependency
directory layout or prebuilt library is assumed.

The harvest supplies the expected unit count for the adapter with a
floor of 115. The reviewer saw 116 on x86-64. The original Linux
`sqrt-all` failure at `sqrtf(0x80000001)`, the 35 affected replay
entries and the 31 failed public adapter tests all used raw NaN
comparisons. They use the F2 rule now.

I ran `./check.sh` unedited in a new copy with no previous evidence,
no lane variables or build caches, EXACT3_BASE as tree fallback,
offline Cargo and only the cached libm archive and index. The harvest
passed 115 tests and captured 5,199 calls. Through the K adapter,
115 libm unit tests, 1 doctest, all 60 public replay tests
(48,003 calls), 22 exact-color and 18 exact-game-math tests passed.
The ignored game square-root test ran separately in release mode
over 4,294,967,296 inputs. The independent optimized comparison
against libm::sqrtf covered the same number of input words.

## F2. One NaN rule

A pair of NaNs compares equal. All other pairs require identical
bits. For the original failure Linux libm gave 0xffc00000 and K
gave 0x7fc00000. The [README](README.md) describes K's operand
selection, signs, quieting and payload handling. This is a comparison
rule only. Neither implementation is changed to canonicalize its output.

The Rust driver checks this in the edge, random, exhaustive and forced
comparisons. The benchmark normalizes NaNs for its checksum. K replay,
Pilot shards, Wasm batches, frozen fixtures and public adapter tests
apply the same rule to their own outputs. The platform survey keeps
raw word differences separately. `test_probe_nan_class` checks opposite
NaN signs and payloads, and rejects NaN versus infinity and both
directions of a signed-zero mismatch.

I also ran a scratch control with the sign flipped on every expected
NaN (11,096 raw records including 9,516 libm records). All 333 K
replay tests passed on the four paths, as did the 60 public adapter
tests. In that copy I then changed the expected result of sqrt(+0)
to negative zero and of sqrtf(0x80000001) to zero. Only the two
affected tests failed, as intended.

```
test replay_sqrt ... FAILED
test replay_sqrtf ... FAILED
test result: FAILED. 58 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out
```

## F3. Missing mutation tests

[The Rust generator](oracle/edges.rs) includes all six counterexamples.
The default command applies each [audit edit](oracle/audit.tsv) in
isolation and requires a failed Pilot assertion on the Rust replay.
All six were refused, including m3, m8 and m13b which had survived the
long stream. For m13b the last bit of the low part of π/2 changes the
tangent from 0x447921ce to 0x447921cd.

| Edit | Decision or term | Input words in call order |
|---|---|---|
| m3 | atan2f ratio at the exponent gap | cb800000, 3e800000 |
| m4 | sinf large-angle diagonal | 5b934bde |
| m7 | tan polynomial coefficient | 42f938db8e9b7fcf |
| m8 | sin reduction after losing 17 bits | 40f8ac3800000000 |
| m12 | log1p correction at exponent 53 | 4343109520000005 |
| m13b | tanf low part of π/2 | 4d40c197, also tested with the sign bit set |

I also ran `kmutate` once per implementation file using the [native
test command](oracle/mutate.py) in each copy. This was a sample of
40 edits per file with the default seed. No timeout. The initial
column records each file's first scan while the suite was growing.
The second column counts accepted edits subsequently caught by
Rust vectors or private tests. The last column counts equivalent
changes, with a reason per edit in [mutation-survivors.tsv](mutation-survivors.tsv).

| K file | Initially refused | Newly refused | Equivalent |
|---|---:|---:|---:|
| binary.lsrk | 35 | 3 | 2 |
| cube.lsrk | 28 | 11 | 1 |
| elementary.lsrk | 26 | 14 | 0 |
| fused.lsrk | 33 | 7 | 0 |
| integral.lsrk | 32 | 5 | 3 |
| logarithm.lsrk | 29 | 9 | 2 |
| power.lsrk | 32 | 5 | 3 |
| remainder.lsrk | 28 | 10 | 2 |
| roots.lsrk | 27 | 10 | 3 |
| selection.lsrk | 39 | 0 | 1 |
| single.lsrk | 24 | 14 | 2 |
| trig.lsrk | 26 | 12 | 2 |
| **Total** | **359** | **100** | **21** |

The final frozen corpus contains 56,657 records including repetitions.
The [103 substitutions](oracle/recheck.tsv) cover those 100 survivors
plus both possible operator positions on power line 125, roots line 69
and single line 528. A clean baseline passed and each substitution
failed. The [branch tests](oracle/guards.tsv) execute the K prefix
and predicate on both sides and tag their continuations. This observes
a decision even when both paths round to the same word. These tests
depend on source line numbers.

The audit also mentioned six changes for which it found no output
difference. A separate [set of six substitutions](oracle/intermediates.tsv)
checks P5 (m1), LG4 (m2), the compensated overflow tie (m6),
the k=22 path (m11) and both cube-root seeds (m14). Each failed its
intermediate check. The remaining edit m13 denotes the same binary64
constant. The adjacent representable value is covered by m13b.
Run `python3 oracle/recheck.py` to repeat both sets.

## F4. Compiler and measurements

The new [check evidence](evidence.json) and [stream evidence](volume.json)
use `2f0700f0c59dbe568fb89bcc0548a577065dcede` and `rustc 1.100.1 (20ddd0171 2026-11-25)`.
The original mutation scan used the reviewer's compiler 378c10b8.
After the pin changed I repeated the offline check, both NaN controls,
both standalone K builds, all 109 mutation replays, the benchmark,
the platform smoke test, and the Pilot and volume runs. The Lean counts
and all platform differences stayed the same.
The stream validator checks both source pins, toolchain, host, NaN
policy and joined K source against the default run, and requires
complete counts, Wasm completions and contiguous Pilot ranges.

- Lean approved 226 sites on each target with 123 residual checks.
- 36,784 distinct vectors in 333 tests and 89 private tests passed
  optimized native, ASan/UBSan, Pilot and Wasm. The 76 entry mutations
  were refused separately from the six audit cases.
- Optimized native, forced-checks ASan/UBSan and Wasm each matched
  200,000,000 Rust results per entry, 15,200,000,000 per target.
- Pilot matched 65,536 seeded results per entry, 4,980,736 total.
  Its 5,000,000-step per-test limit requires sharding. At the observed
  rate the full stream would take about 19.9 days serially excluding
  generation. The remaining 199,934,464 per entry are unverified on
  Pilot. The README gives the continuation command.

## F5. Compiler checks

The audit reported no silent defect. Binary32 arithmetic uses typed
locals for constants. The production sources have no `eq_at` or
arena dependency. Both target builds and the cross-engine replays
exercise the same committed K, including all three embedded tables.
I also built both targets from just the joined K with RUST_TREE and
EXACT3_BASE unset.

## F6. Ownership and failure

K owns each calculation and its stack temporaries. The caller supplies
value arguments and receives the result. There is no allocation or
shared state. The adapter replaces all 60 scoped public bodies with
runtime K calls and unwraps their results. Private upstream helpers
remain available to the upstream tests. Extreme remainder ratios,
minimum signed exponents, fused cancellation and domain errors are
among the replay inputs. The checked stream reported no trap or
sanitizer failure.

## F7. Scope and platform behavior

A Rust-tree search for `\b(sinh|cosh|scalbn|ldexp)f?\b` found only
two strings in js/admit and two comments in game/clips. There are
no calls to port. The [coverage rows](coverage.csv) name the K
dependencies and the comparison rule. All 60 libm entries are
complete at rung 3. All 16 std-only entries are complete at rung 2.
An overlay of libm cannot intercept inherent Rust primitive methods.

The [platform tables](README.md#measurements) distinguish the macOS
symbol comparison, the reviewer's Linux C-symbol counts and the
reviewer's glibc 2.39 Rust std measurements. For
`powf(0x3f7ffff7, 0xcd0c9090)` libm and K give infinity while
the reviewer's platform gives 0x788669a8. With inputs 0x3f7ffff5
and 0x4d0fed32 the corresponding answers are zero and 0x0000004c.
Both pairs are now replayed against libm.
