# Wgpu port study

## Canvas acquisition

Eight private oracle answers distinguish drawing, reconfiguring
once and skipping with a named fault. The three arms agree. Moving the
draw boundary to success only fails on suboptimal. The Rust harness adds a
test module in scratch for visibility without editing any reference body.
The action code carries no GPU handle. The driver retains the actual texture
and diagnostic string. No browser execution has been measured.

The conversion baseline uses the same sequence, a checksum and alternating
sample order. GPU timings and allocation are separate measurements.

## Descriptor conversion

The scalar calls map device variant ordinals to named wgpu variants in
lexical order. The adapter marshals those tags, shader stages, feature
sets and concrete descriptor records. The Rust harness compares the
actual converted values and matches entire errors. Buffer and texture
flags had different Rust storage types in wgpu 31. The oracle uses the
WebGPU word of the buffer flags. All 756 vectors passed, including the
eight acquisition answers.

[Raw pairs](oracle/bench.csv) cover one million buffer masks per sample
through the generated static library and the optimized Rust converter.
Both kernels are allocation free with a single 32-bit mask as input and
output. The first run's median was 0.929 ms in Rust and 1.630 ms in K.
The Rust compiler can inline across the loop. K pays the C ABI call on
every iteration. These numbers cannot predict frame time.

## Surfaces

The window oracle observes configuration requests, drop order, failure,
unchanged setup and retry. A request bit set separates release from
publication. The native Rust oracle now exercises the original browser guard at 100
dimension combinations and projects the original canvas descriptor.
K controls native receipt mutation, acquire decisions and two-phase
handoff. The host retains window handles, context, pipeline and blit.
A swapchain and browser target are still required to test live effects. The first integrated run
through the generated library reproduced the reference timestamp failure.

## Execution

K computes timestamp validity and duration, UTF-8 byte range and scalar
column, excerpt start, array view selection, aligned dimensions, pitches,
upload credit and removal of row padding. It uses the unchanged device
format functions and base snapshot 005 text validator. The two halves of
a u64 widen exactly. No sentinel can encode an absent timestamp because
the unit period admits every u64. The first 1,911 vectors agreed. The
clock mismatch in the GPU test is visible before conversion. A host
trace recorded (4934327748291, 0, 1.0) for the render pass and (0, 0,
1.0) for compute. Both Rust and K refuse reversed ticks.

## Upload belt

The driver lends seven counters, three debug words and backing storage
for byte and copy prefixes. Separate cursors track write progress and
flush progress. A u64 remaining length allows the source to exceed a
single ABI slice. Each individual copy is bounded by the chunk size. K splits at 2 MiB, fills staging, emits five-word copies,
debits and restores map credits and sets all three retention actions.
Mapped device memory and the channel remain in the shim. A failed map
consumes its credit without returning a free buffer. The Rust harness
observes split lengths on either side of a chunk, maps around four
in-flight buffers and retention at and above each ceiling. The integration
test runs a 256 MiB spike. Both the ordinary and seeded cost checks passed.
Rust backing vectors still grow and zero-fill before K writes into them.
That extra CPU traffic remains a performance risk.

## Session

K owns the generation, current identity, loss kind, last presentation,
staged identity and FIFO id storage. Frame payloads and pending Rust
futures remain host objects. K refuses before changing an already full
loan. It compacts consumed ids before asking for additional backing space.
The private oracle cancels submissions 70, 20, 99 in that order before
the unsolicited loss reply, including a repeated loss. The vectors
include all 128 combinations of pending sources. K also chooses the recovery
request, callback generation filter and pre-poll loss guard.

## Submission

The unmodified tests drove a scratch copy with a boundary observer around
each iteration of finish. It logged the actual exclusive stop cursor and
operation. The harness retains the preceding and following tags so it can
detect a write group crossing a barrier. After a package clean the full
reference, including both ignored upload workloads, observed 192,361
nonempty successful dispatch traces and 172 distinct spans on this host.
This covers grouping decisions, not entire payloads or all aborted frames.
The first collection reused a Cargo test artifact from a different scratch
copy and mixed in an extra harvest test. That collection was discarded.
Regeneration must isolate the package and check that no observer test leaks
into the suite. The adapter consumes K requests for the pass boundaries,
encoder flush barriers, timestamp slots, rollback and readiness. Resource
creation scopes, thread execution and calls on the wgpu encoder stay in
the host driver.

## Resource keys

K maintains sorted fixed-width keys in lent storage. A lookup returns the
lower bound and presence. Removal and insertion move key bytes and request
one corresponding typed object move in the shim. The 32-byte shader key
uses byte order directly. Other keys use big-endian u32 order. Lookup takes
at most 32 halvings. Moving a suffix costs linear time, a regression risk
against BTreeMap for churn. Slot loans retain their high water capacity.
An early mutation of the loop guard stalled the optimized arm. A bounded
search now terminates for every comparison outcome. The only remaining
sampled survivor changes a comparison after equality has already returned.

## Attachments and setup

The K request selects surface creation, configuration, installation,
extent replacement, preference release and detach. A failed configure
keeps the old target. The native shim runs each request synchronously.
The browser implementation of the same requests awaits the device.
K writes the complete busy, missing, duplicate and acquire reasons and
the setup description, including the omission of Auto. Device Debug names
are inputs. The first 40 mutations exposed three holes in exact buffer
capacity and space-name lengths. The replacement run refuses all 40.
The harness added 69 full string answers from the Rust methods. Migrated
to unchanged base snapshot 006 text and imported base_digits through its
number and fields modules. The private WgDuration contains a bool, so the
shared record import for integer-only fields cannot replace the join.

## Diagnostics

K validates coordinates and scalar boundaries, finds the first nonempty
error, strips the parser prefix, collects indented notes and translates
authored coordinates. It escapes the label and a 160-scalar window of the
source independently. The two entry points follow the Rust scalar and string APIs.
The pinned table contains no class 1 transitions. Consequently the
standalone flag cannot change a result on this toolchain. The transition table in escape_data.lsrk was generated once
using oracle/escape.rs with the pinned rustc. The full check compares
its bytes, including the toolchain's Unicode classes. No Rust source is
read in the K build. The native probe compares every Unicode scalar in
both positions. The K renderer reports required size before filling a
loan. The adapter asks for the length and allocates one result string.

One mutation extended a scanner by one byte, which allowed the exhausted
scalar reader to return a nonadvancing cursor. Iterating over a bounded
byte range and skipping continuation bytes also handles this mutation.
The final mutation of CR handling is equivalent after trim. A lost final
newline check had previously gone undetected at the maximum u32 offset.
The next-line helper now has its own boundary assertion. Control codes,
lone CR, CRLF, notes and a generator's long Unicode row have full Rust
answer vectors. This is independent of live shader compiler error wording.

## Fixture-only calls

The per-thread trace lists the first completed call of each type. Five
render-mode tests call the dependency's validator directly. The observer
records their ten serialized inputs, rejecting command indices and exact
messages. The unchanged vendored device validator reproduces all ten on
the three arms and in Wasm. In the joint build these tests also invoke
the K validator at run time. The blend fixture has an expected panic before execution.
An observer captures the two blend products before the assertion and K
checks every distinct product, including the one that fails the tolerance.
The other five threads without an observed call are private window tests
that deliberately inject a Rust function in place of the executor.
The normal format, mode, release, read and readback choices have separate
answer vectors. No GPU test assertion has been removed.

## Integration with the device port

The joint build replaces the standalone format helpers with the full
vendored device implementation, including the same helpers exactly once.
The sibling adapter imports the typed base table, the K codec and validator
stage the delta, and the adapter projects it back for ResourceTable::commit.
Native preflight consults the device's registered sources. Handles and
thread-affine wgpu calls stay in the host. No serde adapter is involved.

A temporary in the sibling adapter held 13 words for the default stencil.
The allocator also reads word 54 for queue storage. The first joint run
trapped in 21 tests in addition to the original timestamp failure.
[The small reproducer](repro/device/stencil.lsrk) and oracle/stencil.sh
reproduce the bounds trap. The scratch overlay supplies 128 header words
and 12 descriptor words. The device sources are unchanged. The nested
base checksum and radix copies come from snapshot 006, as do the direct
base imports. Under R13 the audit checks the files themselves. The radix copy from 003
had a different rule for signed hex input. Regenerating the captured
answers after replacement left the wgpu vectors unchanged.

Cargo reused another overlay's native search path during the first expanded
release run. The missing timestamp symbol exposed it. The new package name
identifies the static archive by digest. Cleaning the local packages between
overlays also fixes the separate stale render observer. The check rejects
an empty capture, a mismatch against committed bytes or a leaked observer.

## Changes after the independent audit

The original harvest needed a device at vector 181. The revised portable
test regenerates 2,546 of the 2,918 answers before a separate test asks
for a device. The 372 remaining answers concern surface, upload, session
and resource-limit behavior. A portable run retains these as saved answers
and labels the live comparison unrun. Blend arithmetic is called directly
twice and through the original expected-panic fixture. The five render
refusal tests are selected by exact name.

The scratch adapter now has a paired output test for every native
binding in convert, surfaces and upload. Twenty-two controls run without
a GPU and eleven use one. A change to a successful output must alter a
named observation and leave the test process healthy. The initial feed
control intentionally removed a write, then tried to flush the incomplete
belt. The resulting bounds panic was insufficient evidence. The final
control observes that request in a separate belt and discards it before
flush. The negative controls operate in disposable processes.

K now chooses the inter-stage variable limit, handles the fixture argument
count and writes ten platform errors. The Rust harness evaluates the
original formatting expressions with empty, ASCII and non-ASCII details
where applicable. The driver still supplies typed platform errors and
opaque file names. Both example paths use the original quad checker.

## Final measurements and exclusions

At the pins in [evidence](evidence.json), 2,918 harvested answers, 21
distinct product checks from 1,153 observations and 172 dispatch spans
give 3,111 replay expressions. Together with private and platform tests
they passed 171/171 on the three arms and in freestanding Wasm. The ten
direct device refusals passed separately on all four. Lean approved
471/903 sites in the executor and 1,461/3,304 in the joint build for
both native and Wasm. The respective residual counts are 432 and 1,843.
The two fewer approvals after Update 4 are in the imported number
module. It emits 132 checks, up from 130. The standalone executor
still elides 157 and emits 284. Reviewing number.lsrk on its own
with Lean shows residuals for checked arithmetic, indexing, slice
tails, division and call requirements. The standalone verification
also visits functions outside the imported subset. The joint build
now includes the refreshed radix helper. All residual checks stay
enabled. With the Rust checkout path deliberately missing, the K build
and all 171 three-arm replay tests also passed.

The seeded release run compares a million instances each of position,
error span, diagnostic, duration, raw tick decoding, row unpadding, byte
copy, directory lookup and edit, setup text, acquisition faults, command
spans and query counts. It produced 163,078 valid positions and 698,680
nonempty diagnostics. It also compared 2,224,128 Unicode escapes. The
generated command spans and query counts use independent Rust models.
The full reference executor supplies the separate dispatch traces.
The conversion probe compares 1,065,536 masks for each usage function
and two million feature requests, including the exact refusal text.
The other generators use the original functions or Rust operations on
the same input. Cases print the differing bytes, tags or generation seed.

The twelve seed 1 sweeps rejected 474 of 480 sampled faults with no
timeouts. The six equivalent changes match the committed archive.
[The survivor table](mutation-survivors.tsv) distinguishes the two seeds. Earlier
survivors exposed an unchecked reverse dequeue, the worker count between
the clamps and a terminal dispatch cursor that could be overwritten.
Additional assertions reject all three. Each of twelve independent K
controls failed a test assertion. Per-binding checks inject an early error
and require both its marker and failure of the selected case. All 108
were refused, across 88 executor and 20 device bindings. The upload
pool reached the reference high-water count of four. Its bypass failed.
A separate capability bypass returns a plausible Rust value and fails
the original capability assertion.

Stock Rust passed 103 tests with two ignored. The recording and joint
runs included the ignored workloads and each passed 105 tests. All three
runs failed the hardware time assertion for render pass 7. The stock
counter trace above shows a reversed pair. The later split and empty
blocks ran separately with their original assertions. The split case
also failed for pass 7. The empty frame committed with no pending timers.
These probes give input coverage without changing the gate. The matched
example verified the original quad recording. The dependent exact-gpu-bake
passed 24 active tests with its four existing ignores.

K completions were observed in 100 executor cases, including 95 that
called the wgpu port itself, and six dependent cases, including three
that called the wgpu port. The six executor cases without a named K call
are the fixture panic and five injected window implementations described
above. A completion identifies a tested path. The full crate remains
below rung 3.

[Raw release samples](oracle/bench.csv) cover one million masks in each
of eleven alternating pairs. Median elapsed time was 926,459 ns in Rust
and 804,542 ns in K. K took longer in nine of eleven pairs. The median
paired difference (K minus Rust) was 365,584 ns and the range was
−4,606,750 to 1,904,374 ns. The independent medians reverse that
ordering on this busy host. The eleven checksums agree.
[Separate process measurements](oracle/memory.json) include the test
runtime and show 6,930,432 bytes peak RSS for Rust and 6,897,664 for K.
Neither scalar kernel allocates. The shared host and cross-language call
cost limit interpretation. This workload does not measure GPU throughput.

The browser binding, native swapchain, device callback lifetime, worker
scopes and typed command encoders still require platform execution.
The Rust driver retains descriptor construction, table publication,
some scheduling and error formatting, and frame and reply storage.
The retained-source section in evidence.json measures unchanged lines
within each host-facing region. The platform cases in repro exercise
the decisions on either side of those effects. An independent reviewer confirmed the three
complete logic rows at rung 2 in the earlier revision. The new
checks and expanded partial rows have not been independently reviewed.
