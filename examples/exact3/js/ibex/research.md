# Ibex carrier experiment

**Type:** Research
**Status:** Draft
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

## Dependency snapshot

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

[observed] The [second run](oracle/paired.txt) checks the adapted result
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
