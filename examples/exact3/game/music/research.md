# Music findings

## Round 3 on compiler update 7

The adapter handles a full track as a header and a sequence of block
loans. The metadata check precedes allocation. The last step index of
each channel is the next block's initial state. The K queue chooses a
u64 offset before the adapter borrows any encoded bytes. The same
protocol handles an early error with a previously committed prefix.

Stereo windows introduce a separate timing problem. Fade gain is sampled
once at the start of the scheduler's span. Repeatedly advancing the fade
at ABI boundaries would change the rendered samples. The new part entry
keeps elapsed time fixed until the last loan and then advances by the
whole span. The small-loan run covers 22 tests and the same 137 records
as the original driver. One 64-bit trial also uses zero-filled virtual
storage beyond the portable length and reads the final encoded block.
Full-length PCM encoding at that size remains unmeasured.

The clean run had 58 distinct three-arm tests, 17 Wasm checks, 38
deliberate mutation failures and 24 test cases sensitive to a missing K
entry. All 28 adapter targets were individually disabled. The evidence
file records Lean approvals, refusals and all five comparison families.
The independent sample refused 70 of 80 mutations and the remaining
ten have equivalent results. The earlier samples below have their own
pins and input sets.

Three alternating rounds of one million 44,100 Hz clock intervals at
120 ticks per second each produced 367,500,000 frames. K took 2.265,
2.268 and 2.262 ms. Rust took 2.980, 3.198 and 2.929 ms. Peak combined
RSS was 1,949,696 bytes. The shared-host timing measures the clock only.

## Compiler update 5

The two full edge transcripts now agree, including the precise panic
locations within short stereo output and the addition overflow at the
last block. An intermediate comparison printed four generic assertion
payloads and a TryFromIntError where Rust printed indexing and addition
errors. The original write prefixes already agreed. The u64 failed
field changes the private generated queue layout. Every consumer is
built against the regenerated bindings. Portable slice lengths remain
u32.

The new seed 3 sample covered eleven inputs and 27 edits. Two preserve
the result, as recorded in the ledger for track and schedule. The tests
also cover earlier samples against the pre-width queue. The wider queue
moved one seed onto the second chunk. The final suite forces each
possible conjunction change on that line.

Three alternating rounds on Darwin arm64 produced 367,500,000 frames
per million calls for both implementations. K took 2.207–2.221 ms and
Rust took 2.856–3.117 ms. Peak combined RSS was 1,949,696 bytes on a
shared host. These measurements cover the clock alone.

## Earlier compiler and independent audit

On Darwin arm64 with 9d7587d8, Rust and the adapter passed the same 16
supplemental tests. Before the width fixes, the adapter passed six of the
first 13 and panicked on E67, E68, E70, E76, E79, E91 and E92. The other
three cases cover the second review’s codec, queue and mix mutants.
[The audit response](AUDIT-RESPONSE.md) explains why 22 of 46 Cargo
passes count as K integration.

The 17 replay tests and 28 additional boundary cases passed on native
optimized, sanitized and Pilot builds. Both arena cases are included in
the 17 Wasm exports executed by Node. The session publication test calls
the script twice, first with a short output and then with enough space.
The previous Wasm allocator limitation is resolved. Lean approved 436 of
514 native sites and 483 of 574 Wasm sites. See [evidence.json](evidence.json)
for the comparisons and exact compiler pin. The sections below retain
the earlier results and diagnostics.

### Seed 3

The new sample called kmutate on 11 modules. The type declarations
offered no edits. Of 27 edits, 21 failed the initial replay. Targeted
reruns rejected four more on the precise edited occurrence. The tests
cover a layer ramp overflow before mixing, zero rate denominator, the
ramp endpoint shortcut and an invalid queue head equal to capacity.
Changing a saturation comparison at equality and retrying an unchanged
failed feed leave the same results. See [the ledger](mutation-survivors.tsv).

### Compiler update 4 timing

The same driver as the earlier clock smoke run alternated Rust and K
for one million intervals per sample. The rows give the workload,
round, implementation, elapsed nanoseconds and sum. Maximum RSS for the
combined process follows the samples. These measurements describe only
this workload on the shared arm64 host.

```text
tick-frame-count,0,Rust,4884375,367500000
tick-frame-count,0,K,2214167,367500000
tick-frame-count,1,K,2220625,367500000
tick-frame-count,1,Rust,3115417,367500000
tick-frame-count,2,Rust,2855917,367500000
tick-frame-count,2,K,2207958,367500000
1949696  maximum resident set size bytes
```

## Initial runs

The instrumented caller preserves the four music tests and uses the
unmodified music and audio libraries. A fifth test records seeded clock
inputs. Captures include all six tracks as samples and encoded bytes,
decoded samples, loop PCM, the real SFX bus, clipped samples, scheduler
output, cursor, generation, missed frames, used slots, credit and next
fetch. The checks written before the replay rule remain as private
invariants and now also compare captured bytes.

The 16 three-arm tests passed. Eleven source mutations had to compile and
cause a test failure. Native comparisons matched 100000 intervals, 24
tracks, 1200 header probes, 7 invalid metadata inputs, 5120 queue
operations and 2400 scheduler periods with mixes. Four original tests and
26 audio-player tests passed with the music feature and the K adapter.
Lean approved 422 of 499 native sites, leaving 77 residual. The portable
suite passed 14 Wasm checks with 455 of 536 sites approved. A residual
site still needs a runtime check.

The first queue replay gave `FAIL test_music_underrun_wrap_and_overflow`
and 12/13 passed. The early K case sought unnecessarily to frame zero
and changed the generation. Aligning its input exposed the expected
generation. Changing IMA step zero from 7 to 9 survived the five early
checks. The recorded bytes now refuse it in test_music_vector_a.

## Ownership and dependencies

K allocates bounded PCM and tags for a session, chooses transitions,
drops retired layers, admits each block and decodes before publishing.
The native owned encoder exercises allocation refusal and retry. The
Rust interface must preserve caller closures and Vec lifetimes. Its
storage and callback bookkeeping are excluded from the port count.
Session storage reserves the maximum for four queues, about 3 MiB even
for a one-slot request. This trades space for a predictable bound. An
8 MiB Wasm stack is selected for these tests. A dynamic Arena still
fails to compile for Wasm. The native encoder rejects a result beyond the
portable u32 slice limit.

Tick is a local u64 projection of exact-game-core. The test tone uses
the earlier K turn arithmetic with its license. The codec rounds the
f32-scaled sample through f64. Update 1 permits integer records across
native modules. Calls still take or return MusicHeader, MusicQueue and
nested floating point records. The join keeps a single declaration per
type. No numbered base snapshot replaces these operations.

## One timing smoke run

tick-frame-count used 1000000 ticks. Raw nanoseconds in execution order
were Rust 2727041, K 2036083, K 2059750, Rust 2709833, Rust 2718917,
K 2079416. Every sum was 367500000. The paired process reported 1966080
bytes maximum RSS and 1278384 bytes peak footprint. These are process
totals. The run predates compiler update 1 and covers the clock only.

## Audit after the workaround list

The original Arena budget could differ between Pilot and native. The
encoder now checks a caller limit before fill. The one-block case asks
for 556 bytes with an eight-byte loan and checks the old byte and length.
The two-block case exercises 1071 and 1072. Both tests passed on all
three arms. The 770048-sample local uses 3080192 bytes. The Wasm build
reserves an 8 MiB stack and exercises the session on that instance.

The joined source audit found no unknown calls, duplicate declarations,
dynamic eq_at calls, signed i64 views or exported arena descriptors.
The Wasm stack is passed with two linker arguments. The first launcher
trial used the Xcode toolchain executable directly and printed
`fatal error: 'string.h' file not found`. Capturing clang from PATH
before adding the shim fixed SDK discovery. All 30 integrated tests
passed again. The standalone build passed without the Rust tree variable.

## Compiler update 2

On 378c10b8 and Rust 1.100.1, the clean run from a separate checkout
again passed 16 parity checks and 14 Wasm checks. It rejected all 11
mutations. The integrated suites passed 4 music and 26 audio-player
cases. Native Lean approval stayed at 422 of 499 and Wasm at 455 of
536. The driver now uses the system archiver. Explicit encoder credit
and the boundary tests stay in place. No music case was listed in the
coordinator's silent-findings report.

## Independent mutation sample

The sample covered all ten top-level implementation and declaration
files, excluding the two pure test files. With seed 1 and a maximum
of three faults per file, kmutate found 27 candidates to try. The
record definitions had no applicable change. The full captured replay
refused 14. Seven additional private tests refused another 11.
The two remaining changes and equivalence arguments are recorded in
mutation-survivors.tsv. The sample is separate from the 11 deliberate
mutations in the main gate.

The added checks distinguish an exact 40-byte destination from 39,
reject short mono blocks before publication, and verify that a command
due at the next tick stays queued. Two renders at a fractional frame
rate must advance the clock. Further cases cover gain limits, a
truncated feed, a partly valid PCM tag and the last residual below the
large-angle rounding threshold. The 9-case boundary run repeats two
owned-encoder checks, giving 23 distinct cases with the main 16.

## Clean archive audit

The rerun used the compiler and Rust versions in evidence.json. The
standalone native library built with RUST_TREE unset. The full archive
run passed 17 main cases and 14 boundary cases. Two of the latter also
appear in the main run, giving 29 distinct cases. All 12 deliberate
faults failed at runtime. Wasm passed 15 checks. Lean approved 427 of
505 native sites and 460 of 542 Wasm sites. The remaining sites still
need runtime checks. The adapter passed the original 4 music tests,
26 audio-player tests and 4 new cases that also passed on stock Rust.
The before and after SHA-256 manifests of the archived crate matched.

A zero clock is refused before tick increment overflow. A maximum block
index cannot advance. Slice lengths, queue capacities and frame counts
cross the ABI with checked conversions or with the original saturation
rule. The vectors check truncation before destination length, then left
and right step indices. Q16 interpolation has distinct failures for
multiplication, division and addition. Mix comparisons require the same
NaN class and preserve signed zeros.

I repeated the seed 1 sample after the implementation changed. Of 27
faults across ten files, 24 were refused. A new readiness test covers
a missing request, a future request and a request due now. The modified
conjunction failed on rerun. The three equivalent changes, including
the redundant head-tag shortcut, are in mutation-survivors.tsv. This
sample does not exhaust the possible mutations.

The Cargo artifact list now comes from the running build. The launcher
uses the host clang and only drops the lld option on Darwin. The check
writes evidence to the target directory. The host was Darwin arm64.
Linux x86-64 was not available for an independent run.

## Independent audit and compiler update 3

The Linux audit stopped with `undefined symbol: memmove` on Clang 18.
The bulk-memory build passed the no-import Wasm replay on Darwin. A
Linux host is still needed to confirm the original toolchain. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) and [evidence.json](evidence.json)
for the clean run and generated refusal counts.

The new seed 2 sample covered eleven implementation and dependency files.
Two files declare types only. Of 27 edits, 21 failed immediately. Four
more failed when replayed individually with the new tests for positive
PCM clipping, an empty refill, the two-limb carry and large-angle
reduction. The initial synthetic carry input used the wrong cut. A
direct calculation of the wrapping limb products gives shift 7 and
high remainder 0x1603. Both execution modes and Pilot now agree.

The other two edits leave the observed state and return value unchanged.
The ledger explains the fixed owned-buffer assertion and the redundant
retries on a deterministic corrupt block. A separate regression checks
the failed block and the refused PCM loan. The sampling count is separate
from the 17 deliberate changes in the main check.

## Compiler update 7

The fresh archive and Rust-free build passed on compiler
3214567e49a7c269f30b969994aa3e2fde1541a2. The counts stayed at 438 of
519 native sites and 485 of 579 Wasm sites. All 54 distinct three-arm
cases, 17 Wasm checks and 36 deliberate controls passed. Twenty-three
tests failed at a disabled K binding. The 11 implementation inputs,
vectors and tests are unchanged, so the seed 3 sample remains pinned
to 91ed8193ec878057442a32463ff2c33e4a7b57be.

The shared machine produced the following paired nanosecond samples.
All six rounds agreed on the frame total. The combined process peaked
at 1,949,696 bytes. The spread reflects substantial host contention.

```
tick-frame-count,0,Rust,2939667,367500000
tick-frame-count,0,K,2256875,367500000
tick-frame-count,1,K,2301583,367500000
tick-frame-count,1,Rust,25670750,367500000
tick-frame-count,2,Rust,35671458,367500000
tick-frame-count,2,K,2280458,367500000
```
