# Gesture session study

## What runs

The bridge takes motion events, converts the lifecycle tags to the stable
C state and publishes the entire batch. A batch can contain both a
lifecycle and haptics or commits. Two independent FIFO stores retain the
latter. K scans the old live prefixes and new tags to compute grants.
A short grant for either transfer array leaves both queues unchanged.
A detach first excludes both old prefixes for the removed node, then
includes cancellation events from the runtime. The same node can occur
in both sets. Filtering after concatenation would lose a cancellation.

The source snapshot is a synchronous callback. Gesture code has no right
to read a scene, decode a Held pointer or keep a borrowed ID. The
projection copies the row while it is live. K checks the UTF-8 split and
geometry, builds a stable list/slot/handle permutation and chooses the
first matching list for duplicate IDs. A header with zero lists still
needs to clear a previously populated owner. The consumer uses the
frozen AppleReorderRow contract. The isolated tests supply the original
Rust snapshot producer and both scene layouts.

The published Exact3 motion group supplied its K engine, runtime,
recognizers, parser, reorder implementation, math, number conversion,
UTF-8 and typed Rust facade. No additional Exact3 crate was implemented
here. The local join reuses its num_utf8. No direct platform math call
was added in this group. The original motion data and files in vendor
are unchanged. The motion archive has the applemotion prefix.

## What the comparisons show

The oracle compiles the reference gesture module with the original C
row declarations and stock exact-motion. It appends a probe for private
state. The adapted oracle substitutes the four facade files and the K
motion library. The same driver runs both. Raw output includes the
lifecycle order, partial haptic drains, both remaining queues, commit
wire IDs, caps, errors and raw floating bits. Queue inputs use an LCG
seeded with 0x69a41b2d. The 191 rows break down as follows.

| Input | Count |
|---|---:|
| Pointer batches | 24 |
| Stateful event, detach and independent drain sequences | 40 |
| Three-batch accumulation and detach | 1 |
| Observation clock including NaN | 6 |
| Nine-component viewport checks | 63 |
| Reorder payload limits | 6 |
| Style updates | 21 |
| Idle target comparison | 5 |
| Scroll arbitration | 25 |

A portable replay starts at the observed motion batch for pointer cases.
The end-to-end native comparison also runs the recognizer. Only the
native tests exercise the physical visitor and pointer ABI. The six
focused tests use three original gesture unit tests, two snapshot tests
and the unchanged exact-apple-images consumer. They do not establish that
the full Cargo suites pass. The portable component uses the same K source
on all test arms. K-only tests cover short grants, stale completions,
invalid geometry, callback ordering and private projections.

## Friction and misses

* The three K replay arms caught a deleted slot-height guard in isolation.
  One original Wasm fault run accepted it. The specific cause was not
  established. Each run now creates a fresh directory for the source,
  schema and module. A separate case distinguishes signed zero, the
  smallest positive subnormal, negative values, infinity and NaN.
* The first queue trace used a runtime upper bound from a header. Lean
  rejected the cutpoint and all forty callers. The test now stops at
  the live length inside a loop over the fixture capacity.
* A grouped edit declaration left only the first slice writable. Each
  mutable destination now has its own edit qualifier.
* Cargo emits hashed rlib paths. Using the directories from the build
  messages fixed an initial E0463. The motion crate forbids unsafe code.
  Its generated FFI bindings have to be compiled as their own rlib.
* The updated check samples faults with seed 43. Twenty-four per file cannot establish
  complete boundary coverage. Handoff, registration failure and the full
  drag and spring sequence have more native than portable coverage.
* The header and transfer plans use lent scratch space. Persistent queue
  data lives in K arenas. Rust still owns the typed event batch and parts of
  the invocation sequence. The host also holds string and event objects
  across a borrowed call, maps typed errors, and drops the two opaque
  owners. The Rust adapter is substantial and stays outside port totals.

## Pin change

The motion build on 91ed8193 failed Lean certification for base_cbrt,
base_m_f_large_angle and the decimal readers and their callers. A seven
line function with a loop ending at a fresh local unsigned remainder
reproduced the cutpoint error. The temporary join expands just five
bindings at this pin. For unsigned x and positive n, floor(x/n) times n
cannot exceed x. Subtracting that product returns exactly x modulo n.
The release build passed the same Lean gate. The committed vendor copy
was left intact. On 335a4d45 the original join verifies without this
workaround. The same pin accepts the K owner with a shared type import.

## Earlier changes on 91ed8193

The old adapter compared x and y when deciding whether a target was
already current. The stock engine also compares z, w and the colour
space. Five new Rust observations isolate those fields and signed zero.
The first benchmark started before this edit linked a stale API and
failed with E0425 for apple_gesture_target_equal. The first full check
was interrupted for the fix. Both were restarted from the K build.

A complete C trace is compared to the stock executable. For each of 23
entries a separate process returns early from that entry. A counter in
the test copy of the generated binding advances only after successful K
calls. This detects missing calls even when the default answer equals
the real result. It establishes entry coverage for the exercised paths,
not exclusive K ownership of their implementations.

The generated driver builds a stream from DSL templates and raw bytes.
The stock executable emits one program ID per input. The paired process
compares each ID, UTF-8 validity, split and staged bytes. This checks the
Apple registration result, not every internal AST or error message.
The normal replay separately compares errors and public output.

The queues now store numeric haptic columns and tagged commit rows.
K owns byte offsets, optional-key presence, term selection and refusal.
The remaining borrowed getter affects the field, initialization, getter
and publish at lines 40, 59, 257–259 and 282 (6/1500). The reproducer
under repro/ fails even for a batch of u64 values. The host still lends
storage and projects the borrowed typed slice. This count measures the
direct loan sites only. It is not a completion percentage.


## Persistent storage

The owner uses separate haptic and commit lifetimes. The output indices
for retained commits are strictly increasing, so each destination lies
at or before the corresponding source. A left-to-right copy preserves
unread bytes even when a survivor is larger than the removed prefix.
The test removes a one-byte item before a four-byte item and checks both
remaining payloads. It also checks a short byte grant and a stale index.

A direct drain on the owner's u64 arenas produced LSR0107 for
`as_mut_slice`. The adapter lends temporary columns to the K drain and
saves the live prefix back to the K owner. The host never stores a
pending typed commit or haptic across calls. The store uses u32 element
counts and at most 2^32−1 bytes in the compacted pool. The generated
owner binding also refuses slice arguments over i32::MAX. The native Rust
projection expects those grants to succeed. Exhaustion can fail an
assertion in the adapter. The unbounded Rust API does not promise this
limit, so giant allocations remain outside the comparison.

The first fault pass exposed masked comparisons in the style guard, short
queue headers, overlong haptic grants, UTF-8 checks for non-leading
fields, positive completion statuses, hidden rows and bounded overlay
outputs. Two further faults exposed the full-pool refusal and reuse of a
compacted descriptor. The append method accepts a byte limit. The native
adapter supplies u32::MAX and the test fills a six-byte grant exactly,
rejects an overrun and reads the replaced descriptor.

After moving the queues the first skip run reported
`missing K completion take_commits` on the unmodified trace. It observed
only the scalar API. The K owner has a separate generated status decoder.
The test now observes both after success, requires instrumentation of
each generated method and still injects an early return into each C entry.
The run was restarted with those changes.

## Timing and memory on 335a4d45

The stock and adapted drivers each register a detent DSL, send down,
move, move and up, drain both queues and drop the session 1,000 times.
Each process reported checksum 27,000. Both drivers use optimized rustc,
abort-on-panic and one codegen unit. Stock motion uses the release
profile. The adapted driver links both Lean release archives. The timed
interval covers the transactions. Peak RSS covers the whole process.

| Median of seven pairs | Time in ns | Peak RSS in bytes |
|---|---:|---:|
| Stock Rust | 281306625 | 2785280 |
| K and typed adapters | 646281459 | 3014656 |

One warmup pair preceded the seven alternating pairs in baseline.json.
The measured K path took 2.30 times as long and used 229,376 additional
bytes at the median. The host was shared and busy. The driver includes
FFI calls, owner creation and temporary column copies. This experiment
does not separate those costs.

## Private Rust test access

The first focused build after the storage change stopped with E0609.
The unchanged test at gestures.rs:1101 reads
`session.pending_commits.iter()` to compare node IDs before detach.
The owner binding now has that field name. Under cfg(test) its iterator
projects a node at a time by calling read_commit with an empty byte grant.
It stops at the owner's first invalid index. It neither maintains a
mirror nor consumes a pending row. The three gesture tests and the
foreign visitor passed in the focused native driver after this fix.

## Earlier differential coverage on 335a4d45

The 335a4d45 gesture join had 210 approved and 107 residual sites under
Lean. The native owner build reported the same 210 of 317 sites. Each of
native O3, native ASan/UBSan, Pilot and Wasm passed 200 cases. The Wasm
release replay was 59,446 bytes with 1,122 approved and 177 residual
sites. All 184 adapted rows agreed with the Rust reference at fa6a2bcc,
built with rustc 1.100.1. All 23 entry skips were rejected.

Of one million registration inputs covering all 256 byte values,
730,480 were UTF-8 and 168,477 returned nonzero program IDs. The same
one million strings passed the byte-split comparison. Every mutated
copy ran the join and committed reference replay in Wasm. Seed 19 gave
12 refusals in each of bridge, queues, snapshot, reorder, payload and
store. These 72 samples do not constitute exhaustive mutation coverage.

The joined sources had no duplicate declarations, dynamic eq_at needles
or signed i64 slices. The gesture implementation had no f32 use and no
fixed local arrays. The largest replay array was 324 bytes. Motion uses
typed f32 arithmetic and its largest local was 3,264 bytes. The audit
also checked all 13 vendored base files against published snapshot 006.

## Earlier integration and failures on 335a4d45

The first check on 91ed8193 was stopped after discovering the target
comparison bug. The replacement was superseded by the new pin. On
335a4d45 the owner instrumentation and then the private-field test
needed the changes above. The final full check exited 1 on integration
alone. The initial and final sweeps used the same compiler, K inputs,
vectors and portable tests. After the compiler guidance changed, the
final invocation reused the 72 matching samples. A further call to
the mutation stage checked every row against the previous result and
added its pin and hash metadata. A clean output tree runs the samples.

The isolated session driver passed five cases and the isolated image
consumer passed one. Cargo passed the image gesture consumer on its own.
The combined session and inputs run passed 138, failed two and ignored
two. Of these, inputs passed 58 and ignored two. Session passed 80
including all 47 unit tests. No test source was changed. These counts
overlap the focused cases and are not additive.

The image lib tests stopped with six E0308 errors at input_order_tests.rs
lines 105, 194, 252, 336, 420 and 498 (None passed to a bool parameter)
and E0502 at navigation_tests.rs line 127 (revision read during a
mutable borrow). The Swift source tests reported “Swift has 23066 lines,
ceiling 23000” and “ModuleCarrier.swift contains process state: static
var”. The same two tests failed on unmodified Rust. The full diagnostics
and exits are in evidence.json.

The default Node repository gate ran out of time after 61.86 seconds.
Node 24.18.0 passed budgets, timed out on the budget tests, issues and
LLP references, then reported “Gate exceeded its 60-second budget” and
four failures in 61.61 seconds. Separate checks passed seven budget
categories, 22 regression tests, issue format and 2,169 references in
328 LLP documents with zero errors or unchecked references.

## The independent audit and Update 7

The old generator consumed low bits at evenly spaced points in its
cycle. Forty rows concealed a serious gap in the batch lengths. After
switching bit ranges, 35 rows exercise a batch with at least two
events. One additional trace carries node zero across reservations and
checks both queues after detach. AUDIT-RESPONSE.md records the four
K mutants that escaped and the observable controls for two adapter
bypasses. Merely counting the number of K completions did not detect
a correct Rust answer substituted after a call.

The shared hook contract now runs at haptic emission and snapshot
collection. The K owner stores validated visitor rows and their bytes
and clears both after the last projection. It records typed event loan
IDs separately from its pending queues. A second queue of the same
events would allow duplicate drains. Lending the provider's actual
typed slice still needs the native lifetime described in NOTES.md.

On 3214567e the seven pairs in baseline.json all returned 27,000.
For each block of 1,000 transactions, the stock median was 555.38 ms
and peak RSS had a median of 2,818,048 bytes. The K facade took
1,335.45 ms and 3,080,192 bytes. The samples include adapters and motion.
The host was busy with other builds, so these timings do not isolate
the cost of any one change.

The first 144 mutations on this pin left seven survivors. Two checked
queue capacity, four touched completion or snapshot validation and one
hid a failed commit byte push. The initial queue fixture left spare
storage in both destinations even when its transfer arrays were full.
For the append failure, reducing the logical grant was insufficient.
It exited one check earlier than the allocation. The portable test now
calls the production copy loop with arena_new(1). Turning its failed
push into success caused test_gesture_bounded_commit_bytes to fail.
Only the unpublished suffix can be dirty. The next append starts at
the same offset. See AUDIT-RESPONSE.md for each input.

### Rerun notes on 3214567e

The repository gate on Node 24.18.0 reported ETIMEDOUT for all four
subcommands, “Gate exceeded its 60-second budget” and “5 check(s) failed
in 72.71s.” Running the commands separately succeeded. All seven cap
categories and 22 regression tests passed. Issue formatting passed.
ref-check counted 337 LLP documents and 2,305 references in 60,863
files with zero errors or unchecked references.

A stale scratch directory in an intermediate sweep paired the new store
test with a copy staged before the helper was extracted. kmutate reported
“the command does not pass on the unchanged copy (exit 1 after 5 s)”
and seeded no faults for that file. I discarded that attempt. The runner
now stages the current sources per file under the sweep lock and checks
the input digest again before it saves a new result. In the first test
draft the K parser also rejected a local named fail with LSR0002.
Renaming it rejected fixed the test.

The first extraction exposed a second fault in the calling owner.
The sweep rejected 23 changes but accepted success on helper refusal.
Moving the byte-limit check inside the helper connects both failure
paths to the same return in the owner. The existing one-byte-short
test now exercises the return even with an unbounded production arena.
A direct bounded owner constructor was rejected as private. A test of
the helper with an explicit arena remains useful for the physical limit.

The initial full check returned 1 with both the Cargo failures and
the missed owner return. I stopped an intermediate check after changing
the grant path, then restarted the final check, store sweep and benchmark
in foreground sessions when the host stalled. Only completed measurements
of the final sources count. The original integration failures are also
recorded in the earlier sections above.

With the limit check in the helper, a fresh sample rejected 22 faults
and exposed two more allocation returns. The supplemental Wasm entry
uses a one-byte record arena and an eight-byte haptic node arena.
It executes the current owner code directly. The common trace still
runs first with production capacities on every seeded copy. A mutant
must pass both entries to survive. These budget tests check the actual
refusal result and the next observable operation. They do not model a
platform allocator abort or establish that arbitrary giant rows fit.

## Final verification on 3214567e

The release owner passed Lean with 254 approvals and 123 residual
sites. Native O3, ASan/UBSan, Pilot and Wasm each passed 217 tests.
The 111,182-byte Wasm replay had 1,332 approvals and 211 residual
sites. The two extra bounded-owner Wasm probes passed. All 13 base
files matched the reviewed snapshot. All 191 native rows matched and
all 144 final seeded changes were rejected. The generator covered 256
byte values, 730,480 valid UTF-8 inputs and 168,477 registrations.
There were zero mismatches in one million registration and one million
split comparisons. F2 and F3 both rejected a discarded result.

The full check exited 1. The only remaining failed stage was integrated.
The session and inputs run passed 138, failed two and ignored two.
Both Swift checks failed on stock. The image consumer passed separately.
The library tests still failed with six E0308 and one E0502. See
REPORT.md and evidence.json for the breakdown. After the last additions
the repository gate again timed out with five failures in 61.66 seconds.
The separate components returned zero. The reference check covered 337
documents and 2,371 references in 66,335 files with zero unchecked.

A final Node 24 retry passed the seven cap categories, then timed out
during the regression tests. Issues and references also timed out.
The command reported four failures including the time budget in 61.14
seconds. The component results above are from independent runs.

## Event payloads and clock comparisons on 3214567e

The pre-edit group run refreshed all counts on this compiler. Its only
failing stage was integrated. The original Rust image tests have seven
compiler diagnostics, and two Swift inventory tests fail on stock too.
The new differential gate compares primary diagnostic codes, messages
and locations in the stock and adapted Cargo builds. It also compares
the names of failing Swift tests, checks both visitors and requires a
passing standalone consumer. A stock failure still prevents rung 3.

AppleGestureFrame is local to store.lsrk. Only the owner names that type.
It retains program, property, target presence, commit and colour flags
and all six numeric words. A stable zero-based loan ID selects its row.
The K plan reads the staged haptic kinds. Commit selection and the copy
from the staged byte arena to the pending one also run in K. Clearing
the next frame leaves pending commits intact. The Rust side converts
the exact-motion variants and supplies temporary column buffers. It must
retain the original event slice by the lead's provider contract. The
numeric loan reproducer fails on line 8 even without a sum or strings.

The first optimized comparison differed on clock row 48. After a
negative-zero input the adapted clock ended at negative zero. On this
arm64 host stock ended at positive zero. Reorder advance in the vendored
motion dependency selects its first operand on an equal timestamp. K now
resolves zero ties for the target before dispatch. The runtime still
gets a nonzero earlier time unchanged. The new comparison prints clocks
between calls and runs an optimized Rust max probe on all four zero
pairs. The reduced comparison matched 319 float rows and 1,024 inputs
each for registration and splitting. Only NaN results compare by class.
The non-arm path has portable tests but no x86-64 hardware run here.

The original store sample rejected 37 of 40. A mutation refused a
payload that exactly filled its byte grant. append_batch now takes
the caller's byte limit and checks the widened sum. The facade grants
u32::MAX. The small fixture tests three bytes with limits two and three.
Another accepted a short cue column. The new vectors shorten each
column independently. The third allowed the first index after the live
prefix, now exercised on the empty queue. All three sites were sampled
again and rejected. The second store run rejected 39 at the fixed
Wasm stage and one at the full stage. The bounded owner uses the
unchanged production methods with four small arena grants.

The retained samples for queues, snapshot, reorder and payload have
unchanged implementation, fixed vectors, tests, vendored sources and
compiler. The previous fingerprints and raw result digests were checked
before including the pin and vendor bytes in the new key. Both edited
files use seed 43 and at most two jobs. A selected-entry replacement
runs the original Rust implementation on a stock session with a real
unrelated K completion. The trace checks the operation names required
for that entry. Separate changed-answer controls cover twelve C results
and the two earlier scroll and drop cases.

## Final group results for event publication

The full check exited 0 with no differential failures. The owner
has 296 Lean approvals and 136 residual sites. All 13 base files
matched the latest snapshot byte for byte. The 150,276-byte Wasm
replay had 1,446 approved and 241 residual sites. Native O3,
ASan/UBSan, Pilot and Wasm each passed 221 tests. All 191 native
rows matched stock. All 319 float rows matched. Each generated
comparison ran one million times and covered all 256 byte values.
The generator produced 730,480 UTF-8 inputs and 168,477 successful
registrations. The 23 skips and 23 stock replacements were rejected.
All changed-answer and discard controls passed.

The bridge sample rejected 22 faults in the fast stage and the
other 18 in the full stage. The combined count was 176 refusals and
zero timeouts. The supplemental Wasm owner passed all three budget
tests. Running the lead's extra client in an isolated group copy
passed 224 tests and both memory cases. The full Apple integration
runner writes outside the group and was left to the lead.

The two visitor tests and the separate image consumer passed. The
stock and adapted failures matched in both suite controls. See
REPORT.md for the integration, timing, memory and repository results.
