# Apple account origin

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-15

## Deadlines

[observed] The lifecycle idle law uses the maximum u64 for no pump.
With two time samples, K can make the past, equality and absence choices
using a guarded difference. See [wait.lsrk](wait.lsrk) and the
[oracle](oracle/vectors.rs). The host supplies both directions of the
difference since Rust Instant has no common epoch. Nanoseconds wrap
like the original u128 to u64 cast on a future delay. The K function
has no allocation, and the ABI returns a status independently of the
idle sentinel. See LLP 0041.004, Conversions.

[inferred] Retain portable widths and existing syntax. An ordinary
inlined Rust call may cost less than an ABI crossing and two clock
conversions. Compare at the public API including the conversion.
The repeat control estimates timing variation, without isolating
compiler cost. No language change proposed.

## Review

The assignment prohibits independent reviewers and remote commands.
Astra 6.3, Fable and Neon remain open. All assessments here are the
author's. Shipping Rust stays in place.

[observed] [Initial pairs](oracle/baseline.json), measured on macOS
arm64 with the pins in evidence.json, give 2.35 ns per call for Rust,
8.05 for the adapter and K, 2.30 for Rust repeated. The median paired
ratio is 3.283 (95% percentile bootstrap 2.813–3.491, 10,000 resamples
with seed 417). Control 0.982 (0.932–1.026). Peak RSS 6,586,368 bytes
covers the entire process. Neither wait function allocates. This tests
the shipping function with optimization level 3 in a dev workspace,
without release LTO. The results preclude adoption. No inference about
end-to-end lifecycle time follows. To recompute, capture both streams
of check.sh bench and pass that file to oracle/measure.py.

## Carrier and Apple completion

[observed] The existing header and redirect fixtures replay on all
three arms and Wasm. The first private test of the form media type
failed on all three arms (126 passed, test_ao_http returned 0). Its
buffer and expected length were 32. The Rust literal has 33 bytes.
Correcting both gave 127 passes. The integrated overlay passed 43
tests, with 34 test threads reaching the binding. Counts exclude
worker names. No timing conclusion for network or scheduler work.

[inferred] Keep the gate lock through send. The experiment holds the
queue lock over both debt accounting and payload publication, removing
a transient gap in the reference between its atomic decrement and
queue push. This is a behavior difference under races. The carrier
still owns the actual vector of opaque replies and OS resources.
Locations in the byte input fit in one u64 per field. The adapter
reserves up to two bytes of index storage per input byte then allocates
Rust strings. Substantial waste on long fields warrants a later sizing
pass. The gr_utf8 and gr_put helpers come from grants, base text from
snapshot 006 and the grant policy from secrets. No compiler change is
needed for this representation.

## Launch

[observed] read_record and write_record work over borrowed byte banks
and integer spans. A global CR or NUL error wins before missing fields,
then the OAuth validation runs, then grants. The configuration validator
imports the existing auth/oauth declarations and the grants Unicode and
origin helpers. The module join in oracle/join.py selects whole declarations
from unchanged files following the OAuth lane. It needs oa_digits from
record and base_digits from number. Initial incomplete joins reported
LSR0102 on each in turn. Joining the entire number module without fields
also reported LSR0101 on base_Width and base_Decimal. Selecting the
one needed declaration avoided a duplicate types file.

[observed] The first wait mutation run accepted addition instead of
subtraction because all earlier samples had a zero operand. The expanded
fixture includes nonzero origins. Including both samples in the test
name resolved an LSR0102 duplicate at delta 1. On the launch overlay,
211 checks passed on the three native/Pilot arms and Wasm. The Rust suite
passed with 37 test threads entering K. The original host creates the
product, path, handles and entropy and renders the public String results.
Scratch for validation scales with the input, up to 54 times the byte
length plus framing and spans in the adapter. This has no demonstrated
memory or speed parity. Treat the 32-bit workspace limit and the OAuth
port's URL coverage as unresolved. No new language proposal.

## Origin and lifetime

[observed] The frame uses 96 bytes per origin. Each registered flight
uses another 16 bytes plus the opaque Rust ticket object and vector
capacity. Dispatch reserves the next id without charging a failed send.
K keeps the table in issue order, shifts on removal, clears the visible
mount while waiting on the first partition read, and checks the old
mount on every view access. The oracle actually runs World::local
with both startup modes and records the reference observations. The
activation fixture does not capture an arbitrary interleaving of
completions. No credential values are recorded.

[inferred] Compared with the original HashMap plus a sorted cancel list,
stable compaction has a quadratic worst case for mass retirement.
Measure concurrent flights and close latency separately before retaining
this design. K and Rust share no host pointer. Rust keeps the mutexes,
typed payloads, worker and door object dispatch, including its generic
lifetimes. No performance conclusion for integrated origin work.

## Startup

[observed] A single u32 per completion under the host mutex transfers
the prepared value once. The loser cannot take it again. A typed
payload stays with the Rust worker. K selects the lease action, cache
lookup, busy error, write update and invalidation. The oracle probes
Trying against the reference test backend with absent, successful and
refused cached answers. All four million generated comparisons for
record and header codecs agreed on this host, with 419,884 accepted
header lists and 69,557 accepted records (seed 417). These grammars
sample the application's configuration shape. They do not establish
URL equivalence over the entire OAuth domain.

[inferred] The virtual lease needs both thread identity and scope.
Pass the equality observation across the boundary. Encoding a ThreadId
as an integer would require a separate identity map. The host still
owns the typed HashMap, Try scope cleanup and synchronization. Each
lookup takes an extra ABI call, and a through read now probes the
answer map. These are unresolved overheads. No K syntax change proposed.

## View and module boundary

[observed] The direct engine and the reference view give the resize
verdict and acceptance on fresh instances of the local test world.
The K verdict matrix also checks posts, runs and wakes. The view clock
uses f64 in the same order as view.rs. The time edge tests cover overdue,
future and equal times, limited to ordinary finite values. There is no
demonstrated timer performance win. Swift, raw pointer lifetimes,
error buffers, input boxing, identifiers and revision transfer are
host code. No new syntax needed for clock arithmetic. See the lane
blocker for the failed use of the name when.

## Negative controls and timing limits

[observed] The final seeded campaigns are in [oracle/kmutate.tsv](oracle/kmutate.tsv).
A scope write with no room used to survive because the ordinary scratch
was always large enough. The four-byte loan for a one-byte scope catches
the missing refusal. View comparisons at equal time and equal tolerance
survived under value equality. A pinned rustc probe evaluated
`(due_at-now).max(0.)` followed by `tolerance.max(wait/10.)` with
negative zero separately in due_at and tolerance. Both results had
positive zero bits here. Correcting the tolerance comparison and adding
two bit assertions caught both edits. [One survivor](mutation-survivors.tsv)
in wait has identical behavior for all u64 pairs. Each campaign sampled
up to 40 sites, so untested substitutions remain possible.

[observed] The integrated batch now requests the inbox drain, door pump,
sign-in steps, refreshes, sends, canceled ticket snapshot, app refusals,
two cancellation passes and mount follow in K order. An inline callback
cannot be delivered within the same batch. The K flight table is still
lent by the adapter. Rust executes capability dispatch, materializes
requests, retains in-flight handles and formats app failures. One
sign-out in the real loopback fixture canceled request 2 at generation
change 1 to 2. Its late completion counted stale once. The replay uses
the observed id, generations, cancellation count and stale count.

[inferred] Keep the experimental overlay. The remaining typed work and
a real dependent comparison are unresolved. The wait baseline includes
the ABI and a mixed clock conversion. No result here supports replacing
the whole crate or extrapolating the wait slowdown to actual app launch.

## Proposed follow-up

[inferred] [Checked host completion slots](host-handles.rfc.md) isolates
the remaining ownership question. Test generated bindings over existing
pools before adding language support. This is a local draft under the
port fence. No change to Laser is authorized by this experiment.

## First pass comparison

[observed] The [first pass repeat of 21 pairs](oracle/final-benchmark.json) repeat the
wait workload with the expanded library. The medians in ns per call are
2.182 Rust, 7.186 K with adapter and 2.156 Rust control. Median paired
K/Rust is 3.196 (95% bootstrap interval 2.767–3.378), repeat/Rust
0.998 (0.982–1.027). Maximum combined process RSS is 6,586,368 bytes.
The baseline and repeat both show a regression. No rollout. There is
no integrated cost comparison or separate peak RSS per implementation.

[observed] The first pass check regenerated 239 reference vectors and ran
21 private tests. The 260 passed in each of optimized native,
forced checks with sanitizers, Pilot and Wasm. Lean approved 643 of
1,262 sites and retained 619 checks, including dependencies. The
original and overlay runs passed the same 43 tests. Of those, 38
directly reached a binding on their own test thread. Three additional
Swift checks with doubles passed. The scratch bypass disabled all 42
origin and sheet entry wrappers together. The unmodified header round
trip rejected it. This joint check does not prove individual sensitivity
to bypass for every entry. The updated evidence below replaces these counts. An initial link failure of the
grammar example, syntax probes and adaptations are in the lane blockers.

## Update 4 reassessment

[observed] The joined library has two comparisons with runtime needles.
The OAuth dependency rejects duplicate query names. Rust vectors include
both aa followed by bb and aa repeated. The cache uses the same primitive
for exact names. Its replay distinguishes aa, a, bb and ab before and
after deletion. Grant comparison uses the vendored base comparison via
gr_eq and the recorded names notes.key, other.key, notes.key. The other
silent-result scans use the joined declarations, including the unchanged
base 006 snapshot. The largest fixed array occupies 16,000 bytes.

[observed] A typed startup result and a carrier completion now occupy
separate slot tables. K chooses the next operation on start, failure
and unlock. In the queue each row holds a tagged command and flight id.
The pump moves the detached batch, so a synchronous answer during a send
enters a later batch. The word table adds 16 bytes per queued answer,
excluding capacity and allocator overhead. The priming cache uses four
bytes per end plus the exact name bytes and an opaque Rust result.
Lookup and deletion are linear. Building a very large primed set by
repeated lookup is quadratic. These costs and the common queue lock
need integrated tests before adoption.

[observed] Mutation of the implicit grant test and reversal of the
UTF-8 scalar error test each stalled an optimized test process. The
affected campaigns were stopped without counting either as a rejection.
The final functions bound iterations by input bytes. Every explicit
grant consumes a newline and a nonempty name. The required fields
leave room for the implicit access grant. Each scalar consumes at
least one byte, including a replacement at an invalid byte. The
repeated campaigns completed. Removing the early return on a short
output has the same bytes and status since gr_put propagates its
sentinel. It may do more work. The other unchanged result is the
zero wait at equality.

[inferred] The index and request forms remove the need for language
changes to pattern matching, general closures or stored slice loans
for these decisions. Maintaining two tables with manual slot agreement
remains a risk. Keep the checked host slot trial in the linked sub-RFC.
A u64 index alone cannot widen the u32 length of a generated ABI loan.
For huge native inputs, evaluate segmented storage and incremental
validation before proposing a second slice ABI. No claim covers
allocation failure or an input or workspace exceeding the ABI width.

[observed] The Apple callback tests use only fixture input. Real platform
callbacks, final release and borrowed scene objects stay in Rust.
Per-test binding markers cannot certify those lifetimes. The original
Swift tests provide their own definitions. No unmodified downstream
test in the pinned workspace exercises this library at runtime.

## Update 4 evidence

[observed] The [full check](evidence.json) verified 701 sites with
643 residual checks. All 256 regenerated Rust vectors and 32 private
tests passed on O3, forced ASan/UBSan, Pilot and Wasm. Six million
seeded comparisons agreed including view and callback UTF-8 behavior.
All seven fresh K faults failed. The new sample rejected 249 of 251
mutants. The two equivalent changes are listed in the survivor file.

[observed] Both original and mixed library tests passed all 43 cases.
The Swift doubles passed three additional cases. Thirty-eight Rust
test threads entered K. With the vectors and worker threads included,
49 entries were observed. Suppressing each required marker in turn
failed the trace audit. A build with all 57 generated origin and
sheet wrappers bypassed failed the unmodified header test. Eight
wrappers lacked a direct marker. One of these, ao_cancel, is called
within ao_scan. The others are ao_erase, ao_prepare, ao_failure and
ao_base, ao_due, ao_leeway and ao_wake. They have K tests only here.

[observed] In the [optimized dev comparison](oracle/steer-benchmark.json),
wait took 2.172 ns per call in Rust and 7.446 ns through the K adapter.
The paired ratio was 3.347 (95% interval 2.901–3.442). One combined
header and record round trip took 6,564 ns in Rust and 3,310 ns through
the K adapter. The ratio was 0.500 (0.490–0.510). Combined peak RSS
was 7,766,016 bytes. The workspace's dev profile optimizes external
dependencies. Some Rust workspace dependencies still have dev settings,
so the codec result needs a separate shipping-profile comparison.

[inferred] The cold path allocates five validation buffers and lends
slices on each record. For future profiling, measure scratch reuse
separately from the cost of validation. Measure the wait decision at
the end of the pump so that the frame, debt and clock conversion can
be reused. A benchmark of an isolated function cannot establish whether
these changes improve a complete turn.

### Shipping Rust comparison

[observed] The [release run](oracle/release-benchmark.json) used
`cargo rustc --offline --locked --release` with thin LTO and the
workspace's single codegen unit. Each of 21 pairs alternates the first
two paths and follows them with a Rust repeat. Intervals are the 2.5
and 97.5 percentiles of 10,000 paired median bootstrap replicates,
seed 417. Values below include the Rust conversion and allocation
costs at the K boundary.

| Operation | Rust median ns | K median ns | Paired K/Rust and 95% interval | Repeat/Rust and 95% interval |
|---|---:|---:|---|---|
| Wait | 2.003 | 6.804 | 3.408 (3.396–3.470) | 0.980 (0.807–1.000) |
| Headers and record round trip | 1,269.9 | 3,237.5 | 2.529 (2.520–2.556) | 0.997 (0.993–1.000) |

Peak process RSS was 7,520,256 bytes for both implementations together.
The two-header fixture includes a Unicode value and a newline. The
record contains two equal-length distinct grants and a duplicate.
One iteration includes both encoder and decoder calls on both formats.
The release build reverses the apparent advantage in dev. Neither
workload meets parity. An integrated application comparison, separate
peak memory measurements and a race analysis remain outstanding.
Keep the shipping Rust implementation.

## Post-audit experiment

[observed] The reviewer confirmed the six partial rows on Linux and
reported a blind spot in call tracing. The same bindings can be called
while the caller discards their answers. The [paired-output
probe](oracle/probe.py) varies the library under an unchanged adapter,
then repeats the reviewer's substitutions against the changed library.
This identifies five actual result dependencies across the two platforms.
The trace remains useful for naming tests. It cannot prove a return value
was consumed.

[observed] Each reported large input failed with OverflowTrap on the
previous adapters. The three cases in [large.rs](oracle/large.rs) now
pass. Callback conversion lends at most 1 MiB input and 3 MiB output
per call. On nonfinal pages the K splitter looks back at most three
bytes for an incomplete scalar. A valid scalar has at most four bytes.
If the prefix up to the boundary is already malformed, the next page
cannot make it valid. Otherwise re-reading the unfinished prefix gives
the same maximal subpart and error width as processing one buffer.
Rust owns the cumulative output. The view passes the offset of each
page as u64 and still uses safe str conversion after the K decision.

[observed] For records, a preliminary 16 field slots and eight grant
slots double on a K capacity response. Direct validation uses
oa_config without a wire list, followed by oa_field on every borrowed
scope before reporting a possible secret error. This preserves the
ordering when two fields are bad. Differential replay compares the
packed and direct paths. In the long scope case scratch for URLs is
independent of the 239 million scope bytes. Keeping explicit Rust
compatibility functions increases the retained text in the overlay.
See the [audit response](AUDIT-RESPONSE.md) for the distinction
between K-tested inputs and host-only wider codecs.

[observed] Adding both forms of bücher.example to the replay reached
gr_already_nfc and exposed a debug Wasm stack overflow. The test helper
previously reserved 13 KiB in front of the nested normalization and
Unicode arrays. It now reserves 2,304 bytes. This affects only the
bounded fixtures. The vendored source remains unchanged. In an early
version two separate scope loops inside ao_validate failed the Lean
cutpoint check. Extracting ao_scope_fields gave the verifier independent
loops and preserved the public status order.

[inferred] Pages, spans and monotone offsets express the audited cases
using existing K. A wider ABI would simplify the single-buffer
compatibility boundary. A performance case for changing the language
would require a direct comparison with segmented parsing. The existing
host-slot RFC remains a separate ownership question. No extra reviewer
was convened for this audit response.

### Updated shipping comparison

[observed] The [new 21 release pairs](oracle/audit-release.json) include
the same wait inputs and combined codec fixtures as before. The wrapper
now asks for one checked Instant difference. K handles the conversion,
wrapping and idle decision. Timing includes conversion and the actual
adapter allocations. Bootstrap intervals use the same paired procedure.

| Workload | Rust ns | K ns | Paired K/Rust and 95% interval | Repeat/Rust and 95% interval |
|---|---:|---:|---|---|
| Deadline | 1.968 | 3.290 | 1.431 (1.263–1.680) | 0.993 (0.936–1.001) |
| Combined codecs | 1,259.3 | 2,958.9 | 2.383 (2.349–2.417) | 0.997 (0.989–1.004) |

The two paths together reached 7,454,720 bytes peak RSS in this
benchmark. This excludes the large regression processes. The paired
median is computed from within-pair ratios. It can differ from the
ratio of the two marginal medians. These shared-machine measurements
show regressions on both workloads. No adoption or integrated
performance conclusion follows.

## Update 7 refresh

[observed] The whole check ran again on compiler 3214567e with Rust
1.100.1 and base snapshot 007. It took 20 minutes 55 seconds on a
shared, loaded machine. See [evidence.json](evidence.json).

- Lean approved 718 sites, with 638 run-time checks
  left. Under 9d7587d8 the counts were 701 and 643, for K text that has
  changed since. The total rose. The check does not compare
  individual sites.
- 304 K tests passed on native O3, forced ASan/UBSan and Pilot,
  and in both the debug and the release Wasm builds. 268 of the tests
  are Rust vectors. No run exhausted its fuel.
- The audit-response inputs passed: 1.5 billion bytes of lossy text,
  2^32+16 bytes of view text and a 239-million-byte scope. The one-million
  seeded grammar comparison passed again. So did the five paired-output
  adapter paths.
- The unmodified Rust suite passed 43 tests both ways, with 3 ignored.
  38 test threads entered K. The bypass build, with 59 bindings
  returning early, failed the first header round trip. Removing any one
  of the 49 required entry markers was detected.
- kmutate swept again the four files whose text had changed since their
  last sweep: carrier (40 refused of 40), launch (39 of 40), view (38 of
  40) and wait (17 of 21). ffi, host and startup kept their 9d7587d8
  rows, because their text was unchanged. In total 253 faults were
  refused and 8 were equivalent. Every survivor matches a line in
  [mutation-survivors.tsv](mutation-survivors.tsv).

[observed] Updates 5 to 7 changed no diagnostic in the eight blocker
probes (`BLOCKERS.md`, recheck section). Shared records, function
parameters, borrowed arenas and private `u32` cases all apply within
one K call graph. What still holds the remaining Rust is an operation
stored past its call (a carrier completion, a lent clock), a foreign
object (`AccountDoor`, `CollectionPlan`, a C pointer) and a typed
one-shot slot (`Start<P>`).

[inferred] The ported K does not need these updates. Its numeric frames
already cross as slices, and the vendored joins pick private
declarations, which imports still cannot reach. Rewriting the frame as
a shared record would make it easier to read, but would move no
ownership. So I left it unchanged.

[observed] `Request`'s redacting `Debug` was considered for K and
dropped. Its `id` and `body` follow the caller's `{:x?}` flags, and a
`Formatter` gives no stable way to read them. So K could not produce
every output Rust does without handing the integers back.

[observed] The lifecycle tests and their fixtures are now `replayed`.
32 of the 34 cases entered K. The two that did not,
`seeded_early_cancel_without_gate_lets_retired_exchange_send` and
`seeded_pump_at_once_while_in_flight_is_refused`, call only test-local
laws and the fixture carrier. They have no rung, because rung 3 needs a
Cargo dependent and none exists at the pin.

[observed] One `./check.sh bench` run under 3214567e is in
[update7-benchmark.json](oracle/update7-benchmark.json). It used the dev
profile at opt-level 3 on a shared, loaded machine. Deadline K/Rust was
1.445 (95% 1.324–1.610) and the combined codecs 0.463 (0.434–0.475).
The repeat control on the deadline spread from 0.398 to 1.054, so that
workload's timings are noise-dominated. Under 9d7587d8 the release
profile with thin LTO reversed the codec result to 2.383. This run does
not change the decision to keep Rust.
