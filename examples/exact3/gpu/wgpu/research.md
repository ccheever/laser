# Wgpu port study

## Canvas acquisition

The first eight private oracle answers distinguish drawing, reconfiguring
once and skipping with a named fault. The three arms agree. Moving the
draw boundary to success only fails on suboptimal. The Rust harness adds a
test module in scratch for visibility without editing any reference body.
The action code carries no GPU handle. The driver retains the actual texture
and diagnostic string. No browser execution has been measured.

The named baseline will compare optimized conversion of buffer usage masks
on the same sequence with a checksum and alternating sample order. Record
elapsed nanoseconds and allocation requirements separately from GPU timings.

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
publication. Acquisition errors on a live swapchain and WebGPU size checks
have private K tests only. The host still owns the native window map,
context, pipeline, blit and platform calls. The first integrated run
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

The driver lends a seven-word session and storage for byte and copy
prefixes. K splits at 2 MiB, fills staging, emits five-word copies,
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
the unsolicited loss reply, including a repeated loss. The stream of
2,120 vectors includes all 128 combinations of pending sources.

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
source independently. The two escaping policies differ for combining
characters. The transition table in escape_data.lsrk was generated once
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
the three arms. The blend fixture has an expected panic before execution.
An observer captures the two blend products before the assertion and K
checks every distinct product, including the one that fails the tolerance.
The other five threads without an observed call are private window tests
that deliberately inject a Rust function in place of the executor.
The normal format, mode, release, read and readback choices have separate
answer vectors. No GPU test assertion has been removed.

## Final measurements and exclusions

At the recorded pins, 2,627 harvested answers, 21 distinct product
checks from 1,153 observations, and 172 dispatch spans give 2,820 replay
expressions. The three arms and freestanding Wasm each passed 134 tests
including 16 private checks. A separate ten-test three-arm suite exercises
the device validator with the direct render-mode inputs. The native library
and Wasm each had 404 of 775 check sites approved by Lean, leaving 371
runtime checks. This includes imported base code. The release probe matched
one million duration results, one million positions (162,071 accepted)
and 2,224,128 scalar escaping comparisons. The sample of 412 faults on
eleven modules rejected 406, with all six other changes accounted for in
[the equivalence ledger](mutation-survivors.tsv). Rejection can include
compiler refusal. All eleven explicit negative controls failed K assertions.
Bypassing the capability result failed the original named Rust test.

[Evidence](evidence.json) records the pin, machine, commands and failure.
The ordinary stock run had 103 pass, one fail and two ignored. The trace
and mixed adapter each ran both ignored benchmarks too, with 105 pass
and one fail. Pass 7 returned no hardware duration. The test aborts before
the separate encoder and empty-frame parts of that case. Nothing in the
test was relaxed. The matched example read back the three expected pixel
counts from the original quad recording. The real dependent exact-gpu-bake
passed 24 tests with its four existing ignores. The thread log shows K
calls in 95 executor tests and three dependent tests. Reaching a K function
does not establish that the entire case runs in K. No rung 3 is claimed.

[Final raw pairs](oracle/bench.csv) use identical input words and alternated
order. Compare medians over 11 pairs. Rust took 924,958 ns and K 1,626,959 ns
per million masks. K took longer on all pairs. The median paired difference
was 702,334 ns, with a range from 254,416 to 1,445,750 ns. The substantial
spread and the drop in both timings in the last two rounds limit inference.
The [memory runs](oracle/memory.json) measured 6,930,432 bytes peak RSS
for each arm in separate processes of the same release test binary. This
includes the test runtime. Neither kernel allocates. The measurements
cover one scalar API. No conclusion about GPU throughput follows.

The production K uses the device lane's format arithmetic unchanged.
The validator replay uses its schema, decoder, validation and table
implementation unchanged, including that lane's own base helpers. No
local dependency stand-ins remain. WGSL compilation, CPU-visible GPU
mapping, native surface ownership, queue submission, polling, error
futures and their typed data still require the platform driver. The
integrated run also retains Rust device validation, session payloads,
some execution and setup decisions, and vector growth. It cannot serve
as a full replacement. The browser target has freestanding Wasm
evidence only. The filesystem CLI and its external measurement helper
were exercised as host code. No independent review was performed.
