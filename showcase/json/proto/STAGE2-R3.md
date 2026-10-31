# JSON stage 2, round 3: grouped hand C and accumulated decimals

[observed] **Unverified diagnostic prototype**, Studio B, Apple M5 Ultra,
2026-10-31 UTC, lane `sc-json3`. Arm: **`p-stage2-r3`**.

[observed] **MISS: 1.520× simdjson stage 2** on the ten-file parity geometric
mean, including conversion, versus the pre-registered **≤1.3×** gate.
Grammar alone is **1.453×**. The two session means are **1.532× / 1.510×**.
Held out, one frozen-design session: **1.624×** on 20 accepted files.

[inferred] J6's stop applies: **stop JSON before a Laser port or any proof;
move the ladder to the decompressor**. The improvement over round 2 is real
in these measurements, but it does not meet this round's gate.

## Scope and design

[observed] Governing context: foundation is empty; the root LLP is Draft.
[LLP 0002.003.002 §5, J6](../../../llp/0002.003.002-json-showcase-record.research.md#5-round-2-and-the-second-panel)
assigns this last bounded experiment. The reviewed
[Astra](../../../llp/reviews/0002.003-validated-native-backend.json2.astra.md),
[Opus](../../../llp/reviews/0002.003-validated-native-backend.json2.opus.md) and
[Grok](../../../llp/reviews/0002.003-validated-native-backend.json2.grok.md)
seats, all of [round 2](STAGE2.md#round-2), the
[contract](../CONTRACT.md) and the [fragment](../../FRAGMENT.md#2-surface-ordinary-v0-laser-with-a-closed-execution-boundary)
were read before implementation. No proof, language extension, or producer
change is part of this experiment. All edits are under `showcase/json/`.

[observed] [grammar.c](stage2-r3/grammar.c) follows the transition structure of
simdjson 5.0.4's supplied `src/generic/stage2/json_iterator.h` and
`tape_builder.h`, expressed as structured loops. An object iteration reads a
key, colon, value and separator. An array iteration reads a value and
separator. Scalar dispatch is inline in those loops. Only a nonempty child
container interrupts a loop and pushes its parent continuation. Closing a
child resumes its parent's separator path. Empty containers emit both tape
events immediately, with no push; their opens still check the depth limit.
The outer dispatch runs at container transitions, rather than once per
structural entry. Every loop has an input/index bound or a fixed bound.

[observed] The caller supplies the unchanged 1,024-byte continuation stack.
The compact tape retains round 2's string and container layout. Integers
are written immediately as tag 7 or 8 followed by their final 64-bit value.
A float writes tag 9 and a placeholder payload, plus one **24-byte** record
in a separate caller-owned descriptor list. [stage2.h](stage2-r3/stage2.h)
records `u64 significand`, `u64 span`, `i32 exponent`, and `u32 target_flags`.
The last field packs `payload_index << 2 | truncated << 1 | negative`.
The canonical projection is unchanged, including key order and duplicates.

[observed] The ordinary grammar has no allocation. Its entry requires the
contract's successful exact lexical index, strictly increasing positions,
and `index[count] = n`. Existing `n+64` string storage, `n+2` u64 tape words,
and the 1,024 stack entries are reused. Additional float scratch has
`floor(n/3)+1` records: floating syntax needs at least three bytes per float.
Input, index, tape, strings, stack, descriptor scratch and result are disjoint;
only initialized output prefixes are observed. Indexing/allocation remains
outside serial timing. The full harness path still uses the existing scalar
indexer; its full timings are not the hybrid projection below.

[observed] [number.h](stage2-r3/number.h) checks RFC spelling and accumulates
the first 19 **significant** decimal digits into a u64 during that walk.
Leading zeros do not use precision. It counts every subsequent digit and
marks truncation, including omitted zero digits. Eight-digit classification
and accumulation use the supplied Arm64 `parse_eight_digits_unrolled`
64-bit load/multiply/shift sequence, with the existing
[MIT notice](LICENSE-MIT.simdjson). A word is consumed only when all eight
bytes lie before the token bound, so arbitrary padding cannot become digits.
Integers use the accumulated value, with an exact pre-append check for digit
20 and the signed lower bound. Floating overflow checks use decimal order;
only equality at order 309 walks the 309-digit overflow midpoint. There is
no second significand scan for ordinary or truncated floats.

[observed] [string.h](stage2-r3/string.h) retains the existing escapes,
surrogate pairing and UTF-8 encoding, with the unchanged
[`json_string_scan`](strings.s) ABI. The common unescaped path is inline;
escape decoding is a direct static helper. It does not walk whitespace after
the closing quote. [inferred] This is sound under the exact lexical-index
precondition: a subsequent scalar/operator is exposed by the index and the
container/root separator check rejects it. The differential and exhaustive
small-fixture mutations exercise this composition; they are not a proof.

## Fragment checklist

[observed] The normal `json_stage2_r3` call closure uses the constructs below.
[inferred] The right column is the intended mapping to
[FRAGMENT.md §§2–4](../../FRAGMENT.md#2-surface-ordinary-v0-laser-with-a-closed-execution-boundary),
not evidence that a Laser port has checked or retained this speed.

| C construct used | Fragment construct |
|---|---|
| Scalar bool/u8/u32/u64/i32/i64/size locals and flat counts/decimal records | Admitted integer kinds, scalar locals and flat value records (§2) |
| `while`, bounded `for`, nearest `break`/`continue`, early `return` | Structured loops with explicit invariants/ranks and nearest exits (§2) |
| Scalar conditionals and small integer mode constants | `if`/`else`, scalar literal `match` (§2) |
| Direct nonrecursive static helpers | Acyclic monomorphic calls; inline paths can be spelled as caller blocks (§2) |
| Borrowed source/index and disjoint writable tape/strings/stack/float scratch | Parameter-only views/List borrows and root `inout` places (§2) |
| Fixed 1,024-entry continuation stack and scalar depth | Caller scratch; explicit initialized-prefix and capacity facts (§2) |
| Unsigned SWAR multiply/add/subtract/bitwise/shift, signed exponent arithmetic | `wrapping_*` for intentional SWAR overflow; checked bounded arithmetic otherwise (§§2–3) |
| `memcpy` spelling of an unaligned 8-byte load | Eight byte loads plus shifts/ORs in ordinary source; scalar load in lowering (§§2–3) |
| Immutable 309-byte midpoint table | Scalar literal match and its checked literal-pool elaboration (§4) |
| `restrict`, scalar casts and C inlining hints | Disjoint borrow preconditions, safe conversions, explicit source blocks/calls (§2) |
| External string-copy leaf | Existing named vector-leaf boundary; ABI unchanged |

[observed] There are no gotos, indirect calls, recursion, VLAs, `alloca`,
heap calls or vector intrinsics in the grammar. The grammar object is built
with `-mgeneral-regs-only`; instruction inspection finds no vector-register
use, including record copies. Its only undefined symbol is
`json_string_scan`. The host converter, directed-test bridge and replay
instrumentation are outside this closure. Ordinary C stack frames are not
constant-SP word-code evidence; a port must place frames/spills in caller
scratch as the fragment specifies.

## Decimal boundary for a later independent specification

[observed] Floats are converted by a **separate pass over the descriptor
list**, after a successful grammar return. The named host pass
[`json_r3_convert`](stage2-r3/convert.cpp) calls its static
`json_r3_decimal` helper. It uses the archive's
`simdjson/internal/fast_float.h` Clinger fast path, then
`simdjson_fast_float::compute_float<binary_format<double>>` and `to_float`
(Eisel–Lemire). It calls the existing bounded
`simdjson::internal::from_chars(first,end)` **only if truncation is set or
Eisel–Lemire declines**. No host call converts an integer, no normal float
span is reparsed, and no nonnumeric tape word is traversed. All rounding and
payload writes are inside serial timing. Only this separate-pass arrangement
was implemented; a host-side per-float coroutine/callback was not added.

[inferred] A future `validator-json` extension can define the boundary
without referring to this C implementation as follows. For an accepted
numeric span `[start,end)`, let `negative` be its lexical sign; let `D` be
the natural number represented by all mantissa digits with the dot removed;
let `f` be the number of fractional digits; and let `E` be the **unbounded**
signed explicit decimal exponent, or zero if absent. Its exact magnitude is
`D × 10^(E−f)`. A float span must satisfy RFC spelling and the existing
strict refusal `D × 10^(E−f) < 2^1024 − 2^970`. An integer span instead
satisfies `−2^63 ≤ value ≤ 2^64−1` and already has the contract's final
signed/unsigned kind and bits.

[inferred] Remove leading zeros from the mantissa digits to obtain `S`.
Let `m = length(S)`, `r = max(m−19,0)`, `w` be the natural value of the
first `min(m,19)` digits (zero for empty `S`), and
`Ec = clamp(E,−1_000_000_000,+1_000_000_000)`. The returned float descriptor
must have exactly this sign and span, `significand = w`,
`exponent q = Ec−f+r`, and `truncated = (m > 19)`. The payload target is the
corresponding ordered tag-9 tape entry. This also specifies the exponent
saturation rather than silently identifying it with unbounded decimal value.

[inferred] When `E=Ec` and `r=0`, the exact signed value is
`(−1)^negative × w × 10^q`. When `r>0`, there is a suffix integer
`0 ≤ t < 10^r` with `D = w × 10^r + t`; the exact magnitude is
`(w + t/10^r) × 10^q`. The original span supplies that suffix to fallback.
For saturated exponents, the descriptor relation remains exact as stated,
but equality with `w × 10^q` is **not** claimed: under the 64 MiB bound,
a nonzero accepted value with `E < −10^9` rounds to signed zero; nonzero
`E > 10^9` is refused; and `D=0` is signed floating zero for every exponent.
These cases are sufficient to preserve correctly rounded observations while
keeping exponent storage bounded. The host postcondition is binary64
round-to-nearest-even of the span's exact signed decimal value, preserving
negative zero and accepting underflow. That rounding postcondition remains
outside the proposed grammar theorem and is not proved here.

## Measurement protocol and freeze

[observed] At the start of the round, two quick full round-2 control
sessions used the original round-2 binary and protocol. Checked serial was
**3.500×**, hand C serial **2.657×**, compared with round 2's **3.49×** and
**2.68×**. Both controls had 1,800 measurements and zero failures:
[control 1](../bench/recorded/2026-10-31-stage2-r3-control-1.jsonl),
[control 2](../bench/recorded/2026-10-31-stage2-r3-control-2.jsonl).
The old binary hash is
`f237b80f375891db5a71bff0ba4712fe86b09491379edff5b021d2f1782c337d`.

[observed] Three short parity screens covered the initial grouped design,
inline scalar/digit paths, and the inline common-string path. Their serial
means were approximately 1.99×, 1.82× and 1.53×. Some preliminary screens
ran alongside a differential; none is used as gate evidence. Design froze
at **02:25:06 UTC**, before any held-out performance measurement. An object
audit then found clang's vector-register record copies; the build added
`-mgeneral-regs-only` without a source-algorithm change. An earlier in-progress
session was discarded in full. The corrected binary was frozen before the
final pair; [freeze metadata and hashes](../bench/recorded/2026-10-31-stage2-r3-freeze.json)
record both events. No performance tuning followed.

[observed] The final sessions use one binary, nine rotated interleaved
rounds, 15 samples per invocation, five warmups and calibration to at least
200 µs, with reused allocations and hot input. Each includes simdjson's
full/index/serial stages; round-2 checked and hand full/grammar/conversion/
serial controls; and R3 full/index/grammar/conversion/serial plus leaf replay
and empty replay. Complete canonical prechecks are outside timing.
Both parsing and conversion output writes are timed. Input I/O, allocation,
index setup for serial jobs, replay-trace preparation and projection are
outside their respective timings. No profiling signal timer runs here.

[observed] Rust flags remain `RUSTFLAGS='-C target-cpu=native'`, release.
Grammar C is `-std=c11 -O3 -g -mcpu=native -mgeneral-regs-only
-ffp-contract=off -fPIC`; the host is C++17 `-O3 -g -mcpu=native -DNDEBUG
-fPIC`. The simdjson 5.0.4 archive SHA-256 remains
`827417bcf88309df170962e7bd1b4b4a4992d5d4e5cb82a0442ada9530e916d2`.
The unchanged string object SHA-256 remains
`74a73e2016bee75719966b80a4f0830d50c8834ef30a9e0757a9b0cceed601a6`.

[observed] Final executable SHA-256:
`33cd1c0145506a744647a5109ce55e9d9b1c7ea4adee55e2bcf6a7129e231e0d`.
Raw sessions:
[parity 1](../bench/recorded/2026-10-31-stage2-r3-1.jsonl),
[parity 2](../bench/recorded/2026-10-31-stage2-r3-2.jsonl),
[held out](../bench/recorded/2026-10-31-stage2-r3-heldout.jsonl).
[Derived results](../bench/recorded/2026-10-31-stage2-r3-1.jsonl.analysis.json)
and [analyzer](analyze-stage2-r3.mjs) retain every absolute median, component,
ratio and projection. These are unofficial shared-machine measurements,
not confidence intervals. Parity rows use the lower median of the 18 round
medians per file; files have equal geometric-mean weight.

[observed] The four requested float-heavy files are canada **1.578×**,
marine_ik **1.819×**, mesh **1.643×**, and numbers **1.474×**. All absolute
times below are microseconds per call. `0.00` in the host column means less
than 0.005 µs of empty-pass overhead, rather than a claim of zero cost.

| File | simd s2 µs | Grammar µs | Host µs | Serial µs | R3 / simd s2 | R2 checked | R2 hand |
|---|---:|---:|---:|---:|---:|---:|---:|
| canada | 844.29 | 1082.54 | 257.58 | 1331.92 | 1.578× | 3.330× | 2.816× |
| citm_catalog | 135.21 | 179.54 | 0.00 | 177.60 | 1.314× | 3.666× | 2.699× |
| github_events | 5.25 | 7.52 | 0.00 | 7.44 | 1.417× | 3.590× | 2.779× |
| gsoc-2018 | 215.58 | 260.92 | 0.00 | 260.96 | 1.210× | 2.029× | 1.754× |
| instruments | 24.64 | 41.84 | 0.00 | 41.76 | 1.695× | 4.068× | 2.882× |
| marine_ik | 1029.50 | 1789.75 | 127.48 | 1873.13 | 1.819× | 3.360× | 2.401× |
| mesh | 273.00 | 420.54 | 30.66 | 448.54 | 1.643× | 3.529× | 2.587× |
| numbers | 48.68 | 61.15 | 9.36 | 71.76 | 1.474× | 3.810× | 3.240× |
| twitter | 52.10 | 78.69 | 0.00 | 78.16 | 1.500× | 4.076× | 3.022× |
| update-center | 53.96 | 88.63 | 0.00 | 88.94 | 1.648× | 4.312× | 3.414× |
| **Geometric mean** | — | — | — | — | **1.520×** | **3.514×** | **2.720×** |

[observed] The interleaved final-binary controls are **3.514× checked** and
**2.720× hand**, versus the initial controls' 3.500× / 2.657×. The serial
improvement versus the same-binary round-2 hand control is **1.790×**.
Standalone grammar plus conversion is 0.982–1.024 of measured serial time;
separate component measurements are not assumed perfectly additive.

[observed] Timing sessions and one-minute load ranges:

| Session | UTC start–end | Measurements | Load range | Serial mean |
|---|---|---:|---:|---:|
| Parity 1 | 02:26:57–02:27:41 | 1,620 | 2.75–2.98 | 1.532× |
| Parity 2 | 02:29:49–02:30:33 | 1,620 | 2.20–2.57 | 1.510× |
| Held out | 02:30:50–02:31:42 | 3,240 | 2.48–4.27 | 1.624× |

[observed] Every final session has zero failures: 3,240 total parity
measurements and 3,240 held-out measurements. The parity sessions each
precheck all four full projections on ten files; the held-out session
prechecks all four on 21 files. The final-binary parity controls are included
in the same rotated job sequence as R3, rather than timed in a separate run.


## Per-file proof-cost projection

[observed] Current Studio B simdjson full/index/serial jobs provide each
file's own stage split, using the runner's existing profile calculation:
`a = simd_s1 / (simd_s1 + simd_s2)`. Each file's stage-1 ratio is the geometric
mean of its two folded `d-words` ratios in
[STAGE1.md](STAGE1.md#stage-1-timing) /
[stage1-results.json](stage1-results.json). No fixed 41/59 split is used.

[observed] A separately compiled `JSON_R3_TRACE` copy records every string
leaf call of one successful parse into caller scratch, outside timing. It
uses the same source positions, limits, destination offsets and unchanged
leaf. [replay.c](stage2-r3/replay.c) times that call sequence and a matching
empty-call sequence; their nonnegative difference estimates leaf body time.
The trace variant and its extra pointer field are host diagnostics, not the
fragment-shaped normal entry. The compiler-only barrier in the empty host
stub is not reached by the grammar. Replay executes the same copy writes,
including stopping-vector overwrites. The estimate excludes replay traversal
and empty-call cost; it does not count a synthetic no-op parser as a speedup.

[inferred] Let `T` be measured serial time, `C` standalone host conversion,
and `L = clamp(leaf_replay−empty_replay,0,grammar)`. Assign
`F = max(T−C−L,0)` to the fragment, including boundary and call overhead.
Grok's projection is, **separately per file**,
`a × stage1_ratio + (1−a) × (L+C+tax×F)/simd_s2`, for taxes **1.0** and
**1.45**, followed by an equal-file geometric mean. At tax 1.0 it uses the
measured serial result. This is an attribution estimate and conditional
projection, not a measured proved parser: replay cache behavior, standalone
versus embedded conversion, C inlining and a future checked emitter can
change costs. In particular there is no measured S3 floor.

| File | simd s1 share | Measured s1 ratio | Leaf µs (replay − empty) | Fragment share | Tax 1.0 | Tax 1.45 |
|---|---:|---:|---:|---:|---:|---:|
| canada | 24.31% | 1.246× | 0.01 | 80.66% | 1.497× | 1.930× |
| citm_catalog | 51.39% | 1.848× | 23.93 | 86.53% | 1.588× | 1.837× |
| github_events | 49.50% | 1.611× | 3.27 | 55.96% | 1.513× | 1.694× |
| gsoc-2018 | 57.06% | 1.043× | 173.15 | 33.65% | 1.115× | 1.194× |
| instruments | 47.08% | 1.534× | 6.48 | 84.47% | 1.619× | 1.960× |
| marine_ik | 28.26% | 1.456× | 25.91 | 91.81% | 1.717× | 2.256× |
| mesh | 24.45% | 1.255× | 0.01 | 93.16% | 1.548× | 2.069× |
| numbers | 26.70% | 1.274× | 0.00 | 86.96% | 1.421× | 1.844× |
| twitter | 53.44% | 1.584× | 28.13 | 64.01% | 1.545× | 1.746× |
| update-center | 44.68% | 1.530× | 53.65 | 39.67% | 1.596× | 1.758× |
| **Geometric mean** | — | — | — | — | **1.507×** | **1.807×** |

[inferred] The projection happens to stay below J2's proposed 2× mean even
at tax 1.45; marine_ik and mesh exceed 2× individually there. This does not
waive or change J6's independent 1.3× hand-C gate, and it does not establish
that a checked fragment port or proved image would meet 2×.


## Held out, once after freeze

[observed] The held-out set is timed in exactly one nine-round session,
after both design and binary freezes, with no tuning or source changes in
response. Refused inputs receive canonical prechecks but no staged timings,
matching the existing accepted-set protocol. The table is stage 2 including
conversion; it is not a combined word-stage-1 full-parser measurement.

| File | simd s2 µs | Grammar µs | Host µs | Serial µs | Serial ratio |
|---|---:|---:|---:|---:|---:|
| apache_builds | 10.46 | 16.76 | 0.00 | 17.00 | 1.625× |
| google_maps_api_compact_response | 2.96 | 4.29 | 0.00 | 4.22 | 1.426× |
| google_maps_api_response | 3.02 | 4.92 | 0.00 | 5.02 | 1.661× |
| mesh.pretty | 328.75 | 437.58 | 64.00 | 505.46 | 1.538× |
| random | 73.99 | 105.83 | 0.00 | 102.35 | 1.383× |
| repeat | 0.86 | 1.33 | 0.00 | 1.33 | 1.546× |
| semanticscholar-corpus | 826.46 | 1157.83 | 0.00 | 1157.67 | 1.401× |
| small/adversarial | 0.02 | 0.03 | 0.00 | 0.04 | 1.583× |
| small/demo | 0.05 | 0.08 | 0.00 | 0.09 | 1.648× |
| small/flatadversarial | 0.03 | 0.04 | 0.00 | 0.04 | 1.637× |
| small/jsoniter_scala/che-1.geo | 6.09 | 10.07 | 1.19 | 11.06 | 1.817× |
| small/jsoniter_scala/che-2.geo | 6.24 | 10.12 | 1.03 | 11.30 | 1.809× |
| small/jsoniter_scala/che-3.geo | 6.15 | 10.02 | 1.19 | 11.43 | 1.860× |
| small/smalldemo | 0.05 | 0.08 | 0.00 | 0.07 | 1.407× |
| small/truenull | 2.35 | 3.32 | 0.00 | 3.80 | 1.614× |
| tree-pretty | 3.77 | 5.92 | 0.02 | 5.90 | 1.566× |
| twitter_api_compact_response | 1.13 | 1.77 | 0.00 | 1.74 | 1.543× |
| twitter_api_response | 1.31 | 2.06 | 0.00 | 2.00 | 1.524× |
| twitter_timeline | 7.46 | 10.42 | 0.00 | 10.71 | 1.435× |
| twitterescaped | 96.06 | 275.25 | 0.00 | 282.83 | 2.944× |
| **Geometric mean, 20 accepted files** | — | — | — | — | **1.624×** |

[observed] `jsonexamples/amazon_cellphones.ndjson` is refused by every arm
as a single JSON document. Its refusal is retained in raw prechecks and it
is excluded from stage-only timing. `twitterescaped` is the largest held-out
serial ratio, **2.944×**. These observations supplied no tuning choice.


## Correctness, limits and stop

[observed] Harness tests include every actual input address alignment modulo
64 and digit-run lengths 0–20, random/zero prefixes and stopping non-digits;
19/20 significant-digit truncation; exact descriptor values and spans;
positive/negative exponent saturation boundaries; empty and mixed containers;
object/array nesting at 1,024 and refusal at 1,025, including an empty deepest
container; and repeated conversion from immutable descriptors. The existing
converter equality test now also invokes R3 and compares final kind and bits
against the original converter, including signed/unsigned integer limits,
negative zero, subnormal rounding/underflow, overflow-midpoint-minus-one,
and million-digit cancelling exponents in **both directions**.

[observed] Final harness tests: **13 passed, 0 failed**. Final full
differential: **36,157 cases / 1,952,478 calls / 1,917 files /
zero disagreements**, including R3 and all nine other arms at their supported
tiers, three padding patterns and rotating alignment modulo 64. Every
accepted canonical projection is compared byte for byte against the existing
Rust/original-conversion baseline, not merely a hash; the harness also checks
input/padding immutability. The final output is retained in
[the differential record](../bench/recorded/2026-10-31-stage2-r3-differential.json).
All frozen source, build, runner and binary hashes still match after held-out
timing. There was no correctness-driven source change after freeze.

[observed] The gate misses despite moving rounding to accumulated decimals:
all four float-heavy serial ratios still exceed 1.3×, and grammar alone
exceeds 1.3× on the geometric mean. Conversion is no longer a universal span
rescan. For example, canada's host pass is **257.58 µs**, versus the
same-session simdjson entire stage 2's **844.29 µs**; its grammar remains
**1,082.54 µs**. Marine_ik's grammar is **1,789.75 µs** against **1,029.50 µs**
for simdjson's complete stage 2. The table locates the remaining gap in
scalar recognition/control/tape work, without identifying one exclusive cause.

[inferred] Precisely, a future attempt would need a **1.169× total serial
speedup** over this C program to reach the fixed geometric-mean gate. Under
the measured decomposition, keeping each file's leaf and host costs fixed
and multiplying every fragment residual by one common factor would require
**≤0.7998×** of its present time (**≥20.02% less**). This is a conditional
budget, not an implemented optimization or a lower bound. It would require
another demonstrated reduction in digit/control/tape cost; erasing producer
checks cannot supply it because this arm has no producer checks. No missing
fragment construct is established by this result.

[observed] No Laser sketch/check or C-emitter rejection claim was made for
R3. Existing C hints inline scalar transitions and the common string path;
a faithful later port would have to express those paths explicitly, use
bounded wrapping SWAR operations and caller scratch, preserve the exact
decimal relation above, and measure its own checked ceiling. J6 does not
fund that port after this miss. The independent specification, three rounds
of measurements and the attribution are the stopping record.


[observed] No Laser port or sketch, `crates/` or `validator*/` changes, `lake`,
agents, commits, stash, clone, network or remote commands were used. The
report and harness evidence are left for the orchestrator to stage/commit.
No independent specification or proof is changed; J6's prescribed stop,
rather than another apparatus or a weaker gate, governs the handoff.

## Reproduction and checks

[observed] Commands are from the repository root, offline. Session paths
must be fresh. The leaf object is the unchanged round-2 object; it can be
recreated with the first command. `final-harness` is a copy of the release
executable after the build.

```sh
clang -c showcase/json/proto/strings.s -o showcase/json/bench/raw/stage2-leaf/strings.o
JSON_STRING_LEAF_OBJECT="$PWD/showcase/json/bench/raw/stage2-leaf/strings.o" RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/json/harness/Cargo.toml --release --offline
JSON_STRING_LEAF_OBJECT="$PWD/showcase/json/bench/raw/stage2-leaf/strings.o" RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path showcase/json/harness/Cargo.toml --release --offline
cp showcase/json/harness/target/release/json-harness showcase/json/bench/raw/stage2-r3/final-harness
showcase/json/bench/raw/stage2-r3/final-harness --differential showcase/json/bench/raw/generated/all.txt
node showcase/json/bench/run.mjs --stage2 --r3 --sets parity --bin showcase/json/bench/raw/stage2-r3/final-harness --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/recorded/2026-10-31-stage2-r3-1.jsonl
node showcase/json/bench/run.mjs --stage2 --r3 --sets parity --bin showcase/json/bench/raw/stage2-r3/final-harness --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/recorded/2026-10-31-stage2-r3-2.jsonl
node showcase/json/bench/run.mjs --stage2 --r3 --sets heldout --bin showcase/json/bench/raw/stage2-r3/final-harness --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/recorded/2026-10-31-stage2-r3-heldout.jsonl
node showcase/json/proto/analyze-stage2-r3.mjs showcase/json/bench/recorded/2026-10-31-stage2-r3-1.jsonl showcase/json/bench/recorded/2026-10-31-stage2-r3-2.jsonl showcase/json/bench/recorded/2026-10-31-stage2-r3-heldout.jsonl
cargo fmt --manifest-path showcase/json/harness/Cargo.toml -- --check
node --check showcase/json/bench/run.mjs
node --check showcase/json/proto/analyze-stage2-r3.mjs
git diff --check
npm run check
```

[observed] Results: the harness tests pass **13/13**; release build succeeds;
the final differential has **zero disagreements**; Rust formatting, both Node
syntax checks and `git diff --check` pass. `npm run check` passes normally
and with all new deliverables included through a temporary index: all
budgets, **22/22** caps regressions, issue formatting, **131 LLP documents /
8,004 references / 0 errors / 0 unchecked**. The temporary-index run scans
**1,901** source files (ordinary run: 1,892). Ordinary and first
all-files runs complete in **6.33 s / 4.53 s**. New and modified maintained
sources are below 1,500 lines.

[observed] Shared Git metadata is read-only in this sandbox. The real index
and commit history remain unchanged. A temporary index and object store
under ignored `bench/raw/stage2-r3/` include every deliverable for the gate.
Caps fixture tests inherit and rewrite that temporary index, so reinitialize
it before every full run. Exact all-files check setup:

```sh
TASK_R3_GIT_COMMON=$(git rev-parse --path-format=absolute --git-common-dir)
export GIT_INDEX_FILE="$PWD/showcase/json/bench/raw/stage2-r3/check.index"
export GIT_OBJECT_DIRECTORY="$PWD/showcase/json/bench/raw/stage2-r3/check-objects"
export GIT_ALTERNATE_OBJECT_DIRECTORIES="$TASK_R3_GIT_COMMON/objects"
mkdir -p "$GIT_OBJECT_DIRECTORY"
git read-tree HEAD
git add showcase/json/
npm run check
```
