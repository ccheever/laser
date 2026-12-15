# Game audio audit response

The audit tested d45a2a5d3. Commit b054c5d7a records the failing
examples. Commit 2315ba5b4 repairs the three behaviors. The later checks
use Laser 2f0700f0 and Exact3 fa6a2bcc with rustc 1.100.1.

## F1. Signed zero in AudioFacts

Before the fix, the two new tests for F1 and F2 produced
`0/2 passed (Native -O3 == ASan/UBSan == Pilot)`. For one negative zero
at 48 kHz the stock client printed DC bits 80000000 and the adapter
printed 00000000. The diagnostic also lost the minus sign.

In facts.lsrk the binary64 sum now begins with negative zero. An empty
buffer still produces positive zero. `test_ga_dc_zero` checks lengths
zero through four, a mixed-sign pair and the bytes of
`dc offset -0.0000 exceeds max -1.0000`. The public client in
oracle/profile.rs compares the bits and check text in both profiles.

## F2. Empty crossing window

For 32 zero samples at rate 1, Rust panicked and the adapter returned
NaN. In modal.lsrk the original guards still return zero for rate zero
or fewer than 32 samples. For rates 1 through 9 after those guards, K
signals failure with the reserved negative result -1 Hz. The adapter
maps that result to the Rust panic
`slice index starts at 1 but ends at 0`. A direct K caller must handle
the sentinel. Ordinary frequencies are nonnegative.

`test_ga_crossing_window` checks both guards and windows of zero, one
and two samples. The public client checks 17 rates, six lengths and two
layouts. Each profile compares 204 outcomes including 54 panic texts.

## F3. Work counts in release

The original release adapter reported 800 mixed frames and 805 filter
reads on the third probe. Rust reported zero for both. The render hash
was 4897b3db491c7666 on both sides. Mixer construction now passes
`cfg!(debug_assertions)` to `ga_profile`. K clears the startup count
for release and gates increments in mixer.lsrk and voice.lsrk. Queue
length stays independent. `test_ga_rate_floors` checks startup and the
profile switch. Each public client checks all three counters and the
render digest for three successive ticks. The third tick now reports
800 and 805 in debug and zero and zero in release.

## F4. Mutation coverage

The previous three-arm run rejected four of the reviewer's 24 edits.
The targeted run in oracle/mutate.py now applies 23 of them to copies
of the affected K call paths. Each edited path runs the indicated test
on optimized native, ASan/UBSan and Pilot. F and T must report the
specific u64 overflows at 2^64 and -1 respectively, with native status
2 on both builds. Every other edit must return false on all three arms.
A compile failure or an unrelated trap fails the check.

| Audit edits | Test after the test_ga_ prefix | Observation |
|---|---|---|
| A, O, P | release_boundaries | End of fade, release flag at equality, half-length cap |
| B, Y | stereo_edges | Interpolation direction and stride |
| C | source_reasons | Odd stereo length |
| D, G, H | level_thresholds | Reset all meter words, values adjacent to and exactly at full scale and 2^-20 |
| E, M | pan_threshold | Binary32 words 358637bc through 358637be and seeded distance |
| F, Z | wrap_position | Last representable position, carry to zero, looping left channel |
| I, Q, U | signal_states | Noise bits, square midpoint and successive high-pass states |
| J | impact_0 | Modal cutoff |
| K | nan_seam | NaN in either channel or both |
| N | rate_floors | Rates 1, 1000, 1999 and 2998 |
| T | segment_edges | Pre-start saturating subtraction |
| V, W | ramp_sources | Prior bus gain and independent stereo endpoints |
| X, L | rms_tie | Signed RMS tie and the dB floor calculation |

O was undetermined in the audit. At equal lengths the premature release
changes the stored flag. X was thought equivalent. A public Level can
carry RMS of negative zero, and replacing the positive zero accumulator
on a tie changes its bits. The Rust client checks this too. Only L is
equivalent. Exactly at 0x358637bd both paths produce -120.0. The test
checks the expression and the neighboring inputs. The reason is in
[mutation-survivors.tsv](mutation-survivors.tsv) under audit L.

The check also regenerates eight two-tick schedules from stock Rust
with seed 0x5e174cc1. Their rates run from 1 through u32::MAX. They
exercise looping stereo PCM, pan near the threshold, pitch, gain,
filters and a bus change. The independent reviewer's long schedules
and exhaustive scalar runs belong to the audit. This run uses the
committed fixtures and the new seeded generators.

## Reproduction and coverage

Run `./check.sh` with the environment in [README.md](README.md).
The check compares the seven byte readers on one million generated
inputs each. The two clients stream length-delimited results including
re-encoded output, reuse state, rejection details and delivery panic
text. Seed 0x21638fc4 selects the input sequence. The first mismatch
prints the offending bytes. K owns encoding and decoding. The adapter
uses no serde derives.

A second set of bindings instruments every ga_ entry with an optional
early return. Its ordinary output must still match stock Rust. The
facts, crossings and counter bypasses must each change output. The
all-entry bypass runs the facts subset to avoid constructing an invalid
mixer. The check requires successful compilation and execution of the
controls.

The [separate sweep](oracle/sweep.tsv) sampled 648 edits in 19 local
files, including two with no candidates. Pilot ran the short vectors.
Wasm ran both complete digests for the eight example edits. After
adding clock, queue, buffer, envelope and signal tests, 628 edits were
refused, 20 have individual equivalence notes and none timed out.
These refusals include compile errors and traps. The targeted run has
the stricter failure criteria above.

The affected rows were partial during repair. After the direct and
public checks agreed, all 12 sources and both examples were complete
under the caller-lent storage convention. Ten test files were replayed.
All 24 rows are at rung 3. Rust supplies backing allocations, world
borrows, const views and panic translation. Derived Debug for Audio
still exposes the K row layout. Admission enforces hz no greater than
rate, so the minimum ramp length is already one. See [research.md](research.md)
for platform and verifier limits.

The [recorded run](evidence.json) passed 128 tests on all three arms
and Wasm and rejected all 91 targeted mutations, including the 23
distinguishable edits from the audit. The stock and overlay Cargo runs
each passed 130 audio and four music cases. Both example digests and
all seven million generated byte comparisons agreed.
