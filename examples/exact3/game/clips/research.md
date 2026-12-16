# clips experiment

The initial differential uses unmodified release Rust, fixed fixture values and an LCG seeded in oracle/vectors.rs. Each test reads a length-delimited or fixed-width byte stream. A targeted mutation must make a replay group fail. The host supplied a compatible SDK for this run. The build uses the system archiver with rcs.

## Measurement rule

Run six alternating pairs of one million calls to the name-to-id function over four fixed UTF-8 names. Compare checksums and retain raw nanoseconds and process maximum resident bytes. Timer excludes startup, RSS includes it. Both loops use the same optimized harness. This includes K ABI cost. No parity claim.

## Clocks, markers and springs

K implements the fixed-point cursor with a pair of u64 words. Reduction in four 16-bit steps preserves the phase beyond tick 2^48. The event API returns an unpublished prefix on a short output loan. It has no world access. Independent Rust vectors compare the marker order at both ends and repeated ticks, captured single-run phases and fade weights. Rust applies the requested root delta to World and invokes the event sink.

The spring uses the unchanged math port for deterministic exponentials and sine/cosine. K computes the low fraction of a turn before rounding the product. It owns all three damping regimes, the phase anchor, energy checks, retarget, and both seeded evaluation paths. Comparison covers 213 spring inputs including large exponents, before-start reads and nested refusal codes. The partial adapter removes the spring calculations, retains Rust's Data and error types and links generated FFI through a separate private package. The definitions in vendor/game/math/shaders/definitions.lsrk are a committed expansion of the pinned core sampling macro with the vendored math shader expander. No local replacement for shader arithmetic is needed.

In the first clock and spring run, seven groups passed, 14 mutations failed as required and 99 active clips tests passed through this adapter. The first dependent (clips-indexed) had no tests. Asset-bake exercises the clips API, with 112 active tests passing and one Bun pin failure. The scene lane observed the same host mismatch.

## Curves and validation

The two curve readers now use one K binary search. The callback driver receives the
next index from K, and a packed key reader is available without a callback. The K
rotation mean uses six Jacobi sweeps. Test input comes from the original key builders
in tests/common/key_forms.rs, including every prefix size, all eight positions,
the invalid weights and fourth-entry guard. The ordinary three-build comparisons
also compare each sampled value before blending. The adapter runs these same tests
through the indexed reader. It converts records but does no interpolation.

A signed-zero difference in space weights showed up only with bitwise comparison.
Using <= 0 in the clamp fixes it. Checking only the innermost refusal code missed a
mutation of the bisection threshold. The replay now compares the exact two binary64
arguments as well. A pending half per binary64 exponent fits the bounded K stack.
The projected overlap of clip building and the data codec remains unported.
The adapter still owns allocation for large noncontiguous point arrays.

## Mixed clocks and typed failures

The mixed clock uses two u64 words. K retains the remainder over its previous
denominator, converts it when the weights change, folds exact seams and maps
travel to each clip. Rust iterates winning clips. K schedules the marker requests and
accumulates root motion within each run. The oracle follows 240 steps, changing weights on
each step, at both extremes of the signed rate and near the maximum length.
Normal samples compare both clip positions and the saved fraction. Native
fault switches are exercised by the adapter tests. The K check does not
assert every private remainder bit directly.

The delivery encoder stores a nibble per argument in the K signature table,
using the unchanged data codec for tagged scalar fields. All 45 original
constructors run in the oracle, including 11 typed panics caught at their
boundary, and the K output agrees with Refusal.write. It accepts already
encoded child bodies and does not own the host panic machinery or the
development sentence formatter.

## Examples and registration

The registration projection covers the IDs of Playing, Fading, Blending and
Library. Registration itself still uses the Rust engine. The first indexed comparison
uses a K request loop for frame position, clamped counts and accumulation of
the raw rotation bits. It receives sampled poses from the Rust indexed model.
The fixture formatter checks both sides of a 32-byte line boundary, including
a final partial line. It does not generate animated model records.

The sample table produced 7,867,269 words. A first attempt made a 253 MB
K test source and was stopped during compilation. The full 62,938,152-byte
stream is now regenerated in scratch from the table's original put calls and
fed to K on native and Wasm. Both compare to the unchanged Rust table digest
ee26d99778b8f5b2. Pilot and the mutation suite exercise a window from each
128 KiB and check the text rendering. This tests the hash of the complete
stream, with Rust still producing the samples. It is not independent K
generation of that table. The data text implementation uses base snapshot
006 without edits.

The frame bridge now uses the same two-word clock arithmetic as the tick
path. The mixed trace additionally checks two captured positions at phase
0.25 before each step against the original FrameClips. Replaying these
snapshots exercises the distance between two separately rounded positions.

## Compiler update 2

The joined source and replay pass the unknown-name and duplicate
checks. The main production join has no eq_at calls, signed i64 slices, arena exports
or nonzero arena budgets. I checked f32 arithmetic against workaround
03. The duration and coefficient calculations that use inline decimal
literals operate in f64. The Wasm library and replay request a one MiB
stack and the runtime checks the heap base. The harness takes the compiler revision from `K_PIN` and records
the executable hash and the output of `rustc --version`.

The 216 segment comparisons invoke the original interpolation macro
with its private arithmetic helpers and an explicit fault bit. They
cover normal and ignored tangents, a negative quaternion dot product,
orthogonal rotations, large opposite endpoints and the last u32 tick.
The 112 supplier traces check the exact index sequence and answers for
empty, one-key, odd, even and 2^32-key inputs. No 2^32-key allocation
is needed. The callback returns one requested key at a time. The K
state holds full-width positions and determines whether to hold or
interpolate. The Rust adapter only forwards keys and converts records.
The previous local definitions file was byte-identical to the merged
math/shaders/definitions.lsrk. The join now uses the unchanged vendor copy.

## Indexed and spring checks

The independent indexed join reads a committed 35,955-byte input. The check
compares that literal with the pinned hex file. It never creates the input
for the build. The provider at game/clips/indexed uses a u32 key cursor
and an earlier data text module. Keeping its dependencies unchanged in
a second join avoids mixing two cursor layouts. The asset library comes
from the same indexed dependency snapshot. Mixing the later UTF-8
provider into that join also failed the gc_draw no_trap certificate.
The exact provider dependencies pass both Lean gates with 780 approved
and 522 residual sites on each target. The two eq_at needles here are
literal EXAR magic bytes.

The second module passes nine checks on all four execution paths. Five
whole runs compare Rust results, two one-frame runs compare sums derived
from all 64 recorded rotation words, one checks a malformed record and
one checks the six CLI requests and terminal state. Node also calls the
export directly with the original five argument triples. Five mutations
exercise the retained component, time step, blend count, refusal and time
unit. The host still has to drive and render the timed report.

Spring coverage adds 45 retarget and canonical byte cases and 31 solver
boundaries. The replay checks every short record length and the two
development switches. For the branch at y equal to one half, a is 5/16,
the natural frequency is 3/16, and beta is 1/4. These binary fractions
hit the condition exactly. Cancelling a displacement before conversion
to f32 exposes the difference between the two branches.

## Audit replay

The replay exercises stopped and reflected travel, exact loop arrival,
high product limbs, a zero denominator, cubic subdivision at adjacent
binary64 endpoints, short key slices, degenerate spaces and spring
refusal priority. Two small models pass the asset parser before testing
the missing clip and short pose range. The indexed CLI replay now checks
every transition including when the clock result becomes observable.

The default kmutate sample across 24 top-level K files produced
736 edits. The native vector runner exited nonzero for 697 and accepted
39. No seed timed out. A nonzero run can include a compiler rejection,
runtime trap or CPU guard. The targeted edits below require an explicit
failing replay group. Each sweep first checks the unmodified copy.
The raw results are in `oracle/kmutate-*.tsv`, including header-only
files where no edit was available. [The survivor table](mutation-survivors.tsv)
records the reason for each unchanged result.

[Sweep pins](oracle/mutation-pins.tsv) identify the compiler for each source file.
Unchanged sources retain their original mutation samples.
[Input hashes](oracle/samples.json) record each sample's revision, compiler,
source, raw TSV and complete set of replay inputs. The check validates
the current checkout digest and distinguishes earlier inputs. The targeted
edits run with two workers. A clean control must return zero. A mutant
must return the index of a failing group or fail a named three-arm test.
A compiler error alone cannot count as a targeted refusal.

## Typed clips and playback

The draft reader checks lengths, duplicate names, nonempty channels, tick
order, canonical lanes, cubic bounds, marker times and root type in Rust
refusal order. A cubic followed by a nonincreasing tick defers the failure
to that next key. The marker order uses the input ordinal as the low
word so equal ticks retain insertion order. Name ordering is by id and
then by unsigned UTF-8 bytes. The space validator finishes its finite
coordinate pass before looking for missing clips and testing geometry.

The independent K reader uses channel and key slices without requesting
a host key. The measure replay reuses the original fixture and loops
and compares all 30 million y values before accumulation. All 36,045
float comparisons exercise one input at a time. The generated corpus
includes both signed zeros, both infinities, NaNs and subnormals. Each
arithmetic result compares by bits except NaNs, compared by class.
The public constructor checks also cover 100,000 generated drafts, 4,096
directories and 2,592 spaces. Inputs include collisions and embedded NULs.

The live reader needs a callback for a game-owned event sink. The K
continuation requests one marker tick or one delivery at a time. Its
two searches bracket a stretch in either direction. Exact loop landings
stay at the endpoint. The next stretch crosses the seam. The adapter
uses the existing K curve reader for the root values at both endpoints.
The runtime early-return probes include the calls inserted into travel.

The ABI still borrows u32-length pools. A segmented native resource
larger than one such pool and the generic Contents codec remain open.
The clips/indexed provider remains separate from the resident reader.

## Independent audit controls

An antipodal pair with unit weights yields a negative zero in each
of the last three lanes. Testing the sign with a numeric comparison
changes all three words. The long packed input uses a stride of seven
ticks and value i for key i. The K replay specializes the same request
loop for an indexed word generator. Native and Wasm also call the public
ABI with all 4,200,000 words and eight positions. Both audit edits failed
the corresponding K groups in separate three-arm runs.

The integrated gate checks the actual transformed files, then tests a
second copy containing the original internal readers. It also requires
the named cursor probe to reach gcx_interpolate and fail when that binding
returns early. Public curves calls cannot satisfy this condition.

## Recorded run

The following totals cover the main join. The indexed module is reported
separately above. The full check used Laser 3214567e and rustc 1.100.1 (20ddd0171 2026-11-25).
It passed 27 groups on optimized native, ASan/UBSan, Pilot and Wasm,
with 5,334 comparison units including fields, records and calls.
All 68 targeted parity edits caused replay failures.
Lean reported 1139 approved and 466 residual sites on native64,
and 1139 approved and 466 residual sites on wasm32.
Runtime checks remain at residual sites.

The early-return experiment refused 39 skipped runtime calls.
The [audit response](AUDIT-RESPONSE.md) covers the other probes.

| Implementation | Median ns per million calls | Median maximum RSS in bytes |
|---|---:|---:|
| Rust | 11,424,937.5 | 1,949,696 |
| K | 22,654,750.0 | 1,949,696 |

These measurements include K ABI overhead and whole-process RSS.
They do not predict the cost of a game tick. Both implementations
produced matching checksums in all six pairs.

## Rust integration results

| Run | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Stock clips | 99 | 0 | 4 |
| exact-game-clips with adapter | 99 | 0 | 4 |
| exact-game-asset-bake with adapter | 112 | 1 | 3 |
| exact-game-belfry with adapter | 5 | 1 | 0 |
| exact-game-guide with adapter | 22 | 0 | 0 |

Asset-bake failed the real plant life barrel check at the Bun version
gate. This machine has 1.3.14 and the workspace requires 1.4.5.
Belfry failed kept_second_bell_reaches_the_pinned_summit at the assertion
on line 96 of save_migration.rs. Running the untouched reference with
`cargo test --offline --locked --no-fail-fast -p exact-game-belfry`
gave the same five passes, one failure and identical LoadReport lines.
The actual report includes an extra change with id 7553442256161566905,
tag zero and count two. The guide's tests, including a 600-tick save
and a load-and-continue check, passed.

The 99 active clips tests and 22 active guide tests pass through the
same adapter. Rung 3 applies to curves, interpolation and the handwritten
solver methods only. The other clips files still have Rust bodies in
this build. Both additional dependency failures are compared with the
same tests on untouched Rust. Their Cargo codes remain in the evidence.
They do not hide a changed failure or an adapter regression.
