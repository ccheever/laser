# Game audio port observations

## Reverse PCM

The inline reverse test supplies the six frames and both windows. The Rust
harness adds a deterministic LCG, capacities including zero, odd inputs,
overlong and empty reads, clear and reuse. Six traces matched on three
native arms and wasm32. Four independent changes failed with wrong answers.
Lean certified the module with 15 of 53 check sites approved. Bounds and
nonlinear arithmetic still carry checks. The two host buffers are sized by K.
At this checkpoint allocation and drop were recorded as partial ownership.

The first [raw pairs](oracle/paired.txt) time both release builds with 2,000
pushes of 1,024 frames and reads of 768 per sample, alternating first arm.
Both have 8,192 live ring payload bytes and 6,144 temporary result bytes,
excluding allocator overhead. The K bridge zeroes the output before use.
The range of the nine observations does not establish integrated parity.
The machine is shared and these are payload calculations, not RSS readings.

Build joins follow LLP 0040.001. The compiler's standalone imports do not
pass record parameters. Rustc must run inside game to select 1.100.1.
On Linux Clang 21 looks for wasm-ld-21. The driver links the existing
toolchain linker under that name in scratch.

## Commands, measurements and resonators

The overlay runs the original tests, including the full division grid, with
generated bindings compiled in an independent rlib. K operates on paired
u64 limbs, 32-word command rows, ordered places and the undo prefix.
The current host still lends allocations and translates public Rust values.
Math's shader expander consumes the pinned core sampling definitions. No
Rust track implementation is called by the generated K. Vendor copies are
unchanged from the local data, math and core directories. In particular, the
frozen core type file is not a second independently maintained schema.
Modal coefficients are transcribed from modal.rs. The host still exposes the
const preset slices. K formats expectation text. The ledger's Rust view is
a mirror required by the borrowed slice API. K computes insertion position,
retention, projection and overflow. Storage and mirror costs remain.

## Wire and sound banks

A shared read/write cursor keeps the first error. For the wire codec the
adapter lends input and scratch rows, then publishes the decoded prefix.
The Rust tests for all three track forms and batch capacity reuse passed.
The bank keeps encoded prefix spans distinct from parameters. This matters
when a decoded default was explicitly present. The mixer can borrow the
same little-endian PCM without constructing Arc sample arrays. K requests larger
stores on decode. The bridge performs those allocations.

## Full mixer

With K rendering the fixed stream, the first integrated run failed three tests.
The digest test printed 0x981e8a7e18808470 and the heard digest printed
0x6b3b5a18f153da38. The seeded clock failure said “after the refusals the
mixer refused: a render continues from tick 335546, not 2..10”. K now applies
that fault on the earlier size refusal as well as allocation failure.

Channel comparison localized the initial difference to the attack-to-sustain
decay. See the lane BLOCKERS.md for a five-line reproduction of the binary32
constant problem. Using typed local lets left 1,315 and 59,536 differing
channels, digests 0xcdcbef563be80730 and 0x9900ac41f3ce6df1. My positive
polyBLEP branch had one extra x term. Correcting it made both streams
bit-identical (192,000 channel samples each), with 130 audio and 4 music
tests passing. Check endpoints, memory, reads and allocation refusal matter
separately from those hashes.

K maintains sorted slots in a dense prefix. Replacement moves whole slots,
including filter memory, and retiring several voices can copy a large
suffix. This differs in cost from Rust's free list. Coefficients are
recomputed once per segment rather than held in an Arc. The adapter
translates command words, lends growable storage and materializes Rendered.
K returns allocation requests before advancing the clock. Limits and work
tests pass on the original global allocators. Explicit storage duplication
remains an experimental cost. Since round 4, the wire and bank codecs take
their input in windows and hold no length in a u32 (see
[Round 4](#round-4-inputs-in-parts-on-compiler-3214567e)). The render
still lends the whole bank data, so it refuses 4 GiB of names and samples.

The observing test build recorded two differences after the assertion suite
already passed. In heard.txt line 268 filter reads were 122 vs Rust 121,
and work.txt line 8 had 132 vs 130. The original constructor stops at
the first filtered sound **by ID**. Searching insertion order produced
the same audio but different work. Count through the lowest filtered ID.
All six traces now compare byte for byte. The observer is separate from
the Cargo run and checks progress, refusal, order and output digests.

## Storage, dependencies and the second audit

After merging port/exact3 at 4c2a6677 I recopied data text and digest,
and copied snapshot 002 text for UTF-8 validation and search. As in
game/data the join takes the prefix before the unrelated case data.
The pinned shader expansion is committed as sampling.lsrk. This is
the stand-in for core's missing sampling module, generated by the
vendored game/math expander from the pinned sampling tokens. It owns
fractional track interpolation and needs no Rust at build time. Core
only published lz and sections on this merge. The audio overlay uses
core to access a real world, admit poses and request cue publication.
The runtime serializer, fixed decimal places and failure messages are
now K. Snapshot 002 number supplies shortest float formatting.

The observer now includes decode, banks, poses and commands. It sees
114 case names, including the seven cases without a mixer. No Rust
tests are edited. The separate Cargo run exercises the allocation
tests without the observer. The native test source and K vector source
are distinct. The long histories exceed the Pilot step budget. Only
bounded fixtures are replayed on all three builds. The native trace
comparison supplements them. The first full Wasm replay ran out of
stack. See BLOCKERS.md for the failing frame and explicit link size.

## Checks and costs before the follow-up

* The two original Cargo packages and their overlaid equivalents each
  passed 130 audio tests (14 unit, 114 integration, 2 doc) and 4 music
  tests. The 6 observed test executables passed another 114 cases per
  side. Their logs compare directly, including command order, 4,527
  pushes, 2,518 render calls, 19 shifts and 46 mixer refusals.
* The native probe tries all proper byte prefixes of the fixed command
  stream and both sound banks. It also flips one bit in each of 2,048
  seeded trials per input. All 27,900 results agree. The successful
  re-encodings are hashed. Rejections compare code, message and full
  receipt bytes. An independent raw PCM comparison covers all 384,000
  channel words. The observer hashes long renders instead of retaining
  every sample of every run.
* Each three-arm mutant changes one function. The runner gives that
  definition and just the affected callers new names, up to one real
  test. Only a false result from all three arms counts. A compiler
  error, timeout or trap cannot count. This measures the named edits.
  It is not an exhaustive check of possible mutations.
* The verifier initially printed six scalar counterexamples under
  --lean --explain. Two were zero divisors. Two were indices outside the
  admitted mixer storage. Two were direct calls outside the caller
  guarantees in generated sampling code. Added a quotient validity
  field, range failures for the index and channel helpers and an early
  return before subtraction when a tick precedes a start. A dedicated
  test replays the six inputs. The caller-side track rule is unchanged.
  No vendor file is patched. The resulting verifier report has zero
  scalar counterexamples, 1,931 of 3,401 sites approved by Lean and
  1,470 residual checks. The separate repair queue still contains
  1,891 bounds or arithmetic diagnostics. The Lean gate passes with
  these checks retained.
* The K ledger holds a sorted live prefix and a separate published
  snapshot because Rust derives equality on the last words it made.
  Clearing keys leaves that snapshot untouched until the next read.
  The two arrays cost 327,680 bytes before the Rust view, even when
  empty. The mixer header and slots cost 131,584 bytes plus 96 per
  bus. A command occupies 256 bytes and the report reserves 160 bytes
  per possible entry, including 256 active slots. These fixed costs,
  scratch vectors and the host's public projections are material for
  small games. The ring comparison is not a mixer benchmark.

The [repeat run](oracle/final-pairs.txt) uses the first integrated library on the
same shared machine. The two ring windows retain the same payload size
as at the first checkpoint. Warm-up, memory contention and execution
order limit what can be inferred from the timings.

For 2,000 push/read operations the earlier nine-pair median was
16,580,226 ns for Rust and 8,417,874 ns for the K path. A separate
invocation of the paired driver measured 2,620 KiB peak process RSS
on Linux. That number includes both implementations and process startup.
It cannot isolate allocator overhead by arm.

That run passed 25 bounded cases on all three arms and in Node.
All 51 single edits returned false on all three arms. The fixed streams
produced `747643874a81c314` and `686a4f375328f7fb` in the Rust reference,
the native adapter, the native K exports and the Wasm K exports.

## Follow-up audit

Merged a4758abd. Checked the joined library and vectors for unresolved
calls against the compiler builtins and the fixed cast and slice method
set. No unknown calls, duplicate names, dynamic eq_at, signed i64 slices
or arena parameters were present. Float expressions using literals are
binary64 expressions or deliberate casts to binary32. The three f32
constants in math are locally bound before arithmetic. Added the precision
regression, a joined declaration and call check and an assertion on
Wasm memory size. The largest fixed payload is 768,000 bytes. Both
build paths now pass -z and stack-size as separate linker arguments.

Adopted the new core motion sampler for track interpolation. Only the
math expansion for the non-track functions remains local. The join
selects the float sampler, leaving its unused colour and WGSL functions
out. The delivery name and pose helpers and core types are copied
unchanged. Base text, fields and number now use snapshot 003. Updated
data text and codec use the same number helpers.

## Follow-up ownership and checks

The earlier storage findings are resolved under the caller-lent buffer
convention in WORKAROUNDS 09, 17, 18 and 37. All ten partial files now
have K requests or results for the decisions formerly left in the host.
K validates the reverse ring loans, publishes ledger view updates and
UTF-8 finding spans, checks the two modal work buffers, commits or clears
a reusable wire batch and owns the bank's implicit master and name spans.
The refusal codebook constructs and compares two tagged leaves in K.
The renderer accepts the allocator's completion before it writes a new
header. The caller owns actual storage, public Rust projections and drops.

K selects world observations and consumes replies for placed shots,
listener scans, changed looks, marked poses, placed rows and debug
restatements. The Rust core provides the observations, including pose
admission with its private store state. Shot cancellation and duplicate
completion are tested. Command undo capacity now covers two edits per
incoming row plus the old prefix. Two placed voices followed by a rebuild
need four undo entries for three commands. A retry vector and mutation
exercise the bound and reversal.

The adapter needs a const expression for sound and bus names in unchanged
tests. A scoped compiler feature in the generated bindings crate selects
the compile-time hash or the runtime K result. The same dispatch selects
the immutable modal view. The native test checks both choices with distinct
input sentinels. This ties the adapter to the pinned rustc and the
availability of const_eval_select. The K build is independent of it.

The final joined verifier approved 2,177 of 3,680 sites. The remaining
1,503 checks stay live. The separate diagnostics count is 1,915. The
Lean gate passed. A scalar verifier call into the new core sampler failed
outside the helper's input domain. The diagnostic from --lean --explain was

    FALSIFIED (confirmed bug via Pilot PBT) gc_sampling_exact_track_past: inputs=[Int(0), Int(1), Int(2), Int(16)] -> Overflow { detail: "integer overflow: -15 outside Scalar(U32) [0, 4294967295]" }

The helper subtracts the two high words after the sampler checks the
track has started. The join makes this helper private to the library.
The regression calls ga_at with these words and checks the constant,
interpolated and finished values. Its mutation removes the correct
pre-start return. The vendored file remains unchanged.

The expanded suite passed 38/38 cases on native, sanitizer, Pilot and
Wasm. All 65 targeted edits returned false on all three test arms.
The native stock and overlay suites each passed 130 audio and 4 music
cases. The separate trace comparison matched all 114 integration cases,
27,900 probes and 384,000 raw PCM words. Both example digests still match.
These results leave untested inputs outside the bounded fixtures and
give no full-length Pilot timing.

The [follow-up run](oracle/followup-pairs.txt) repeated the reverse-ring
workload on the shared host. Median times for 2,000 operations were
20,276,227 ns in Rust and 10,244,539 ns through K. A separate invocation
of the same paired executable measured 2,716 KiB peak RSS for the
combined process. The timing covers the ring only. The standalone
native64 and wasm32 builds passed with RUST_TREE set to an absent path.

## Clean checkout audit on compiler 378c10b8

The compiler changed after the earlier runs. The four game/audio findings
in SILENT-FINDINGS were in the false-positive column. The library builds
with the committed expansion and vendored core track sampler. Arithmetic
on binary32 constants uses typed locals. The regression in
test_ga_precision checks rounding at a tiny increment, the coefficient
product and numeric conversions. The joins check for missing call targets,
duplicate names and unsupported byte comparisons before any replay.

The committed answer vectors are regenerated by the stock Rust oracle
and compared byte for byte. A separate Rust driver constructs the 33
leaf refusals and records the exact typed arguments, receipt and display.
The nested batch refusal 457 is in the original vectors. The limit probes
check conflicting errors, zero and maximum extents, caller buffer sizes,
and whether a refusal leaves publication and the queue intact. A failed
bus lookup returns 463 from K before the adapter restores the original
panic. A view probe also caught a case where make_room cleared an earlier
Rendered value. Reservation now preserves that value until a successful
render replaces it.

The check obtains the compiler revision from the Git checkout containing
the executable. The generated bindings banner had used the caller's
checkout instead. A tar archive produced an unknown revision, leading to
`TypeError: 'NoneType' object is not subscriptable` in the original banner
parser. The check now records the executable hash as well as the revision
and reads the Rust version in the reference tree. A development run
printed `Verified 77 three-arm cases, 65 mutation refusals, 134 integrated
tests` then failed with `./check.sh: line 68: ython3: command not found`
when the script was edited while Bash was reading it. Only the unchanged
archive rerun counts as the final check.

### Independent seed generation

The first kmutate pass accepted 264 of 648 sampled changes. In particular
the short Pilot tests never invoke the full example exports. New cases
isolate controller state, signal shape, first failing wire cursor,
saturation and partial-buffer behavior. A stereo interpolation trial
initially reported `test_ga_stereo_edges Return(Bool(false))`. The
one-shot final sample interpolates to zero, so a quarter of the way from
0.5 it produces 0.375. Looping playback wraps to the first sample.
The short tests now distinguish those paths.

The second pass uses the same default seed and sample limit. For the
long examples, AUDIO_WASM builds the copy, runs the suite and compares
the two entire-stream hashes against oracle/digests.txt. Other modules
use the compiler's Pilot interpreter with a fresh five-million-step
budget per test. The small runner links against the compiler's existing
release artifacts. Building this helper with the reference toolchain
failed with Rust E0514 because the rlibs used another compiler. Selecting
the matching installed stable rustc for the helper leaves the reference,
adapter and Cargo tests on 1.100.1.

The two nonterminating mixer changes deserve separate reporting. At
line 193 replacing the consumption predicate with false leaves a due
event pending forever. At line 309 admitting equality lets the next
segment start and end at the same frame. Both stalled for over 120
seconds on the first run. The second pass uses kmutate's 15-second
timeout for Pilot. Its refused count includes errors during checking,
traps and mismatched answers. Only the targeted three-arm sweep requires
an explicit false return on every arm.

The [repeat sweep](oracle/sweep.tsv) sampled 648 changes across 19 files.
626 were refused, two timed out, and all 20 remaining changes have
[per-edit explanations](mutation-survivors.tsv). Types and constant
fixtures yielded zero candidates. All eight edits of the long examples
were refused under Wasm. The summary script matched every survivor
by file, line and both tokens. The raw kmutate output stays in scratch.
This is a sample of possible faults and cannot establish equivalence on
every input.

The [audit timing run](oracle/audit-pairs.txt) used the release oracle's
bench command after the archive build. Nine alternating pairs for 2,000
reverse pushes and reads had medians of 43,682,989 ns for Rust and
24,950,572 ns for K. Peak combined RSS was 2,820 KiB. Other builds ran
on this shared machine at the same time. These costs cover the reverse
window only.

### Entry coverage and integrated evidence

The checked C entry audit in oracle/entries.py touched 210 of 210 local
functions across the 102 short cases and both full digests. This includes
the local shader expansion, example functions and replay, and excludes
vendored modules. Entry coverage leaves individual branches unmeasured.
The uninstrumented run is the source of evidence.json.

The Linux x86-64 archive of 9be35a80d passed all 102 cases on optimized
native, ASan/UBSan, Pilot and Wasm. Both example hashes matched. All
65 targeted mutations returned false on all three test arms. The stock
and K overlay each passed 130 audio and four music cases. The comparison
of 114 integration traces, 27,900 probes and 384,000 raw PCM words was
byte-exact. The before and after checksums of all 99 archived crate
files were identical. The separate standalone native64 and wasm32 builds
passed with RUST_TREE unset. No macOS host was available.

The joined library's Lean gate approved 2,205 of 3,703 sites. The
remaining 1,498 checks stay live. The diagnostic count was 1,906 with
the same direct pre-start counterexample in the private core helper
described above. The function-entry driver and independent seed sweep
are optional experiments separate from the regular check.

A second Linux archive at 2637c4a4a ran with an initially absent
CARGO_TARGET_DIR. This isolated the build from an overlapping K-only
run that used the first archive's output directory. Both complete runs
produced byte-identical evidence.json files. All 101 files in the
second archive retained their checksums.

## Independent audit response on compiler 2f0700f0

The [response](AUDIT-RESPONSE.md) records the reproduction, the
fixes and the test mapping for all 24 edits in the review of
d45a2a5d3. The old check accepted five known wrong answers among the
eight edits that survived it. Two more changes were observable in
a release flag and a manually supplied signed-zero level. The only
unchanged answer is the dB calculation at the exact floor.

The first F1/F2 run reported `0/2 passed` on all three arms. For
release the pre-fix adapter reported `counter 2 800 805 18
4897b3db491c7666` where stock reported `counter 2 0 0 18
4897b3db491c7666`. The matching digest alone concealed this error.
The new profile clients matched on 214 observations per profile,
including 54 slice panics. Both profiles check zero sign and text.
The public checks compare NaNs by class. Raw encoded bytes retain
their original representation. The math calls go through the
existing game math port of libm 0.2.16, hardware square root and
the local falloff series. No platform C math comparison applies.

The K-only builds passed with RUST_TREE unset. The verifier approved
2,210 of 3,709 sites with 1,499 residual checks, 310 of 497 functions
verified and 1,912 diagnostics. The one direct private core helper
counterexample remains outside the guarded caller's domain. The
optional entry audit reached 211 of 211 local functions in 128 tests
and both full examples. The earlier reverse PCM timing and memory
measurements above apply to that workload and compiler only.

The fresh default-seed sweep initially left seven clock, twelve mixer
and nine voice edits alive, plus a mixer timeout. After adding direct
cases for saturation, cursor ties, live slots, render storage, sum
order, controls and envelopes, repeats of these files rejected 118
of 120 and left two equivalent clock changes. Counting the other
modules gives 628 refusals and 20 explained survivors from 648.
The prior run and its timeouts are retained above. The example
mutants used Wasm and the other sampled mutations used Pilot.
The sweep and entry instrumentation run separately from check.sh.

### Generated byte comparisons

Seed 0x21638fc4 exercises valid and malformed command batches, names,
bank parts, filters, sources and cue payloads. It includes tag sweeps,
empty and maximum lengths, truncation and trailing bytes. A stock
process writes each framed answer and the K adapter checks it in
order. The comparison stops at the first discrepancy. Successful
decodes include re-encoding. Failure observations include the reused
batch, bank receipt and delivery panic message where applicable.

| Public entry | Answers | Refusals or panics |
|---|---:|---:|
| decode | 274773 | 725227 |
| decode_into | 274773 | 725227 |
| decode_seeded | 320764 | 679236 |
| Audio::decode | 41222 | 958778 |
| Audio::decode_plain | 34924 | 965076 |
| Audio::decode_seeded | 79722 | 920278 |
| Commands::from_delivery | 993292 | 6708 |

All seven million comparisons matched. A separate negative control
instrumented 107 ABI entries. Its ordinary output matched Rust and
the four bypass runs all diverged as required. The adapter continues
to lend storage and supply world views. Its derived Audio debug view
prints the internal K rows. The public display and receipt comparisons
use the refusal formatting path.

The Linux x86-64 archive of ef7bf9672 retained all 111 crate file
checksums through the complete run with existing Cargo caches.
The 128 tests passed on all three arms and Wasm. The 91 targeted
edits produced 89 explicit false results and two specified overflows
on all three arms. Stock Rust and the overlay each passed 130 audio
and four music tests. The native comparison matched 114 integration
traces, 27,900 probes and 384,000 binary32 PCM words. Both full
example hashes were unchanged. No macOS host was available.


## Round 2 and round 3 audit response on Laser 91ed8193

See [the response](AUDIT-RESPONSE.md) for the inputs that broke
the earlier port, the runtime bypass controls and the disposition
of G1, G2 and R3-1 through R3-4. The second report arrived with
the third. Both had audited the same game/audio source. The reviewer
measurements are independent of the runs recorded here.

### Reverse history and memory

The original ring encoded the capacity and head as u32 and required
a loan covering every sample. Two channels made a 2^31-frame ring
impossible. The old adapter panicked at binding at 2^31, 2^32−1
and 2^32. The repaired ring uses u64 positions and requests bounded
windows in the same storage. A logical position is narrowed only
after subtracting the base of its window. Both transfer directions
split at the physical end. For a ring that fits one loan the original
fast path can wrap multiple times per call. The largest native test
allocates a 32 GiB zeroed Vec with lazy pages. It writes three frames.
The separate K tests use small buffers with far-end metadata to
exercise wrap. They do not populate a 32 GiB ring.

A later test of capacities whose byte layouts are impossible found
that 2^63 and usize::MAX gave the wrong panic message. The stock
operation multiplies the frame count before it checks the Vec layout.
The initial result was `test_ga_wide_ring Return(Bool(false))`.
Both errors are now signaled in K and mapped to their Rust panics.

The [new measurements](oracle/wide-pairs.txt) use the optimized oracle
built by check.sh. For each of nine alternating pairs the driver
pushed 1,024 frames and read 768 at offset three, 2,000 times. It
checked both buffers for equality between pairs. The median times
were 10,868,235 ns for Rust and 8,096,922 ns for the K adapter. Peak RSS
of the combined driver was 2,636 KiB from /usr/bin/time. These
figures describe the small ring on a shared Linux x86-64 machine.
They do not estimate resident memory of a fully written wide ring.

### Controls and fault sweep

The old bypass controls let complete Rust replacements through.
Instrumenting real tests exposed the difference between public
entry points, internal K helpers and the standalone digest exports.
In a separate scratch overlay I restored the Rust wire, ledger and
reverse modules together, with the original tick helpers. The six
focused tests still passed. They lost 18 previously observed calls.
The complete control requires witnesses across all the clients.
For each of the 90 adapter entry points, a reached early return with
a distinct error must fail a previously passing test.

The sweep seeded 40 faults in each eligible file and all eight in
the digest exports, using kmutate's seed 1. On the busy machine I
used a smaller copy root for most runs. Each run replaced the file
under test with the copy in KMUTATE_ROOT and joined that file with
the remaining modules and committed vectors. The changed sampler
preceded the shared core suffix. The short runner used the Update 5
Pilot rlibs. The digest run used Node and the Wasm build. A repeat
after adding receipt and equality checks rejected 39 of 40 changes
in refusal.lsrk. The remaining arity branch returns zero on both
paths. A repeat after the wide-ring changes also rejected 39 of 40
in reverse.lsrk. The equality case at the end of a window returns
zero either way. The [table](oracle/sweep.tsv) covers all 19 files,
including the two with no candidates. The [survivor notes](mutation-survivors.tsv)
give 21 equivalences for this sweep and one for audit edit L.

### Compiler and host

Update 5's Lean gate approved 2,300 of 3,817 sites. It reports
312 of 501 functions verified, 1,943 diagnostics and 1,517 residual
checks. The 65 ring residuals include 24 in read, 18 in loan and
13 in push. Debug leaf formatting has eight. The checked operations
remain active. The one counterexample reported by --explain is still
the private core helper called directly before track start. The
public guard regression passed. No vendored helper was edited.

The K-only build with RUST_TREE unset passed on native64 and wasm32.
I retried the two full examples with 200 million Pilot steps per
test after Update 4 changed slice handling. Both passed, including
ASan/UBSan and optimized native, with no fuel exhaustion. The
supplementary driver is oracle/full.sh. The earlier statement about
the Pilot budget describes the older compiler and run settings.
macOS arm64 was unavailable.

### Update 5 archive run

I exported the crate at afa292701 with the three published base
sources and reused the Cargo cache. From that export I ran
`./check.sh`, `bash oracle/full.sh` and `python3 oracle/entries.py`.
The before and after SHA-256 manifests matched for all 118 crate
files. The K source hash in evidence.json also matched the build
with RUST_TREE unset.

All 135 cases passed on optimized native, ASan/UBSan, Pilot and
Wasm. Both 96,000-frame examples matched on all four paths. The
short tests and the two examples together reached 215 local
functions. Stock and overlay each passed 130 audio tests and four
dependent tests. The 114 traced integration cases matched on
27,900 probes and 384,000 f32 PCM words. Seven byte readers matched
on a million generated inputs apiece. The check rejected all 90
individual bypasses and all 100 targeted mutations.

## Round 4: inputs in parts on compiler 3214567e

The round-4 audit found that the wire and bank codecs panicked through
K where stock Rust answered, at a batch of 38,347,922 commands, at
1,744,830,451 bytes to `decode` and at 2^32 bytes to the bank
decoders. The cause was u32 slice lengths and a decode workspace
sized from the input. The steer asked for the input to be taken in
parts. This section records that change and what it cost.

### Design

[observed] The codecs are now resumable K state machines over a
caller-owned state array: `ga_wire_begin/read/write` with 24 words and
`ga_bank_begin/step`, `ga_bank_write_begin/write` with 32. Each call
names the next window by u64 start and length and the rows it wants.
The host lends exactly that range. K reads an item only when the window
holds all of it (the longest command is 100 bytes, a sound's fixed
fields 64) or reaches the end of the input. Offsets, refusals and
receipts therefore equal a whole decode. That equality is tested for
every window and row budget from the minimum up
(`oracle/windows.lsrk`, `oracle/banks.lsrk`). A bank row records its
samples' offset and length instead of copying them. Names and instance
keys are hashed in parts (`ga_named_part`, `ga_key_begin/part/end`).
Registration checks room with u64 lengths (`ga_bank_room`) before the
host grows its buffers.

[observed] The host still owns the windows, the Vec growth, the copy
of sample blobs after a bank decode, and the mapping of stage 4 (more
than 2^32−1 commands) and stage 7 (a bank section over 32 bits) to
stock Rust's panic text. Row arrays and the mixer's buffers are still
single slices. `sound.rs` and `mixer.rs` stay partial for that reason
(see [coverage](coverage.csv)).

### Correctness evidence

All figures are from the final clean `./check.sh` of 2026-12-15
([evidence.json](evidence.json)) unless noted.

* [observed] 149 K cases passed on optimized native, ASan/UBSan and
  Pilot, and 149 in Wasm. The Lean gate approved 2,529 of 4,204 sites
  and verified 323 of 522 functions (2,161 diagnostics, one
  counterexample, the same private core helper as before).
* [observed] `oracle/large.sh`: stock and overlay printed the same 36
  lines with no panic. The lines cover the audit sizes and their
  neighbours, refusals past 2^32 in a bank, 4 GiB + 2 byte names,
  sample blobs to 1.5M samples, round trips to 2,000,000 commands and
  `encode` of 38,347,921 and 38,347,922 commands.
* [observed] Generated comparisons, one million inputs per entry,
  equal on stock and overlay: `decode` and `decode_into` 274,773
  accepted, `decode_seeded` 320,764, `Audio::decode` 41,222,
  `decode_plain` 34,924, `Audio::decode_seeded` 79,722 and
  `Commands::from_delivery` 993,292.
* [observed] Bypass control: 98 of 98 entries rejected when they
  return early, and 98 of 98 when K's answer is perturbed (96 by
  flipping, 2 by stepping a size down). The audit's B7 fault, reseeded
  in a copy, fails with `Adapter answers that ignore K ['ga_ratio']`.
* [observed] Targeted mutants: 109 of 109 refused on all three arms.
  The update 7 `kmutate` sweep of the edited files is recorded in
  [the sweep table](oracle/sweep.tsv), and each survivor is either
  covered by a new vector or explained in
  [mutation-survivors.tsv](mutation-survivors.tsv).

### Misses during the change

* [observed] The first answer-fault run found six entries whose
  perturbed answers passed every test: `ga_crossings`,
  `ga_impact_defaults`, `ga_offset`, `ga_receipt`, `ga_ring_request`
  and `ga_queue_room`. The adapter used each answer, but no test
  checked it exactly. Exact tests and a decrement mode fixed them (see
  [the audit response](AUDIT-RESPONSE.md#f3-the-bypass-control-now-shows-ks-answer-is-used)).
* [observed] The update 7 sweep left 6 of 40 wire faults and 9 of 40
  sound faults alive. Eleven needed vectors: the curve byte refusal,
  exact buffer sizes, header words on a failed header, the seed-58
  linear model, the distance mask, master span rows and tight output
  buffers. Three are equivalent and documented. One lib fault (a part
  that is not UTF-8) needed a vector.
* [observed] My first large-input harness gave a noise source 21
  bytes instead of 20. Both sides refused it alike. The stock-side
  panic check caught the harness error.
* [observed] Two targeted mutants (`window_floor`, `long_name`) were
  first paired with tests that could not see them. Another was refused
  by a bounds trap where `mutate.py` requires a false return. Each is
  now paired with a test that returns false.

### Cost

[observed] `oracle/codec_bench.sh` (supplementary, not in the check)
times four workloads chosen before measuring: W1 `encode` of 2,000,000
commands, W2 `decode` of those 26,000,032 bytes, W3 `Audio::encode` of
64 mono sounds of 100,000 samples, and W4 `Audio::decode` of that
bank. Each run takes the median of 9 repetitions after a warm-up.
Five stock and overlay runs alternate. Output hashes were equal in
every run. The machine was shared with a load average near 100, and
there was no other noise control, so the evidence is weak. The Rust
rlibs come from the dev profile (optimized, debug assertions on),
alike for both sides. The K library is built with -O3.

| Workload | Stock ms (5 pairs) | K overlay ms | K/stock median (range) |
|---|---|---|---|
| W1 encode | 74.0 75.3 73.1 75.3 73.0 | 133.1 102.3 129.6 117.0 83.3 | 1.55 (1.14–1.80) |
| W2 decode | 112.6 134.8 84.4 84.3 86.8 | 169.2 158.2 145.0 162.0 111.3 | 1.50 (1.17–1.92) |
| W3 bank encode | 48.4 46.6 36.4 37.0 36.3 | 16.5 16.7 16.5 17.4 12.2 | 0.36 (0.34–0.47) |
| W4 bank decode | 6.1 6.1 4.5 6.1 4.8 | 0.6 0.6 0.6 0.8 0.5 | 0.10 (0.10–0.14) |

[inferred] W1 and W2 were slower through K in all five pairs. The
windowed reader adds a state round trip and a window lend for every 4
commands in the adapter (`STEP=4`, `WINDOW=100`). The command rows are
also translated to and from Rust values. W3 and W4 do different work
on the two sides: the overlay keeps a sound's samples as bytes in the
bank data and copies blobs, while stock converts each sample to `i16`
in an `Arc<[i16]>`. That is not a like-for-like comparison and is no
claim that K is faster. Larger adapter windows are the obvious next
measurement. Rust stays in place.

[observed] The large-input clients each peaked at 8.4 GB resident on
both sides, dominated by the test inputs. A single run took 31.3 s on
stock and 65.1 s on the overlay. The final clean check took 886 s and
peaked at 8.4 GB resident.

### Language and library observations

* [inferred] A borrowed byte view with a u64 length would let the
  one-pass decoders stay one pass. The window protocol added about 520
  net lines of K and adapter (767 added, 251 removed) plus nine
  tests. A K-side reader over host
  pages would serve too. Either is a language or library change worth
  a sub-RFC. I did not draft one, because the brief bars other agents
  and reviewers and the panel could not be run.
* [observed] `as_mut_slice().take(n)` yields a shared slice. Corrected in
  round 5: `as_mut_slice().take_mut(n)` narrows a mutable buffer
  (WORKAROUNDS item 75). The second fixed array this note led to is gone.
* [observed] A test whose loops break inside a byte-literal loop
  failed the wasm32 Lean cutpoint check. Moving the body into a helper
  with explicit bounds passed.

## Round 5: make_room, mixer scenes and hashed sweeps on 3214567e

* [observed] `Mixer::make_room` now asks K (`ga_make_room`) for its
  sizes over u64. Rust only reserves. The adapter's 2^31-frame and
  2^27-command panics are gone, and its overflow panics now carry
  Rust's messages. `oracle/large.rs` has 11 `room` lines, equal on
  both sides.
* [observed] The mixer sweep's 40-fault sample changed when the
  file's site count changed, from 1,142 to 1,211 sites. The new
  sample found 7 real vector gaps that the earlier 40 of 40 had not
  reached. A clean sample is evidence about that sample only.
  `oracle/scenes.rs` now records 24 stock debug-mixer answers,
  including the seeded faults, and each of the 7 fails a scene.
* [observed] Friction:
  * `out` as a parameter name failed again, with LSR0002 "expected
    parameter name".
  * A grouped parameter list `bank, batch: Slice[u8]` silently gave
    `bank` the byte type (LSR0105 at the call site).
  * `oracle/audit.py`'s builtin list lacked `take_mut`. A full check
    failed on it after 84 s.
* [observed] What Rust still holds in mixer.rs: backing storage, plus
  every buffer lent to K as one u32-length slice. The bank data is
  lent whole to the render. That is the one blocker (a slice length
  above u32), with a repro in the lane's repro/wide_slice.lsrk.
* [inferred] Evidence is weakest where Rust and K differ only at
  sizes no test can allocate: banks of 4 GiB or more read by a render,
  or 178,956,971 or more rows. The rows say so, and no timing was
  taken this round.
