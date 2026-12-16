# Session effects

The reference clipboard tests and extra mount changes produced 87
operations. The native and Wasm release builds use the clipboard
writer and size limit unchanged. K clears the FIFO and retires the
single outstanding writer on a mount change. It preserves the ticket
counter. Nine of the first 32 mechanical edits survived on capacities,
queue compaction, writer refusal and counter exhaustion. The extra
K-only loan tests refused those nine, including the exact fit where
the head must stay put. Clipboard ownership is complete within the
group's bounded storage contract. The 64 MiB limit applies per string.
The packed FIFO, including four-byte lengths, must also fit a u32
slice. The replay makes no claim for a larger backlog.

The HTTP check initially had 11 survivors in 32 trials. Descriptor
lengths at and above u32::MAX now exercise all eight overflow messages
without creating multi-gigabyte inputs. The one equivalent edit is
in mutation-survivors.tsv. The K-only admission error -2 for inconsistent
loans is separate from the public Rust error strings. Public frame errors
take precedence over missing output storage. The replay's combined
codec dispatcher failed the Lean cutpoint check even with a named loop
bound. A separate decoding check passed.

The seeded Rust differential compared a million calls each to request
and header encoders, response decoding and preload eligibility. Of the
million decodes, 510,797 succeeded and 489,203 produced the same error.
The sample includes all byte values, empty values, UTF-8, cuts, unknown
counts, duplicate headers, GET case changes and requests with bodies.

[Timing](oracle/bench.tsv) alternates 100,000 three-pair decodes in each
direction after one warm-up. The two columns after the round give Rust
and K ns. Both materialize an owned Rust vector. The K adapter additionally
lends 4,096 stack bytes for offsets and 128 for the error. This deliberately
measures the cost of the boundary. K took longer in all nine pairs. The paired
K/Rust ratios ran from 1.85 to 5.02 with a median of 2.36.
The separate medians were 29,989,167 ns in Rust and 124,948,319 ns
with K. The run order flips each round to reduce order effects.
The spread on a shared machine limits any prediction for Android.
Both owned results reserved 210
bytes each, measured by vector and string capacities. Extra stack
space was 4,224 bytes in K's adapter. These figures exclude allocator
overhead and are not process RSS. The K decoder rechecks
offsets after validation, crosses an ABI and constructs Rust
Strings from the returned spans. These measurements include all
three costs. A follow-up could measure validation and projection
separately before considering changes to either. Keep the Rust
implementation in production.

## Deadline ownership

The arm's engine stamp is an opaque Copy type with a private field.
The adapter keeps that engine-issued handle for the duration of the
session. The first twenty K words include the only presence flag, engine
session and generation, token, tolerance and both times. On a post
the adapter materializes ArmedDeadline from these words. Clearing
presence makes an old handle unusable. The clock callback hands
seconds and subsecond nanoseconds to the shared K clock. Live reads
use millisecond bits and pause edges use raw nanoseconds from the
same origin. K performs the Duration conversion,
suspension accounting, fallback, clamp and early restoration.

The isolated clock capture uses the original clock with fixed instants
and cumulative offsets for 96 readings. The first replay reported
12/13 because a private test sent the bits of 1.0 into the new
nanosecond input. Correcting that input to 1,000,000 and testing short
storage and retry gave 15/15 across all three builds. The engine sample
in captured wake traces is already in milliseconds and uses the manual
override. These observations cannot establish real Android scheduling.

## Deadline bit comparisons and source inputs

The first generated wake used a negative-zero sample and a positive
zero engine reading. Rust on x86 chose the right operand on the tie.
K retained the left sign. The scheduling projection also canonicalized
a NaN with payload 0x1234. K now publishes the original arm word and
chooses the target with the platform zero rule. The 21st state word
selects the AArch64 rule. A separate K test exercises both choices on
the build host. Only the host's rule has a native Rust comparison.

The float fixture compiles the original schedule and wake expressions
from the pinned tree. A private clock supplies the bits without waiting
for a physical timer. The million-case comparison includes all triples
of ten edge values both with and without a live clock. The same 2,000
triples run under the three K builds and Wasm. They cover both zeros,
infinities, two NaNs, signed subnormals and both signs of one. The
first focused replay used the reserved name `out` for the schedule
and received LSR0002. Renaming that local fixed the parse error.

The original Rust tests still run unchanged against the joined package.
A separate Rust harness runs the source assertions and records each
query. For [deadlines](oracle/contracts/deadlines.tsv), the test-only
K scanner reads six complete files as bytes and compares 27 line
counts and first byte offsets, including absence. For
[HTTP](oracle/contracts/http_transport.tsv) it computes three line
counts and 18 search results on the activity, transport and backend
Kotlin sources. Rust checks the order of the two registration offsets.
The OS opens the files and resolves the JVM test path. K compares
its Unix file type with the regular-file observation in Rust. These
tests exercise source contracts only. They do not execute Kotlin,
JNI or an Android activity.

## Launch dependencies

The loader port now supplies launch, routing, derivation and the plan
decoder. vendor/loader preserves its three manifests and source paths.
The adapter uses its typed carrier constructor in a scratch copy of
exact-plan. The loader's full request API strips the origin. Android's
bare URL API calls resolve with the original input. The scratch carrier
therefore passes the original URL in bare mode. All three K providers
have independent symbol prefixes to coexist with the joined hybrid
release. The plan value decoder is a fourth provider. Their separate
Wasm builds establish compilation only. The Android launch adapter
projects a Rust plan for the loader, supplies temporary buffers and
converts the decoded plan back to the public carrier. The source of
these K providers is the vendored loader, plan and route code. The
group adds the ordinal, duplicate and bare-URL policy in transport.lsrk.
The checked copies of base text, radix, order and ASCII helpers match
snapshot 007.

## Pending requests and cancellation

The shared packet bank stores all waiting starts. K assigns one ID,
requests exact word and byte capacities, and accepts a retry with
the same ID. Dispatch projects the validated packet into spans and
retires its packet. A completion before dispatch retires only its
exchange. An abort before dispatch drops both. Only an abort after
dispatch appends to the shared FIFO. A short FIFO requests growth
before retiring the exchange. Rust lends the actual loader objects
by K slot rank. The packed bank adds a copy on materialization and
a linear shift on removal, so a large drain can be quadratic.

## HTTP storage and rollover

The adapter previously accumulated accepted URLs with two Rust
vectors. ah_http_offer_url retains the byte and index cursors and
writes accepted strings into borrowed capacity. A repeated URL needs
no additional space. ah_http_begin now handles growth, ID assignment
and replacement together. The overflow point is the issue of MAX,
when Rust increments its next ID. The host evaluates an overflowing
addition only at K's request. With overflow checks enabled this
panics before any visible write. Otherwise K issues MAX, zero and
then one. A reused ID can replace an outstanding loan while the
previous start notification still awaits delivery. Cancellation
selects the lowest matching ID and removes all its pending starts.

The rollover probe compiles the original Rust increment and the
adapter with overflow checks and debug assertions independently on
and off. All four combinations compare the ID, next counter, caught
panic and post-panic state. The collision test uses synthetic K state.

Encoding with more than 65,536 bytes of conservative output capacity
uses ah_http_piece. K owns field order, length checks, diagnostics
and remaining payload. Rust lends at most 4,096 bytes at a time and
materializes the Vec. A million generated header lists and a million
request lists compare this path against Rust, in addition to the
single-call comparisons. The K replay uses a 13-byte window to force
splits. Lengths around 2^32 use synthetic descriptors. This is not a
multi-GiB allocation test. The complete input projection still costs
an additional copy.

## Local operations

K now selects the mutation and module rows by name, maps a live
sequence to its capability slot, issues the permutation for retaining
opaque loans and owns an ordered directory for scripts. The driver
uses that directory when a Promise issues multiple requests and when
a completion resumes it. It lends engine capabilities and Ibex objects
as opaque slots. The Plan value provider decodes samples in K and
returns postorder events. The Rust glue constructs the public Value
variants from those events. The provider sources are the loader's
plan closure plus the value store's shape and bridge files. The VM's
Promise execution and the engine and loader calls remain host calls.
K advances the batch cursor, checks the auth fence before admission
and delivery, and marks progress on a dropped batch or finished
reply. It emits one request index at a time for a pending invocation,
including retention when the current request count is zero.

The shared reserve and output functions set the two bank capacities.
The shared directory supplies ranks for both capabilities and scripts.
The engine returns admission bytes for script pruning. A release
crosses the fence once before ah_local_resume selects a reply.
ah_sample_next consumes the verdict ordinal before advancing a
sequence. Comparing the K sample decoder against Value::from_bytes
on a million generated inputs found 388,336 accepted values and
611,664 refusals. Accepted values serialize back to the same bytes
as the corresponding Rust results.

The adapter previously tested activation, looked up mutation and
module rows separately, and translated settlement phases. One K call
now resolves the grant and module. ah_local_sample coordinates the
candidate check, decode and engine result with the shared sample
request. ah_local_finish consumes the admission bit before selecting
the continuation. Rust performs the calls into CoreEngine, the value
provider and Ibex. The focused run replays all 16 captured names and
checks the grant, stale release, missing ticket and duplicate sample.
An empty output loan originally weakened a precondition without
changing the next bounds trap. The entry now returns an invalid-loan
status for that case and the tests reject all 40 sampled edits.

The isolated tests cover slot removal, duplicate admission,
pruning, repeated names and refusal text. Name projection copies table
text on each call. The added Ibex probe uses the scanner fixture's
two declarations with a small Contract app and JavaScript pump.
It issues two reads together and completes the second one first,
refuses duplicate completion, then checks the rendered string after
both replies. This exercises the real engine and Promise machinery.
It does not cover interleaving two invocations of identical arguments.

## Findings during verification

The first added Contract fixture failed with
`type-match-subject`, `match needs an option, given string`. The
resource already had a fallback. Rendering the string directly fixed
the type error. The next run failed the final `one-two` assertion.
The scene still held the last published revision. The test now takes
and acknowledges both deltas and checks the same literal. That probe
added two lookups, two issues, two drains and three releases to the
capture. The nine records include continuation identities and frame
bytes for reverse-order replies.

The first sample of transport edits did not distinguish a pending
index from an exchange index. A private test now retires the second
slot of four before canceling the last. Empty names exposed the
`end < start` tie. An overfull table and a frame cursor at and beyond
capacity exposed four surviving local-call guards. After adopting the shared
clock, three more changes survived. An extra test refuses unconditional installation,
retiring the arm on resume and publishing a negative wait. The
clock rerun rejected all 32 edits. See [the remaining equivalent
changes](mutation-survivors.tsv).

The shared transport and packet samples initially let five edits
through in each file. An empty four-word descriptor distinguishes
every inclusive end offset from a strict one. A zero-word descriptor
must fail before indexing. A full notification bank now has a test
for a header that claims too many entries. A separate size check
exercises the last legal retry size and the next two overflow cases
without allocating a full bank. The shared drain already reports
short output without consuming IDs, so the duplicate guard was
removed. The second sample exposed two further gaps. The tests now
cancel a pending start after dispatching an earlier start and reject
a zero-word abort bank. The packet rerun rejected 32 of 32 edits.
Transport rejected 30 of 32. The two equivalent edits concern a
two-word exchange table and a count equal to the full length of a
bank with a one-word header. The shared enqueue rejects that count
before writing anything. At that checkpoint 253 of 256 edits
were refused. The current review replaces the old transport sample.

The first combined packet replay failed the Lean cutpoint
check. Splitting length and span comparisons into separate K
functions kept both comparisons and passed certification.

## Joined verification

The [recorded run](evidence.json) matched all 539 captured records
on optimized native, forced ASan/UBSan, Pilot and wasm32. All 26
three-arm tests passed and the suite rejected each of 22 directed
edits. Lean approved 966 of 1,635 sites in the joined release on
both targets. The other 669 retain runtime checks.

The Rust adapter run passed 178 upstream tests and six additional
probes with 12 ignored. Replacing K answers produced failing tests
for 51 direct effects entries, the plan value decoder,
two shared diagnostic entries and four flight or session entries.
The separately compiled launch providers have build evidence and
exercise through the public launch calls. The bypass count does
not measure each of their internal operations.

The release ledger combines five preserved samples of 32 edits each
with four samples of 40 from this review. Of 320 edits, 317 failed
and [three](mutation-survivors.tsv) leave the observed result
unchanged. The separate test-only source scanner rejected 40 of 40
edits with both traces present. The checker verifies the pinned
inputs and the recorded result hashes before reuse.

## Coverage limits

The host loans must fit u32 slice lengths even though Rust allows
larger buffers. Metadata can test a descriptor beyond u32 and the
named error without a full allocation. The shared pending packet bank and
response decoder still need a single contiguous u32 view.
The host supplies seconds and subsecond nanoseconds. The shared clock
returns live milliseconds and a u64 nanosecond reading. After about
584 years from session creation the nanosecond value would wrap.
Pausing across that boundary would lose time.

All three capability-door cases run against the combined adapter.
The effects-only replay compares the transport steps. The engine
and the rest of the session remain outside this group's evidence.
The HTTP source check above covers all the inputs of its single test.
A workspace reverse-dependency query finds no consumer of
exact-android, so none of these rows earns rung 3.
