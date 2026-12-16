# Ibex carrier experiment

**Type:** Research
**Status:** Findings recorded, full port blocked
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope

[observed] The lane brief fences changes to this directory in Laser.
This is the local study for LLP 0042, using the ownership and
measurement rules in LLP 0041. No review was convened. The lane brief
leaves Astra 6.3, Fable and Neon unavailable. All assessments are the
author's. Shipping Rust remains the reference.

## Reply text

[observed] The oracle adds a second fixture module in a scratch copy.
It borrows VM string bytes only during capture, then calls the stock
ReplyWriter. The original five tests still assert their own results
in the integrated run. See [evidence](evidence.json) for replay hashes.
K walks UTF-16LE or Latin-1 twice, measures before writing and emits
a canonical length and payload. A failed limit check preserves the
old prefix. Each input is retried with exact and generous limits.
The Rust adapter owns the surrounding Vec and supplies initialized
storage. A failure to get that storage cannot publish a partial string.
The raw K entry has no heap allocation. Rust's conservative reservation
can exceed the exact size. That can change allocation failure behavior.

[observed] [Mixed reply baseline](oracle/baseline.txt) uses 21 alternating
rounds of 500 calls following two warmups. Each row holds nanoseconds.
The 2,176 input bytes produce 1,605 bytes. Both two-pass loops reuse
4,352 bytes. The shipping and adapted writers retain 3,269 and 1,605
bytes respectively. K at the slice boundary takes 25.0% longer than
two-pass Rust (paired middle half +24.7% to +26.6%). Including the adapter
costs 313.2% over the optimized shipping writer (+312.9% to +314.4%).
Repeating shipping Rust yields −0.01% (−0.07% to +0.06%). These are
descriptive sample ranges. Neither whole-process memory nor full VM
latency is measured here.

[inferred] A repeated sizing pass and initializing the borrowed buffer
are candidates for a separate optimization pass. Compare a guarded
prefix writer, preserving the exact refusal behavior and paired control.
No language change follows from this benchmark. The explicit cursor
works. An earlier Wasm test hit `RuntimeError: memory access out of bounds`
on the stack array for all 65,536 code units. Giving the exported stack
its own grown region allowed the identical test to run.

## Integration misses

[observed] An initial all-features run with exact-engine-js-carrier failed
two unchanged dependent tests. In account_ibex.rs,
`a_pump_never_waits_on_a_retired_runtime` reported
`the pump waited 1.444958ms for the retired runtime's call to end; the retired runtime woke the host 1 times`.
In hostless_ibex.rs, `the_collection_launcher_uses_the_rust_data_crate`
reported `engine/js-carrier/../../runner: No such file or directory (os error 2)`.
The workspace lacks that directory and the exact-runner package.
The account result remains unresolved. Keep both failures. For the
required dependent run use exact-android-session with ibex-carrier
and delivery, including worker execution and bundle replacement.

## Initial dependency snapshot

[observed] vendor holds unchanged top-level K files from data/crypto,
engine/api, js/intl, js/value, grants and plan at Laser 310118ca, and
base text from snapshot 002. Only explicitly joined files participate
in the checks. No exact-js-api K is present. The earlier directory and
break token examples informed reserve-before-publication and slot reuse.
No example body was copied.

[observed] A separate run of exact-engine-js-carrier without the unified
intl feature also failed the missing-runner case. The account test
reported `FAILED. 19 passed; 2 failed` for
`a_pump_never_waits_on_a_retired_runtime` and
`a_pump_never_waits_on_a_runtime_blocked_in_its_wake`.
No assertion or test budget was changed.

## Wire framing and charging

[observed] The integrated adapter passes 170 Ibex and 41 Android session
tests, each with one upstream ignore. The unchanged K writer and 72
wire replays ran on all three arms and Wasm. The list walk uses 65 u32
counters (260 bytes) instead of recursive calls. base_validate replaces
the unchecked allocation effect of validate_utf8_range. No heap storage
is needed for the traversal. A mutation allowing growth above the limit
initially survived all 72 tests. Added the Rust 64-to-65 capacity case to
the limits vector. That same edit now fails. K owns the growth policy
and the decision to flush pending charges. The VM still consumes them.

[inferred] Per-step crossings and a 24-byte charge buffer are likely
expensive. Keep the paired text timing as the lane baseline. No speed
evidence for the VM loop. Prefer moving the whole loop before tuning.
The absence of a native record parameter across K files does not justify
a language change for three counters.

## Actor clock and engine policy

[observed] Four execution modes replay schedule, cancel, advance and
shutdown, including the 50/25 ms pair from conformance_1209, overdue
periods and signed saturation. The adapter maps labels to stable slots.
K requests another slot without spending an ID on refusal. A slot costs
24 bytes plus a Rust label. A due row costs 32 bytes. The scratch buffer
reserves space for every live timer. Insertion sorting is quadratic for
reverse-order bursts. The CPU cost of this representation is unresolved.
Hoisting the slots.len/3 bound unblocked Lean without changing the range.

[observed] Two artifacts from ibc_fuzz check the final offset even after
one extra byte. Full header verification still runs in ibex-bc. K also
owns the two distinct message escape policies, timeout precedence and
stack/fuel limits. Formatting measures and fills in two calls. This is
a cost risk for frequent errors. See the paired text experiment above
for the only benchmark so far. No new language feature recommended.

## Session budget and host operations

[observed] Seven debit and reset traces, six host checks and a combined
address and header trace bring replay to 244 functions with 31 rejected
mutations. Each usage row holds five 64-bit counters. The adapter
materializes three rows on admission. Rust retains the lease, epoch
test and grant table. K computes saturating usage and reset. It owns
redirect status, sensitive header recognition, IPv4 and IPv6 decisions.
The URL and transport code stays Rust.

[observed] K uses 132 bytes of stream state. Snapshot 002 supplies
digest and text. Joining the vendored data/crypto functions requires
indentation normalization and binding their UTF-8 predicate to
base_validate in oracle/deps.py. No edits to the vendor files. K owns
stream seeding and drawing, SHA and UUID formatting. Rust calls the
OS for entropy and publishes VM values. A partial OS read or a VM
allocation failure has no separate K replay. Copies through slices
and conversion of each counter row need integrated measurement.
No change to the language proposed for this section.

## Reservation and dispatch checkpoint

[observed] The original text adapter missed the block-based UTF-16
reservation. The revised writer computes that upper bound, retries
exact sizing under pressure, and commits the actual length. A single
scalar emitter also handles the dense case. The adapter only loans
initialized space from the surrounding ReplyWriter and commits or
truncates. The previous gap in requested size is closed. The first
probe conflated existing capacity with requested space and reported
`"passed":0,"failed":149`. Starting with a one-byte capacity for the
one-byte prefix isolates the request. The unmodified integration tests
retain the original initial capacity. 447 reservations now match.

[observed] The [second run](oracle/paired-prior.txt) checks the adapted result
as well and uses K growth in the adapter. Both writers now retain 3,269
bytes. Across 21 pairs the adapted median is +253.5% over shipping Rust
(middle half +242.2% to +258.8%), raw K +69.4% over two-pass Rust
(+53.2% to +80.3%), repeat control −0.88% (−4.90% to +0.39%).
Shared machine load and changed sizing preclude a causal comparison
between runs. The harness initially hit Rust E0502 from borrowing the
shipping output across the timed loop. A separate expected frame
remains live outside timing. No parity claim.

[observed] Source selection uses a local projection of exact_plan's
host_owned_source in carrier.lsrk because the snapshot lacks this
predicate. All 15 reserved names and app, module and fetch examples
replay. The runtime instead tests the exact prefix. Local dispatch
checks declared operations before argument conversion. The first
local mutation edited a shared `return 4` and reported
`"passed":10,"failed":0`. The generator now checks the target component
and excludes matches in its dependencies.

[observed] K controls the pump with two u64 words. The VM supplies
completions, guest exceptions and fuel charges. The oracle observes
termination and pump counts, with intermediate answers scripted for
five tiny modules. It cannot establish arbitrary VM equivalence.
Event probes measure actual charges and callback counts. Intl probes
use actual module options. Lease replay now includes stale epoch,
unheld and saturated releases. These crossings cost at least one
ABI call per request. Their individual costs remain unmeasured.

## Dependency refresh

[observed] Merged the local coordinator branch at a4758abd, reread the
compiler note (dc92ac9b), and refreshed all seven Exact3 dependencies.
Sources under vendor are unchanged copies of their top-level K files.
Kept the matching text and digest pair from base 002. Base 003 adds no
replacement for the local plan source predicate, the streamed type
cursor or the wire-specific UTF-16 reservation. The updated js/api
includes a native JaSession dispatcher, with the engine and typed
storage still in Rust. New Intl support has four caches and an
incomplete provider. Date and full ICU coverage remain open. No
dispatcher or formatter implementation is claimed here. No shared
plain record crosses an Ibex source file. Record imports do not remove
the joined source for the single ABI archive.

[observed] A supplemental JVM check with `-- --include-ignored` found
`jni::tests::jvm_reads_the_lent_header_and_rejects_late_or_wrong_handles`
failed at android/session/src/jni/tests.rs:175 with
`assertion left == right failed`, left 48 and right 44. Running the
unchanged Rust copy with `--lib jvm_reads_the_lent_header -- --ignored`
produced exactly the same failure. This is independent of enabling
the K bodies. Default Android counts exclude that ignored test.

## Typed wire and read completions

[observed] The typed wire cursor uses 203 u32 words (812 bytes) and
projects a five-word row per request. The grammar consumes one
contiguous argument frame with a depth bound of 64. A known tag in
the wrong position reports a one-based argument index. Unknown tags,
ill-formed UTF-8, nonfinite numbers, count overflow and trailing bytes
are framing errors. The cursor requests a name at a time for an enum.
The fixtures use the actual process plan and all eleven refusals from
carrier_direct_bytes.rs, the valid frame, a high-bit flip at each byte
and option chains at depths 63 and 64. K matched all 93 cases. The
live adapter loans rows directly from the Rust Plan. The compact
replay row tables exist only in the oracle.

[observed] The response cursor uses four u64 words in addition to the
8 KiB read scratch and the result. Every read requests a debit including
EOF, transport error and interruption. Denial wins over the read result.
The nine probes run the original reader against the policy and module
graph from capsec_phase_b. They check returned bytes, observed reads,
terminal error class and retained length. The extra private K test
refuses storage. No allocator fault was injected into Rust. Per-read
charges and intermediate requests in the replay are protocol assertions.
Only the final result and reader observations come from Rust. The Rust
bridge still owns the Vec, grant lock, backend and lease. As with the
pump, crossings and initialized storage add cost. No timing for this
reader or the typed cursor. A direct borrowed plan representation should
be measured separately once its API supports the complete table graph.

## Reassessment and handoff

[observed] The library uses no retained raw pointer. Bounds checks
left by Lean stay active. ABI slices have a u32 length. The adapters
assume sizes representable in this ABI and trusted plan metadata. An
out-of-range argument or unexpected trap can panic through an adapter
unwrap. This test configuration does not provide production recovery.
The control-flow and buffer protocols let K own real decisions, but the
external bytecode verifier, guest execution, roots and heap remain the
main prerequisites for an independent carrier. A full port cannot be
claimed from the successful overlay. Preserve the shipping implementation.

[inferred] One possible scoped language change is a mutable window
loan for one call. A sub-RFC is outlined below. The larger callback
and VM lifetime problem is separate. The language cannot supply a VM
by itself. No compiler edits or external review in this lane.

### Sub-RFC A. A bounded mutable window for one call

The response replay wanted to lend a tail of its output after checking
the read size. Currently `buf.as_mut_slice().tail(start).take(n)` yields
a read-only slice, diagnostic LSR0105. A future operation could borrow
a checked mutable window for a single call, reject overflow and overlap,
and release the parent on every return. The parent must be unusable
during that call. A failed bound check must leave the destination
unchanged. Compare all completion and refusal traces with the current
one-buffer-per-read harness under sanitizers, Pilot and Wasm. Require
no extra copies, allocations or saved pointer. This is a proposal for
evaluation only.

[observed] An audit compared all 87 vendored files with their snapshots.
Two unchanged vendored Intl files produce `git diff --check` warnings
for a new blank line at EOF (blob.lsrk:346 and load.lsrk:26). The
brief requires unchanged copies. The 31 Rust line counts follow the
brief's convention of counting the final empty line. All 18 original
Rust test files in the overlay match the pin byte for byte.

## Supplemental dependent comparison

[observed] The clean Rust copy at the pin also failed
`cargo test --offline --locked -p exact-engine-js-carrier --features exact-js-ibex/intl --test account_ibex a_pump_never_waits`.
One passed and one failed. At account_ibex.rs:1250 the error was
`the pump waited 887.75µs for the retired runtime's call to end; the retired runtime woke the host 1 times`.
The blocked-wake case passed under these features. A failure on stock
Rust does not establish that every time-dependent failure has the same
cause. Preserve the separate results.

## Earlier evidence before the dependency refresh

[observed] Native64 and wasm32 Lean verification each approved 1,005
sites and retained 459 checks. The library hash is in evidence.json.
Twenty-one Rust harvest tests generated inputs. All 499 test functions
passed on optimized native, ASan/UBSan native, Pilot and Node Wasm.
Sixteen functions are handwritten K checks. The rest come from the
harvest harness and include scripted intermediate steps. A test can
contain many comparisons. The count is not a count of independent
Rust fixtures. All 122 mutations failed a test. The unmodified active Rust
suites passed through the adapter (170 Ibex and 41 Android session).
Each suite ignores one test upstream. See the integration misses and
JVM probe above for failures outside these suites.

[observed] Rungs count files by their highest demonstrated scope.
Fourteen rows are at rung 3 (one complete source, twelve partial
sources, one replayed test), seventeen are at 0. No rows are at 1,
2 or 4. The remaining tests require VM evaluation, heap and realm
instrumentation, full bytecode verification, linked guest SDK bundles
or the independent slab reader in ibex-seam. The per-file gaps are
listed in the lane's BLOCKERS.md. No full-crate rung or adoption claim.

[observed] Without the extra intl feature the same two stock tests
again gave one pass and one failure. The retirement case reported
`the pump waited 380.833µs for the retired runtime's call to end; the retired runtime woke the host 1 times`.
The blocked-wake failure from the initial default-feature overlay did
not reproduce on stock in either run. Its cause remains unresolved.

## Audit after the steering update

[observed] The earlier audit found five literal eq_at needles, no
missing calls, no duplicate definitions, no f32 arithmetic, no Slice[i64]
and no arenas in the joined implementation. The largest library function
used 4,096 bytes of explicit local arrays. The exhaustive text fixture does
exceed 64 KiB. The test build now requests a 1 MiB Wasm stack at link
time and checks the high offsets in the output. A new regression writes at offsets 0,
65536 and 131073, verifies the high-byte expansion, and checks the guards.
The old Node workaround that moved the stack by hand is gone.
oracle/audit.py checks every joined module, including replay-only helpers.
Its six negative examples must fail. K-only builds and replay can run
without the Rust tree. Full comparisons take RUST_TREE explicitly.


[observed] The audit stopped a newly introduced collision with the
string stride helper before any build. It printed
`AssertionError: ['ibx_stride']`. Renamed the wire function to
`ibx_element_width`. All eight shape widths now have Rust vectors.
That join contained 188 definitions. The scan uses a closed intrinsic
list and source patterns. It cannot prove correct lowering for all
possible inputs. The full build with RUST_TREE unset matched the joined
source hash from integration.

## Request and completion pass

[observed] Revisited all twelve partial files. An actor stores six u64
clock and mode words. Key insertion keeps a four-byte length and the
normalized origin. The vendored grants key builder and grant membership
now run in the adapter. A local request uses two header words and
eight bytes per ID slot plus Rust shape storage. The callback uses a
stage tag and completion record. Only the Rust slot holds a callback
reference. K sequences the borrow, call and release. A first attempt
to mutate through a read-only view failed with LSR1003. Separating
the read helper from the write kept each mutable loan local.

[observed] The session passes three u64 words through epoch transitions
under its lock. The original Rust trace checks lock release on teardown
and the maximum epoch. K selects cumulative reset, clear and restore,
or clear and revoke. The account keys and policy graph still have Rust
owners. HTTP and entropy now use explicit requests. A failed DNS or
send must still recheck the lease before returning the transport error.
Redirect method changes, missing Location and the ten-hop refusal have
separate assertions. The seven live prelude callback slots and the
probe behavior share one selector.

[observed] The carrier counts replacements only after lookup and
validation. The worker processes a new item after a disconnected
reply receiver. Signature traversal uses two u64 indices. The argument
root cursor uses one. A bad count before decoding and a failure after
pushing a root have different cleanup obligations. K also selects
template capture, fresh evaluation or propagation from actual init
traces. The Intl tests read JS module properties for notation, currency,
numeric options and truthiness. Abort runs a second signal check after
allocation and writes the reason before committing the flag. The tests
include repeated abort and a scripted reentrant abort.

[observed] A runtime harvest initially failed with E0277
`can't compare str with &str`. Removed an extra dereference and bound
the pair of parameter IDs. A focused build also saw E0425
`cannot find function ibx_truth in module crate::k` after the next
adapter was edited during that run. Rebuilding the combined archive
and repeating both focused suites passed. Keep adapters fixed until
the library check has finished.

[observed] [Twelve probes](repro/README.md) distinguish missing
implementations from source syntax limits. The pinned Rust URL check
passed one test. A first attempt reused a cached harvest artifact
and printed `0 passed`. The separate reference build now selects a
package-specific test profile and requires exactly one pass. The
combining-acute example originally returned a different key in K.
Two probes captured that discrepancy outside the 499 checks. The
dependency refresh below corrects it.

[inferred] Fixed records, indexed buffers and explicit completions
avoided a new language requirement for the control paths. Scalar
stages add crossings and a missed stage could skip cleanup. Record
the order as well as the result before fusing calls. The writer
experiment remains the only measured workload. A future integrated
comparison needs the same validated plan, live realm, cache state,
guest work, counters, caller ownership and failure paths on both
sides. Measure allocations, peak memory and crossings per turn along
with paired latency. The shipping implementation stays in place.

## Compiler and dependency rerun on December 15

[observed] The current run uses the compiler and Rust pins in
[the README](README.md) and [the evidence](evidence.json). The K join
contains 234 definitions. The largest sum of local array sizes in one
function is 16,000 bytes. The audit checks six known error patterns
before compiling. It also runs on the replay sources. No call in the
join needs a missing definition, a saved loan or an untagged callback.
The source join remains necessary for the private definitions.

[observed] Updated seven Exact3 dependencies and copied base text and
digest from 006. The join originally included duplicate SHA-512
definitions and mixed indentation. It now takes the digest primitives
once from base and normalizes leading indentation in memory. The
copies stay unchanged. The local ibx_host_source predicate still
stands in for exact_plan::host_owned_source. The newer dispatcher
still requests an engine result. The newer catalogue has date support,
but a guest date can execute JS through getTime before formatting.

[observed] The grants Unicode tables and a borrowed normalization
workspace correct the previous combining-acute key. Rust and K now
return xn--xample-9ua.com. The [probes](repro/README.md) retain the
example and exercise one outstanding dependency per partial file.
Full URL joining for a relative Location still belongs to Rust.
The actor grant test produced 2,814 admissions and 997,186 denials or
invalid inputs in one million comparisons with the Rust actor.

[observed] The generated comparisons are separate from the fixed tests.
The seed and first differing input are available in the generating
test or its assertion message. Grant decisions use the same inputs
as origin parsing. Count that workload only once.

| Path | Success | Refusal |
|---|---:|---:|
| List validation | 479,270 | 520,730 |
| Typed validation | 411,461 | 588,539 |
| Latin-1 | 503,636 | 496,364 |
| UTF-16 | 504,796 | 495,204 |
| Origin | 209,259 | 790,741 |
| End of verified sections | 1,000,000 | 0 |
| One-line diagnostic | 1,112,064 | 0 |
| Reply fault | 1,112,064 | 0 |

[observed] Rust rejected 472,692 additional module headers before
the extent comparison. They give no evidence for a K header verifier.
The two diagnostic sweeps include every Unicode scalar. Wire tests
mix nested lists, enum keys, options, malformed UTF-8, all tag bytes,
depth and count boundaries, short inputs and trailing bytes. Writer
tests check refusal, contents, unchanged prefix and suffix and the
requested reservation. The 64 MiB expansion check uses grown Wasm
memory and a separate slice descriptor.

[observed] The first 40 text mutations left nine survivors. Isolating
the size and block predicates and testing both sides of their limits
left two. The Wasm expansion test caught the lost size refusal. The
remaining [equivalent mutation](mutation-survivors.tsv) forces scalar
output for an ASCII block. The smaller sample on the fifteen other
implementation files exposed six gaps. Added the exact saturation,
option-table, debug extent, nested sibling and origin-table cases,
then repeated the affected samples. The [final sample](oracle/kmutate.tsv)
has 84 refusals, one equivalent result and no timeouts. The three
faults per partial implementation file give limited coverage.

[observed] In the [first comparison on this compiler](oracle/paired-before-audit.txt), the paired
median time ratio for the adapted writer over shipping Rust was 4.167
with inclusive quartiles 4.160 and 4.370. Raw K over the two-pass
Rust loop was 2.094 (1.793 to 2.096). Shipping repeat over shipping
was 1.0002 (0.9992 to 1.0017). The comparison uses 21 measured
pairs after two warmups, 500 calls per timed sample. Both complete
writers retained 3,269 bytes for 2,176 bytes of input and 1,605 bytes
of output. Both preallocated loops held 4,352 bytes. This measures
retained buffer capacity. Process peak and integrated VM costs remain
unknown. Quartiles describe observed spread on a shared host.

[inferred] The two-pass Rust comparison isolates some traversal cost,
but only the adapted writer includes both reservation calls and
initialization of the borrowed tail. The next performance experiment
should measure redundant scans, buffer initialization and crossings
separately. A prepared reservation could avoid a scan only if it is
bound to the same unchanged input and the publication checks remain
intact. The measurements do not justify adoption or a language change.
The outstanding guest roots and executable realm are independent of
this result. Keep the Rust implementation.

## Evidence before the clean archive run

[observed] Lean approved 1,101 sites on each target, leaving 578
runtime checks. The independent build with RUST_TREE unset produced
the same joined hash. There were 22 harvest tests, 149 text inputs,
447 reservations and 511 replay functions per execution mode. Of
these, 23 functions are handwritten K checks. All 128 directed
mutations failed at least one test. The generated Rust comparisons
above are additional. A final inventory found one unused decimal
source removed upstream. Deleted the obsolete copy. The remaining
104 files match their originals. All 31 line counts, all 16 replay
hashes and the 18 unchanged Rust test files were checked.

[observed] The five stock string tests passed without the adapter.
The runtime check rejected the run because it had no calls to K.
After separate differential testing and a marker reset, Ibex passed
170 tests and Android session passed 41, with one ignore in each.
These tests covered 76 of 83 required symbols. The five local
operations, redirect and Intl truth conversion required three extra
comparisons. All seven then ran and the outputs matched the stock
vectors and local-call trace. The trace preserves the wrong-ID error,
success or cancellation reply and completion after termination.
A marker alone is insufficient evidence for all results of a Rust file.

[observed] Coverage remains one complete source, twelve partial
sources and one replayed test file at rung 3, with seventeen test
files at rung 0. The [per-file dependencies](repro/README.md) document
which operations still need execution, storage or URL semantics. The
historical SDK, JVM, runner and wake limitations remain open. No
review or integrated performance measurement was performed.

## Pre-audit changes

[observed] The previous check regenerated vectors and evidence in the
checkout. It now compares Rust's fresh, unadapted answers with every
committed vector before replay and publishes the JSON and benchmark
only under the configured target directory. The covered paths are
audited against all Rust files under src and tests, counting newline
bytes as wc does. The old table counted the empty final line in each
file. The corrected total is 19,104. No status or rung changed.

[observed] The joined K verifier still rejects nonliteral needles,
missing or duplicate names, f32 arithmetic and oversized stack arrays.
The historical silent-findings report lists 22 false alarms for this
crate and no confirmed hits. Each scalar host length that enters a
narrow field now uses checked conversion. The wrapper produced by Laser
also checks the length of every slice. A malformed cursor or an
unrepresentable frame must refuse before a Plan lookup. The partial
wire reader has a u32 slice limit. Inputs above 4 GiB are outside its
equivalence claim. The experimental adapters still assume valid VM
objects and plan tables.

[observed] In the checked test profile, incrementing the maximum local
request ID or retirement count panics. The original adapter turned the
first case into an ordinary error. The local K protocol already had an
exhaustion result. The carrier now returns status 8 on overflow without
incrementing. The adapters turn both refusals into Rust's overflow
panic. The stock trace and adapted trace compared the last valid ID,
the panic text twice and the state after consuming retirement. The
test initializes the private counters near the limit. This is evidence
for the tested overflow profile only. A first supplemental attempt
used a fixture compiled for the old Host layout and failed with
`E0609: no field next on type local::Host`. The new fixture projects
the same initial counter into each layout. The rerun matched byte for
byte. The pump count is bounded by the prior 1,000-unit fuel charge.

[observed] Added four generated comparisons to the eight above. Header
cases vary length, casing, byte positions and non-ASCII suffixes.
App selection calls the stock Plan predicate and runtime selection
builds a plan and checks the actual signature map. The local request
comparison uses the original Host with polling, unknown and malformed
operations, missing parameters and valid typed or empty arguments.

| Comparison | True or successful | False or refused |
|---|---:|---:|
| Sensitive header | 287,278 | 712,722 |
| App source | 800,571 | 199,429 |
| Runtime signature | 594,529 | 405,471 |
| Local request | 477,413 | 522,587 |

[observed] The local request test checks the selected operation. It
does not claim JSON parsing or guest heap ownership. The runtime
manifest now includes the vendored UUID formatter and covers every
direct native call made by the adapters. The only other exported
Ibex function is ibx_measure. Its caller is inside K, and the text
comparisons also exercise it directly. The check rejects a successful
Rust-only control and removes each required mark independently to
test the validator.

### Mutation results

[observed] The review sample is 40 edits per file across 16 files.
The actor, web events and HTTP carrier samples ran the three-arm
Laser tests. The other samples compiled the same joined tests for
Wasm and called each test in Node. This avoids starting a new native
executable for each fault. Each file first passed unchanged. For the
replacement counter change the sample was rerun on the final carrier.
An earlier missing test for reusing a live worker now checks the
unchanged replacement count.

[observed] In the [sample](oracle/kmutate.tsv), 574 edits failed
immediately and 66 survived at first. None timed out. The
[follow-up cases](oracle/rechecked.tsv) identify 58 failures after
adding tests. Replaying the exact edits matters. The initial truncated
boolean check still passed without the guard because the final extent
check rejected the same frame. With another parameter pending the
faulty cursor requested that parameter before refusing. The new test
checks the first request. An early response test used the reserved
word `out` and failed with LSR0002. Renaming the buffer to `output`
let the test exercise the original and mutated readers.

[observed] Eight [equivalent edits](mutation-survivors.tsv) remain.
At equality the saturating timer, repeat interval, log width and
minimum length produce identical results. The wire and two origin
checks have a following condition that rejects the same boundary.
The last edit forces the scalar ASCII path. The argument covers
output, limits and publication. It makes no claim about equal execution
cost. The targeted sample is finite. The known edits do not cover
every possible mutation.

[inferred] The strongest improvements came from checking protocol
state before the next projection and testing output buffers at their
exact capacity. A correctness check should include the first
observable request and the final reply. The same observations should
survive any future effort to fuse the calls. No new language change
is needed for the counter statuses or additional cursor checks.

### Clean archive timing

[observed] The [archived comparison](oracle/paired-update5.txt) used 21
alternating pairs of 500 calls after two warmups. The mixed UTF-16
input is 2,176 bytes and the frame is 1,605 bytes. Output bytes agreed
before timing. The working set here is reusable output capacity,
excluding the VM, allocator metadata and process peak.

| Paired time ratio | Median | Middle half | 95% bootstrap range | Retained bytes on each side |
|---|---:|---:|---:|---:|
| Adapted K / shipping Rust | 3.499 | 3.413–4.029 | 3.448–3.977 | 3,269 |
| Raw K / two-pass Rust | 1.668 | 1.577–1.965 | 1.609–1.773 | 4,352 |
| Shipping repeat / shipping Rust | 1.003 | 0.997–1.033 | 0.998–1.023 | 3,269 |

[observed] Quartiles use inclusive interpolation on the within-pair
ratios. The range uses the 250th and 9,750th sorted medians of 10,000
resamples of the 21 ratios with replacement, using Python Random
seed 1209 in table order. These ranges describe one shared-host run
and do not account for machine or run-order effects. The targeted
mutation replay ran concurrently. The first run and the archived run
both show a substantial regression against shipping Rust. The change
in ratios between runs is insufficient evidence for a speedup.
Integrated VM latency and peak memory still need a separate comparison.
Keep shipping Rust.

### Clean archive results on macOS arm64

[observed] Exported 39fbd90df with `git archive`. The build with
`RUST_TREE` unset, paired measurement and full check left all 49,107
file entries unchanged. Compared path, mode, size, mtime and ctime
for each entry, symlink targets and all Ibex bytes. The later changes
record results, samples and documentation. The implementation and test
inputs still match the archive. The two joins were byte-identical.
All 104 vendored files match the upstream copies. The compiler sources
under `crates/` match 91ed8193. Lean approved 1,102 sites on each
target and left 578 checks in place.

[observed] The [run record](evidence.json) includes the compiler and
Rust pins, binary hash and rustc version. All 22 harvest tests passed.
Optimized native, ASan/UBSan, Pilot and Node Wasm each passed 534 K
tests. The gate rejected 129 directed mutations. Seven generated tests
compared 12,224,128 results. The unchanged suites passed 170 Ibex and
41 Android session tests, with one ignore each. Together they reached
77 distinct required K symbols. Three supplemental comparisons reached
the remaining seven and matched Rust. A stock run passing five tests
without K failed the observation check. Removing any one of the 84
symbols also failed that check.

[inferred] The observations support the portions named in
[coverage.csv](coverage.csv). They cannot establish that the remaining
Rust VM, ledger, plan graph or verifier has a K implementation.
Of 31 files and 19,104 lines, only wire/strings.rs is complete and
only wire/string_tests.rs has full test replay. Twelve sources are
partial and seventeen tests still lack full replay. Linux execution
and whole-engine performance remain open.

## Independent audit and compiler update 6

[observed] The audit found no wrong result from the original K.
The [response](AUDIT-RESPONSE.md) records F1–F6. Two failures under
deliberate edits were particularly useful. Replacing 0xff80 with
0xff00 in the UTF-16 mask made the new forty-é case publish a 45-byte
frame instead of 85. Returning an overflow trap from the successful
reservation binding surfaced as a memory limit refusal in the old
adapter. Corrected the handling of binding errors and tested rollback.
The answer probe now rejects the auditor's proposed adapter even
though it calls both functions and computes the right ordinary bytes.
It depends on the result of the reservation, the tag, write status
and returned extent. This evidence applies to the complete source.

### Ownership after the audit

[observed] The carrier and local host now use one K definition of
IbxName. K maintains descriptors in byte order and stores each
distinct key once, with an index into the Rust vector of opaque values.
A repeated key updates its old value. A function parameter accepts
the statically chosen base_compare. K searches with a bounded lower
bound and inserts by shifting the suffix from the end. The caller
lends exactly one spare row and room for the key. Wasm checks short
storage and all bytes after insertion. The million-query comparison
with BTreeMap had 447,404 hits and 552,596 misses. The recorded
success/refused pair for a predicate or a lookup means true/false
or hit/miss. These are legitimate outcomes.

[observed] The epoch, debit and lease paths now edit the live five-word
usage record. The map of account keys and synchronization remain in
Rust. Timer delivery uses a K record that decides when to move or
retain a label. The HTTP path now recognizes Location and the host
writes a full console line in K. The remaining new decisions include
locale precedence, trailing bytecode, parameter indices, turn arguments,
listener traversal and guest count and numeric checks. The
[coverage rows](coverage.csv) name the remainder for each path.

[inferred] A pool with u32 offsets and a sorted array is a poor fit
for unbounded adversarial input. Reversed unique insertion takes
quadratic row moves. A pool beyond u32 or an overlong key is an
unsupported input at this boundary. No parity claim extends to
arbitrary plans. The static comparator does not implement captured
guest callbacks, GC roots or suspension. Completing these rows needs
a traced execution engine, full plan types and verifier, the URL
join and the other [dependencies](repro/README.md). Treating them
as Rust I/O would give the wrong ownership account.

### Sub-RFC B. Short read loans over editable record rows

[observed] FixedArray[IbxName,4] rejected as_mut_slice with LSR0107.
Passing editable rows to the read-only search reported LSR0105,
expected SlabView and found Slice. The current code ends the search
loan at the ABI boundary, asks the caller for new backing on a miss
and takes a fresh editable slice. The test uses a local immutable
row view and separately exercises insertion through Wasm. Adjacent
boolean arguments require labels (LSR0108). Keeping the labels made
the locale and host cases easier to check.

[inferred] Allow an initialized prefix of editable record rows to be
lent read-only to an ordinary K function for one call. Suspend edits to
the original slice while the loan lives. Reject an escaping view,
overlapping edits and reading uninitialized slots. Require the same
layout and bounds proofs as a whole immutable slice. Check a successful
lookup followed by insertion, an empty prefix and rejection of a
concurrent write on all backends. Compare the fused hit and miss paths
with the current split before changing the ABI. The caller still needs
to supply storage on growth. A loan cannot solve that separately.

### Paired measurements on update 6

[observed] The [writer](oracle/paired.txt) uses the same 2,176-byte
input and 1,605-byte output as the earlier comparison. Twenty-one
pairs of 500 calls follow two warmups. For the [name index](oracle/paired-names.txt)
each timed batch builds 100 maps of 160 entries including 32 repeated
keys, or performs 100 sets of 256 mixed queries on a built map.
All variants use the same keys and usize payloads. The harness checks
sorted keys and each lookup first. It alternates order and measures
retained requested heap bytes in a separate executable, verifying
that drop returns to the previous live total. The data excludes
allocator metadata, peak usage and the VM. The benchmark uses
optimized Rust. The ratios divide times within a pair before taking
quantiles. [The script](oracle/ratios.py) reports a 95% bootstrap
interval on each median using 10,000 resamples and seed 1209.

| Ratio | Median | Middle half | Bootstrap interval |
|---|---:|---:|---:|
| Adapted writer / shipping Rust | 4.387 | 4.157–5.625 | 4.159–5.190 |
| K writer / two-pass Rust | 2.030 | 1.934–2.137 | 2.002–2.119 |
| Shipping repeat / shipping | 1.000 | 0.895–1.123 | 0.929–1.116 |
| Index construction / BTreeMap | 3.257 | 3.108–4.157 | 3.166–4.084 |
| Index construction / sorted Vec | 1.845 | 1.610–1.940 | 1.753–1.924 |
| Construction repeat / BTreeMap | 1.083 | 0.808–1.607 | 0.949–1.515 |
| Lookup / BTreeMap | 3.029 | 2.864–3.258 | 2.870–3.219 |
| Lookup / sorted Vec | 1.996 | 1.727–2.252 | 1.856–2.204 |
| Lookup repeat / BTreeMap | 1.006 | 0.963–1.101 | 0.997–1.095 |

[observed] The adapted and shipping writers each retained 3,269
output bytes. Both raw two-pass versions retained 4,352 bytes.
The name index retained 5,376 bytes, compared with 9,360 for BTreeMap
and 6,912 for the sorted Vec. The host was shared with other builds
and mutation work. Earlier benchmark scaffolding failed with E0425
on an unqualified black_box. Importing it in the metering module
through its full path corrected the measurement executable.

[inferred] The index saves storage in this workload but loses time
against both controls. The Rust sorted Vec has different key storage,
and opaque payloads leave full shape construction unmeasured.
The intervals describe within-run variability. They cannot adjust
for system load or establish whole-engine performance. Profile the
integrated caller separately, measuring repeated ABI crossings,
destination initialization, repeated prefix comparisons and row moves
before attributing the differences to any one cause. Keep shipping
Rust. No review panel ran under the lane's explicit no-reviewer rule.

### Mutation follow-up

[observed] The new [sample](oracle/audit-sample.tsv) contains 40
edits for each of 17 implementation files. The unchanged copies
passed. Of 680 edits, 658 failed immediately, 22 survived initially
and none timed out in the completed sample. A preliminary run
on an older loop stalled when an edit changed its decrement to zero.
Stopped that job, bounded the loop and reran the file. The complete
sample uses the rewritten implementation. The carrier address file
used the three-arm runner and the other modules used Node Wasm.
For the latter the staged driver holds the prefix and replay constant
and replaces only the copied module.

[observed] The [additional tests](oracle/audit-rechecked.tsv) reject
eight more edits. They cover zero and unlimited concurrency, unknown
digest kinds with a full output buffer, currency and notation
boundaries, the debug-stream width flag, a short manifest and the
actual 64 MiB string in a wire list. The error paths alone were
insufficient. An undersized digest buffer returns zero even when a
fault selects the wrong algorithm. A short wire input refuses even
with the count guard removed. Fourteen [equivalences](mutation-survivors.tsv)
apply to this sample. The table also includes two historical edits.
Replaying the union rejected all 58 earlier and all eight newer
non-equivalent survivors with named failures. No finite sample
establishes that all possible mutations are guarded.

### Final archive under update 6

[observed] Built a git archive of the crate and base snapshots at
ed62bc4aa with RUST_TREE unset, then ran the full check in the
same export. All 369 files retained their contents, mode, size,
mtime and ctime. The earlier export at cff83fea2 also passed and
supplied the writer timing. The 3,167-line K joins for both runs
and the no-Rust build had identical SHA-256 digests. The compiler
crates match 335a4d45 and all 104 vendored K files match upstream.
A temporary copy with the older label or an extra byte in either
base file failed its respective snapshot check.

[observed] On each target, Lean approved 1,157 sites with 584
checks remaining. All 25 harvest tests passed, with 149 text inputs
and 447 limit decisions. Replayed 555 tests per mode across 17
modules and rejected 142 directed edits. The nine generated tests
compared 14,224,128 results in 14 families, plus 3,537 block cases
and a million corresponding actor grant decisions. Rust refused
472,692 other headers before the K section cursor. They are excluded
from the K comparison count.

[observed] Both exports passed the unchanged 170 Ibex and 41 Android
tests with one ignore each. Seven supplemental tests covered the
remaining projections and publication controls. The combined 96
required symbols include 89 reached in the unchanged suites.
All 96 single omissions were rejected and the Rust-only run passed
five writer tests but failed the K observation requirement. The final
[record](evidence.json) contains the commands, pins, hashes and
counts. All 18 Rust test files still match the pin. Only the five
writer fixtures have complete replay. The other seventeen files
remain at rung zero.

## Storage and callback pass on compiler 335a4d45

[observed] Before taking new ownership, the latest merged base
was 007. The first command stopped with
`ValueError: vendor/base/SNAPSHOT names 006, expected 007`.
Both vendored K sources still matched byte for byte. Commit
`63f2e218d1` records the label and the complete baseline rerun.
Only the base labels changed in evidence. The old join retained
1,157 approvals and 584 residual checks on each target, 555 replays,
142 directed changes, 25 harvest tests, 14,224,128 generated cases
and 3,537 additional UTF-16 cases. The original suites passed 170
and 41 with one ignore each. No source gained whole-file credit.

[observed] The next twelve commits followed decreasing source size.
The changes are experimental. All public numeric records have one
defining module. The native and Wasm harnesses lend initialized rows.
The fixed join links executable dependencies and provides one archive.
There are no parallel Rust declarations of the new K records.

| Rust source | What moved | Ownership still open |
|---|---|---|
| wire.rs | IbxRead carries consumed length, value bits and fault. Six operations share cursor and diagnostic logic. | Guest conversion, reply traversal and call-site storage |
| lib.rs | IbxMeter evolves reuse, capture, reset, fallback, pump, fuel and heap statistics. | Bytecode verification, realm templates, execution and GC |
| capsec.rs | K name rows and key bytes index app families and per-principal families. | Mutex, grant graph, lifetime of value buffers and capability slots |
| web_events.rs | K checks receiver kind from binary64 bits and orders capacity and duplicate handling. | Live VM fields, listener identity and callbacks |
| intl.rs | One K table selects probe and live names and constructor tags. | VM construction, coercions, catalogue and caches |
| capsec_carriers.rs | The unmodified grants method vocabulary parses the method. | URL joining, approvals, transport and platform backends |
| host.rs | K supplies prelude, crypto and console names for live and probe setup. | Rooting, VM callback construction and OS entropy |
| carrier/local.rs | K joins package and operation bytes and finds the first separator. | JSON, result shapes and resumable roots |
| carrier.rs | IbxParams replaces a duplicated parameter vector with a checked range. | The host lends immutable plan rows and projects shapes |
| actor.rs | K writes IbxLabel rows, packs bytes and compacts the buffer on removal. | URL parsing, VM turns and public String allocation |
| turn_host.rs | K performs binding inspection and callback entry in one operation and renders missing pump text. | Dynamic host loans and the VM job queue |
| runtime.rs | K indexes signature names, preserves replacement slots and writes shape errors. | Shape graph, public BTreeMap materialization and engine dispatch |

[observed] The per-file notes and [dependency witnesses](repro/README.md)
give the remaining scope. Test files stay Rust. No other group supplies
a K engine or a rooted guest object type for this crate. A captured
JavaScript callback can move or be collected. Changing the syntax of
a function argument does not supply that runtime.

### Reproduction and failures

[observed] The integrated audit rejected `AssertionError: ['ibx_emit']`
when the byte join and Unicode writer had the same name. The byte join
is now ibx_join_bytes. The scratch Rust client reported
`expected &IbxMeter, found IbxMeter`. It now borrows the prior record.
A second overlay reused the first native library path and the linker
reported `Undefined symbols for architecture arm64` including
`_laser_ibx_diagnostic`. Cargo now watches IBX_LINK_DIR and the build
script emits the active path. The optimized scratch tests then passed
49 cases with the storage controls. The intentionally trapped writer
tests print caught failures with --nocapture.

[observed] Earlier mutation results stay attached to their pins.
See [reproduction](README.md) for the historical and update 6 samples.
Five new files had 511 possible edits across reader (207), telemetry
(43), bindings (137), methods (10) and payloads (114). The seed chose
40 per file or all 10 for methods. Of 170 sampled faults, 162 failed
immediately. Two real gaps let an unknown receiver claim a controller
and an out-of-range prelude index select digest when the output was
large enough. Both now fail named tests. After rerunning the changed
fixtures the count is 164 rejected, six equivalent, zero timeouts.
Four edits relax a redundant method length prefilter. gr_ci checks
the length of each accepted word. Two remove zero-size fast paths in
the timer pool, causing self-copies or subtraction of zero. The
[equivalence ledger](mutation-survivors.tsv) includes those arguments.

[observed] Seven storage probes change a successful native answer.
The host must see the altered timer label, engine fuel, lookup, local
key, diagnostic and two callback names. Three reader probes also vary
the consumed prefix, value and error. Checks run after the untouched
suites. These are positive dependencies at selected consumers. Shared
symbols can still be reached from another consumer. Whole-file coverage
would require the remaining state, refusal behavior and adapter paths.
A u32 slice also bounds live timer bytes and each name pool. Very
large valid Rust inputs can exceed those limits. The adapter can trap
there. Do not adopt this storage scheme unchanged.

### Cost of a reader call

[measured] Results below are elapsed time ratios. Each median uses
21 paired batches after two warmups, with reversed order on alternating
batches. The intervals use 10,000 deterministic resamples of pairs.
The [writer](oracle/paired.txt), [index](oracle/paired-names.txt) and
[reader](oracle/paired-reader.txt) used the same optimized archive.
The host was shared. No result establishes parity.

| Comparison | Median | Bootstrap 95% interval |
|---|---:|---:|
| Adapted writer / shipping Rust | 4.164 | 4.159–4.321 |
| Raw K writer / two-pass Rust | 2.069 | 1.975–2.092 |
| Index build / BTreeMap | 3.234 | 3.202–3.262 |
| Index build / sorted Vec | 1.699 | 1.665–1.771 |
| Index lookup / BTreeMap | 3.383 | 3.037–4.050 |
| Index lookup / sorted Vec | 2.289 | 1.975–2.450 |
| One number through IbxRead / Rust | 3.138 | 2.950–3.625 |
| Token-by-token frame / Rust | 3.501 | 3.426–3.606 |
| Whole-frame K validator / Rust | 1.520 | 1.481–1.618 |

[measured] The writer retained 3,269 bytes in both adapted and shipping
paths, 4,352 in both two-pass paths. The index retained 5,376 bytes
with K descriptors, 9,360 with BTreeMap and 6,912 with sorted Vec.
Opaque handles model the payload. The reader shares an 8-byte signed
zero or a 613-byte frame of 32 number and string pairs. Its cursor and
K result each occupy 16 bytes. The successful paths allocate no heap
in the measured loop. No stack high-water mark, VM peak or end-to-end
execution timing was measured. A timer descriptor costs eight bytes
plus label data and the host's backing capacity. Immediate compaction
can move a quadratic number of bytes across many cancellations.

[observed] The reader driver extracts the pinned private Rust methods
and uses the same one-variant fault projection on both sides. It
compares all 614 frame prefixes before measuring 2,000 frame validations
or 200,000 number reads per batch. The number columns repeat the same
adapter call. The frame columns distinguish the Rust walk over K reader
steps from the existing one-call K list validator. The latter avoids
many ABI crossings but also changes the traversal. The timing alone
cannot assign the full savings to the ABI. The repeat-to-first Rust
median is 1.000 for both reader workloads. A later integrated profile
should separate VM heap costs and callback latency, test dense timer
expiration, and compare bulk validation to an equivalent iterative
Rust traversal. Keep Rust for production.

### Sub-RFC C. Mutable loans of fixed record buffers

[proposal] Extend the existing mutable scalar slice operation to a
fixed local array of flat numeric records. Borrow one contiguous window
with an exclusive lifetime ending at the last call use. Keep the
storage initialized and prohibit retaining, returning or aliasing the
loan. Reject overlapping windows, an intervening write to the parent
and a record containing a reference. The [two-label case](repro/limits/label_rows.lsrk)
should clear the first row and leave the second untouched in all
three execution arms and Wasm. Today the same transition needs lent
foreign storage for the row test. Sub-RFC B covers the complementary
read loan during insertion. Neither language proposal supplies guest
roots. No compiler change or review panel was made in this lane.

### Clean archive results for the storage pass

[observed] Built commit `cf54705a550e90d685ab959cc263a5ec30aef6d1`
from a Git archive containing the crate and the base snapshots.
Later commits add results, reader summaries, documentation and the
three intentionally rejected witnesses. Build without RUST_TREE,
bench and the full run produced the same 3,415-line K source. The
SHA-256 is `76b5f31b432ea15403abb8019fd0902b934bd9aae0c1da62fe5c45690f7d8346`.
A separate scratch prototype differed by one trailing blank line in
telemetry.lsrk. Rebuilding from the committed source matched the
clean join exactly. All 292 archived crate files retained their
content, timestamps and modes through the build and tests.

* Native64 and Wasm32 each approved 1,218 sites with 628 remaining
  runtime checks. All 104 vendored K files matched the merged tree.
* Thirty stock harvest tests reproduced all committed inputs.
  All 641 replays passed on Pilot, native O3, native ASan/UBSan
  and Node Wasm in 22 modules. All 187 directed edits failed on a
  common named test across all three Laser arms. The original 17
  modules retained identical replay and directed test hashes.
* Twelve generated tests ran 23,224,128 comparisons in 23 families,
  plus 2,358 successful and 1,179 short UTF-16 blocks. The reader
  compared finite results by bits and public faults by text. The
  number, receiver and fraction inputs include both zeros, both
  infinities, NaN and subnormals. Number reads gave 836,888 values
  and 163,112 refusals. All 149 writer inputs had three limits.
* Unmodified Ibex tests passed 170 with one SDK bundle ignore.
  Android session passed 41 with one JVM ignore. The suites reached
  99 symbols. Sixteen supplemental tests took that to 108 and
  removing each marker failed validation. Five stock writer tests
  passed with zero markers and were rejected as integration evidence.
  The writer probe matched 12, detected eight discarded answers and
  exposed four traps. The three reader and seven storage probes passed.
  All 18 original Rust test files matched the pin. The [evidence](evidence.json)
  contains the machine, exact commands, hashes and per-family counts.
* Fifteen dependency tests passed on the three Laser arms. The stock
  URL probe passed separately. The [three reduced failures](repro/README.md)
  document the remaining record and callback restrictions. The first
  combined repository check timed out during reference validation at
  60.01 seconds. All four components passed separately with 22 cap
  tests, 328 documents, 2,233 references and no unchecked references.

## Independent review of 03cc742837 and update 7

[observed] The Linux reviewer confirmed wire/strings.rs, the only
complete source. The independent run measured zero result and capacity
differences across 2,200,000 generated and 41 targeted inputs on
335a4d45. The largest separate refusal used a 2^32-byte input.
These are the reviewer's measurements on the earlier compiler.
[Our response](AUDIT-RESPONSE.md) maps F1 through F4 to the current gate.

[observed] A matching payload can hide an incorrect reservation. In
the client comparison, U+00E9 repeated 48 times needs 101 bytes in
the wire format. With 149 bytes left the shipping writer takes its
conservative path. Changing the comparison to strict still produces
the right payload and now fails on allocation. A separate test feeds
a 130-byte initialized loan to the client with an 84-byte logical
budget. Reversing the clamp publishes a frame that is one byte too
large. Three cases per direction plus equal lengths cover both
encodings. The ordinary caller still reserves
and lends the same amount. The test calls the same final commit method.

### Counter state, ownership and failure

[observed] A small client compiled with overflow checks off and debug
assertions on failed two assertions against the former K. The ticket
operation returned 4294967294 and left the serial at MAX with no live
row. Stock produced ticket zero and one live row. A retirement returned
step 8 at MAX where the caller needed step 4 and zero. The previous
adapter forced a panic in either profile. The new [profile test](oracle/overflow.rs)
uses the actual Rust increment setting, independent of debug assertions.
Stock and adapted Cargo runs also capture state after the checked panic.
Retirement has already replaced the engine when that addition unwinds.

[observed] Serial zero can be live and wrapping can revisit an occupied
key. The K table stores a separate occupied bit and stable slot for each
opaque shape. Inserting a live key replaces the pending shape in place.
The request history retains both issues. The checked profile leaves
keys 1 and MAX pending. The unchecked trace has pending keys 0, 1 and
MAX after issuing 1, MAX, 0, 1. The request result and response frame
both use K decimal formatting. Rust still owns Shape, the request
objects, plan data, caller backing and the promise root.

[observed] The initial engine test `test_ibx_meter_wrap` returned
`Trap(Overflow)` in Pilot and status 2 on both native arms. K now
produces a candidate with a zero counter at MAX. The Rust package
applies its build setting before publishing that result. The test
records cache presence, pooled VM, all three counters and template
reuse after a capture, reset or fresh evaluation reaches the limit.
In the checked case a failing reset leaves the new cache and VM live
and the prior reuse flag unchanged. A counter-only comparison would
miss that ordering. The carrier comparison covers native 64-bit hosts.
A 32-bit Rust consumer would require separate usize handling.

[observed] Update 7 resolves the fixed record loan in sub-RFC C.
IbxPending is now an ordinary record array in a K test. The first
fixture introduced the row declaration after its first use. A second
fixture expected an allocation on reinsertion of a live key. Reordering
the declaration and occupying the row with a different ID tested the
actual shortage. The small dependency witness still called the flat
interface on the first run and now checks the live row directly.
The read loan in sub-RFC B still fails with LSR0105. A saved callback
field still fails to parse. The [small examples](repro/README.md)
distinguish these diagnostics from missing guest-runtime support.

[observed] Of the three newly sampled files, carrier and telemetry
each rejected 40 of 40. The first local run accepted two edits. The
exact six-byte package prefix and a separator at index zero now fail
by name under the corresponding change. The final run rejects 40 of
40. The old line rejecting every zero ID is gone. Its three historical
changes are marked retired on recheck. The other nineteen samples
keep the compiler they ran on. No historical result counts as a fresh
execution.

### Paired times on arm64, update 7

[observed] The table gives medians of elapsed-time ratios and percentile
95% intervals from 10,000 bootstrap resamples of 21 pairs per row.
A ratio above one favors the denominator. See [the analysis script](oracle/ratios.py)
and [writer](oracle/paired.txt), [name](oracle/paired-names.txt),
[reader](oracle/paired-reader.txt) and [ticket](oracle/paired-pending.txt)
batches. The machine was shared. The intervals describe variation in
these batches and omit between-host and between-run effects.

| Operation | K adapter / Rust | Second comparison |
|---|---:|---:|
| Text writer | 4.101 [3.520, 4.113] vs shipping | Raw K / two-pass Rust 1.911 [1.747, 2.062] |
| Name build | 3.122 [3.109, 3.289] vs tree | vs sorted 1.764 [1.755, 1.795] |
| Name lookup | 3.045 [3.039, 3.244] vs tree | vs sorted 2.246 [2.237, 2.393] |
| Number | 3.027 [2.952, 3.164] vs stock | Whole K / stock 2.955 [2.950, 3.126] |
| Frame | 3.683 [3.521, 3.698] vs stock | Whole K / stock 1.517 [1.178, 1.527] |
| One pending | 2.102 [2.102, 2.105] vs tree | vs linear 1.276 [1.276, 1.277] |
| 16 pending | 1.705 [1.695, 1.719] vs tree | vs linear 1.883 [1.869, 1.894] |
| 128 pending | 4.505 [4.180, 4.537] vs tree | vs linear 2.107 [2.044, 2.116] |

[observed] Repeat Rust medians ranged from 1.000 to 1.008. The mixed
writer retained the same 3,269-byte capacity as shipping for 1,605
output bytes. Both two-pass buffers used 4,352. The name index retained
5,376 heap bytes against 9,360 for the tree and 6,912 for sorted Rust.
The projected reader uses a 16-byte cursor and a 16-byte read result.
These figures exclude allocator overhead and VM working set.

[observed] The new [pending table benchmark](oracle/bench_pending.rs)
times batches of 16,384 issues and reverse-order completions across
fresh tables, alternating execution order after two warmups. The K
path includes the actual issue and consume methods. Both Rust baselines
and K carry the same opaque nonzero handle. The first Rust version
uses the shipping map data structure. The second uses a linear row
scan with the same replacement rule. The heap probe runs in a separate
binary. At 1, 16 and 128 live entries the K and Rust linear tables
retain 96, 384 and 3,072 heap bytes. The tree retains 192, 672 and
4,320. Neither Rust projection executes the full VM, materializes
shapes or converts JSON. There is no end-to-end speed claim.

[inferred] The table scans for a prior key even when a vacant slot
exists. A batch of distinct serials has quadratic probe growth. An
index over keys with a free-slot list could cut scans without breaking
stable shape handles or the replacement rule. Measure that separately
with the VM and repeat the three workload sizes. The integrated
writer and projected operations still regress. Keep shipping Rust.
The lane disallows reviewers, so the three design seats remain open.

### Clean clone on 4e7f399c13

[observed] On macOS arm64 the Rust-free and integrated builds produced
the same K SHA-256
`8c5fbd80a5e8a9b2e0349797b5a92799044e4336ed99c3631e9119007ef6b383`.
Native64 and Wasm32 each approved 1,223 sites and retained 623.
[The run record](evidence.json) identifies the compiler executable,
source pin, per-module hashes and commands. Cargo reproduced all 30
harvest tests. The 149 writer cases include 447 limit choices. All
646 replay cases passed on optimized native, sanitized native, Pilot
and Node Wasm. Each of the 196 directed edits failed a named test.
Twelve generated tests checked 23,224,128 inputs across 23 families
and 3,537 UTF-16 blocks. The Rust-only control passed five tests
and was rejected for making no calls.

[observed] The two suites passed 170 and 41 tests respectively, with
one SDK bundle case and one JVM case ignored by upstream. All eighteen
original test files matched. The suites reached 99 symbols. Sixteen
supplemental tests brought the total to 108. Removing each marker
was rejected. The seven storage and three reader probes passed, as
did 12 publication comparisons, eight discarded-result checks and four
trap checks. Both counter profiles matched stock byte for byte. The
client compared 36 allocations and 14 clamp cases and rejected both
independently compiled discard controls and both boundary edits.
The repository command passed in 47.14 seconds with 337 LLP documents,
2,305 references and zero unchecked. Git status was empty before and
after the clean run. This rerun covers arm64. Linux evidence in the
independent report predates the new checks.

## Apple worker interface, December 16

[observed] Apple identified five paths covering 1,654 Rust lines. That
figure describes the consumer's waiting files. No Apple source or
coverage row changed here. The owner publishes one standalone file,
[shared/local_calls.lsrk](shared/local_calls.lsrk), and the layouts and
loan rules in [EXPORTS.md](EXPORTS.md). This extends the partial
carrier/local.rs work. No other source changes status.

### Ownership across the pause

[observed] A successful start creates a distinct call identity within
one worker generation. The K state records the original worker, carrier,
capability and ticket. The VM owner binds that identity to an original
boxed LocalCall. No new JS invocation is created on completion. The
K queue lends package and operation strings and typed argument bytes
by distinct handles. Transferring a request clears its data handles
and retains its inner ID. Dispatch order is FIFO. Removal can move the
last outstanding ID into a hole because all live rows have already
been sent. This allows arbitrary completion order. A new request after
a pump appends beyond that sent prefix.

[observed] The linked [consumer](oracle/apple_client.lsrk) imports
the actual Apple worker, job and completion modules. A worker lookup
matches the captured call before destructively taking a job. Detach
checks the worker and carrier plus the ticket, capability and call.
The subsequent resume checks the captured identity again. A cancelled
call returns its original handle for release without a pump. A later
invocation may reissue the same outer ticket and inner ID. Its serial
does not match the previous callback. Keeping the captured handle beside
AppleNestedCompletion is a consumer requirement because the existing
Apple record has only worker, ticket, inner ID, kind and payload.

[observed] The [native comparison](oracle/local_calls.rs) starts three
live realms. All send inner ID 1. The B call first receives an error,
A receives a successful string and C retires. Two more typed requests
carry A2 and B2. A then receives an error and B a success. Both replies
include their own prior state and original token. The stock and adapted
traces match all eight events including the packet bytes and reply text.
A successful native return is insufficient evidence on its own.
The harness changes the dispatch ID, selected VM handle and completion
ID independently. Each must break the live test with its own diagnostic.
The unmodified suites exercise the existing Ibex paths. The shared
interface has a supplemental native client and a separate K client.
Neither is the shipping Apple worker or a port of the guest collector.

[observed] The shared module added four hand-written replay tests and
five generated from the stock VM. Sixteen directed edits must fail a
common named test on all three Laser arms. In the first random sample
39 of 40 were refused. The remaining mutation changed a length guard
to reject a completely full table. The two-slot fixture now looks up
the last ID while both rows are occupied. The survivor fails
test_ibx_shared_queue by name. All 40 failed in the repeated sample,
with zero timeouts. The index records the joined inputs and compiler
without rerunning other modules' sweeps.

### Cost and uncertainty

[observed] The [paired benchmark](oracle/bench_paused.py) places the
stock, K and equivalent Rust clients in one test binary and builds
exact-js-ibex with opt-level 3. Dependency crates retain their test
profile. The equivalent client replaces each shared operation with
[ordinary Rust](oracle/bench_paused.rs) on the same record layouts.
The live comparison keeps the stock VM and LocalCall methods on all
arms. The stock path skips the shared tables and retains its original
box. This isolates the added provider layer. The tests also compare
the full adapted Ibex path separately for correctness.

The [raw pairs](oracle/paired-paused.txt) alternate measurement order,
discard two warmups and retain 21 rounds. The transition loop times
16,384 single-request lifecycles per batch. There is no separate
shipping primitive for these operations. A live batch runs the
three-realm scenario eight times after module compilation and plan
construction. Each run checks the result. Time ratios use within-pair
medians and 10,000 bootstrap resamples.

| Operation | Median ratio | 95% interval |
|---|---:|---:|
| K transitions / equivalent Rust | 6.106 | 6.009–6.395 |
| Repeat / equivalent Rust transitions | 1.005 | 0.963–1.054 |
| Live K client / equivalent Rust | 0.939 | 0.831–1.101 |
| Live K client / stock | 0.920 | 0.775–1.053 |
| Live stock repeat / stock | 1.016 | 0.821–1.205 |

[observed] The carrier, call, request and resume records occupy 24,
56, 40 and 32 bytes on arm64. The adapted job occupies 104 bytes
including its Vec descriptor and outer loan tuple. The stock Box
pointer takes eight bytes. Both arms also allocate a VM. The numbers
exclude backing allocations, the root map and peak VM memory. The
new [writer run](oracle/paired.txt) measured 4.121 times shipping
Rust (4.106–4.264). Its retained capacity was still 3,269 bytes.
The isolated provider regresses. The live intervals include a
regression and do not establish parity. Keep Rust in place.

[inferred] The Rust compiler can specialize the in-process transition
sequence. Several exported calls cross a native boundary for a single
packet. A future timing pass should profile a combined dispatch and
park operation, keeping the point of ownership transfer visible on
failed sends. It must retain the stale callback checks. There is no
measurement here of Swift callbacks, UI wakeup or engine settlement.

### Sub-RFC D. Check consumption of an external loan

[proposed] Support an owner-bound, single-use loan for a worker-local
resource. A take would invalidate the slot before any operation that
can reenter the worker. A successful resume would consume the loan,
while refusal would leave it attached to the detached row for cleanup.
A copied identifier alone would not authorize a second resume. Check
double use, release after take, reentry, stale generation and failure
during dispatch in both native and Wasm builds. The current explicit
phase and identity fields give a usable protocol. Arbitrary copies of
public records still need a trusted owner to enforce uniqueness.

[observed] A cross-module Wasm build with the single-file stack option
returned `Wasm arena loans between modules exclude custom shims and linker arguments`.
The linked client now uses default arguments. An isolated scratch Cargo
run lost IBX_LINK_DIR between processes and stopped with NotPresent.
Exporting it to that subprocess fixed the run. The main check sets it
when preparing the same overlay. A benchmark edit initially renamed
the loop index before extracting its source, causing a substring error.
The corrected benchmark ran with eight live iterations per batch.
The lane fence precludes outside review. The design panel seats remain
open and this is an experimental handoff.
