# Scalar math audit response

The arithmetic in all twelve K files is unchanged. The Linux reviewer
reported 254,572,885,828 optimized comparisons against libm 0.2.16
and Rust std with no numeric or NaN-class disagreement. The changes
here address reproducibility and missing tests. The local reruns below
used macOS arm64. Linux results are attributed to the independent audits.

## Round 2

The second review covered `aa1a78cb3` on Linux x86-64. The reviewer
confirmed all 76 rows, found no incorrect result in the production K
and reproduced the prior check on a second, contention-free run.
I reproduced the three harness gaps on macOS arm64 and checked the
fixes with the current compiler. This lane has no Linux runner.

### R2-1. Third π/2 correction

The previous frozen test accepted the N3 mutation (`ex>49` changed to
`ex>50`) on all 56,657 records. At exactly 50 bits of cancellation the
change skips a correction. The three input words below now run through
the Rust oracle, K replay, frozen fixture and public adapter.

| Entry | Input | Rust and K | N3 in the review |
|---|---|---|---|
| cos | 411375a867ad0070 | bdf5ae2c7d42d2bd | bdf5ae2c7d42d2bc |
| sin | 411a817f1bf040a8 | bdfc0d8017ba639b | bdfc0d8017ba639c |
| tan | 41185b78ed289aa4 | 3dff9c9401ea316c | 3dff9c9401ea316d |

The [generator](oracle/edges.rs) also visits adjacent words on both
sides of the cutoff. [The branch test](oracle/guards.tsv) at trig
line 223 requires refinement for 411a817f1bf040a8 and skips it for
411a817f1bf040a9. The new [default mutation](oracle/audit.tsv)
requires separate Pilot failures for sin, cos, tan and sincos.
The frozen test now rejects N3 with this result.

```
case 34873, entry 40: 411a817f1bf040a8 0 0 expected bdfc0d8017ba639b got bdfc0d8017ba639c
```

### R2-2. Cargo and compiler diagnostics

I injected `    Blocking waiting for file lock on package cache` on
stderr before executing the real Cargo metadata command. The previous
runner reproduced the audit failure verbatim.

```
json.decoder.JSONDecodeError: Expecting value: line 1 column 5 (char 4)
```

[The runner](oracle/run.py) now captures stderr separately for Cargo
metadata and both JSON verifications. It saves diagnostics in the
run's scratch directory and reports errors on failure. With the line
injected before all three calls, the runner parsed all three JSON
outputs and harvested the full suite. CLI test diagnostics still reach
the assertions that check each mutation.

### R2-3. Prove that the adapter uses the K result

Before the change I disabled the body replacement in a scratch copy.
`./check.sh integrate` exited zero even though all 60 Rust bodies had
remained intact. [The adapter test](oracle/adapter/overlay.py) now
links those same public signatures against a separate K module that
returns a distinct finite word per entry and per sincos component.
All public vectors must return their corresponding marker. The
ordinary arithmetic comparison against unmodified libm runs separately.

The runner then seeds the bypass by restoring the unmodified Rust
sources in a disposable copy. It requires a named result mismatch
for every entry in the same tests. An unrelated build failure, panic
or missing test cannot satisfy the check. The linked adapter passed
all 60 routing tests. The deliberately restored bodies failed all 60.
Disabling body replacement externally now makes integration exit
nonzero at the routing check.

The first control run unexpectedly passed all 60 tests even after
restoring the sources. Cargo had reused the linked executable. The
runner now uses separate target directories for the harvest and each
routing build. It also checks test totals against the locally enabled
libm, color and game-math suites. The controls contribute no K coverage.

### Scope and reruns

The arithmetic still uses the twelve committed K files. The latest
published base snapshot (006) matches each file byte for byte.
This directory vendors no base files and has no STALE-BASE entry.
There are no partial or untouched rows. All 76 entries take scalar
words. There is no parser, serialization, thread or I/O work in the
adapter. Domain errors are IEEE values. The checks reject every trap
and every NaN versus number mismatch, including at the largest
remainder ratios and extreme signed exponents.

## F1. Offline check and architecture-dependent tests

The audit hit `error: no matching package named no-panic found`.
[The overlay](oracle/adapter/overlay.py) now removes that dev dependency
from the two disposable manifests and regenerates their lockfiles
offline. Its only use requires the disabled `assert_no_panic` cfg.
Upstream tests are intact. Cargo resolves the original reference
through the locked [oracle package](oracle/Cargo.toml). No dependency
directory layout or prebuilt library is assumed.

The harvest supplies the expected unit and doctest counts for the
adapter. The reviewer saw 116 unit tests on x86-64. The original Linux
`sqrt-all` failure at `sqrtf(0x80000001)`, the 35 affected replay
entries and the 31 failed public adapter tests all used raw NaN
comparisons. They use the F2 rule now.

I ran `./check.sh` unedited in a new copy with no previous evidence,
no lane variables or build caches, EXACT3_BASE as tree fallback,
offline Cargo and only the cached libm archive and index. The harvest
passed 115 tests and captured 5,199 calls. Through the K adapter,
115 libm unit tests, 1 doctest, all 60 public replay tests
(48,059 calls), 22 exact-color and 18 exact-game-math tests passed.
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

[The Rust generator](oracle/edges.rs) includes all six first-round counterexamples.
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

I reran `kmutate` once per implementation file on the current compiler.
Each unchanged copy passed the [native test command](oracle/mutate.py)
before the tool tried its 40 edits with the default seed. There were
no timeouts. The [equivalence table](mutation-survivors.tsv) explains
each survivor.

| File | Refused | Equivalent |
|---|---:|---:|
| binary.lsrk | 38 | 2 |
| cube.lsrk | 39 | 1 |
| elementary.lsrk | 40 | 0 |
| fused.lsrk | 40 | 0 |
| integral.lsrk | 37 | 3 |
| logarithm.lsrk | 37 | 3 |
| power.lsrk | 37 | 3 |
| remainder.lsrk | 38 | 2 |
| roots.lsrk | 37 | 3 |
| selection.lsrk | 39 | 1 |
| single.lsrk | 38 | 2 |
| trig.lsrk | 38 | 2 |
| **Total** | **458** | **22** |

One first-round classification needed correction. The tool reports
both strict comparisons on logarithm line 79 as the same edit. The
first-round replay changed the first one, which the tests refuse.
I changed each separately. Only the second survives because the
previous line has already returned for either signed zero.

The [frozen corpus](oracle/vectors.bin.gz) has 56,713 records with
repetitions. `python3 oracle/recheck.py` rejected all 117 edits,
including the [103 earlier substitutions](oracle/recheck.tsv),
six intermediate edits and [all eight new audit edits](oracle/round2.tsv).
These replays overlap the scan and are reported separately.
[Branch tests](oracle/guards.tsv) execute the K prefix and predicate
on both sides and tag the two continuations. That makes a decision
observable even when both paths round to the same word. The tables
refer to K source lines.

The first audit also mentioned six changes for which it found no output
difference. A separate [set of six substitutions](oracle/intermediates.tsv)
checks P5 (m1), LG4 (m2), the compensated overflow tie (m6),
the k=22 path (m11) and both cube-root seeds (m14). Each failed its
intermediate check. The remaining edit m13 denotes the same binary64
constant. The adjacent representable value is covered by m13b.

## F4. Compiler and measurements

The [check evidence](evidence.json) and [stream evidence](volume.json)
use `91ed8193ec878057442a32463ff2c33e4a7b57be` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`. The merged branch includes
compiler updates 4 and 5. I reran the offline suite, NaN controls,
standalone K builds, mutation tests, benchmark, platform smoke test,
Pilot and both native and Wasm streams. The Lean counts are unchanged.
The stream validator checks both source pins, toolchain, host, NaN
policy and joined K source against the default run, and requires
complete counts, Wasm completions and contiguous Pilot ranges.

- Lean approved 226 sites on each target with 123 residual checks.
- 36,819 distinct vectors in 333 tests and 89 private tests passed
  optimized native, ASan/UBSan, Pilot and Wasm. The 76 entry mutations
  were refused separately from the seven live audit edits in the default check.
- Optimized native, forced-checks ASan/UBSan and Wasm each matched
  200,000,000 Rust results per entry, 15,200,000,000 per target.
- Pilot matched 65,536 seeded results per entry, 4,980,736 total.
  The CLI now accepts a higher fuel budget. The synthetic counting
  test passed with 200 million steps. Actual differential shards
  took 505.283 seconds in Laser. At that rate a serial run would take
  about 17.8 days, excluding input generation. Pilot has yet to check
  the remaining 199,934,464 results per entry. The README gives the continuation command.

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
