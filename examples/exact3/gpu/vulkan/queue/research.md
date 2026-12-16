# Vulkan queue ownership and replay

- **Type** Research
- **Status** Draft
- **Systems** Laser K and Exact3 GPU
- **Author** Codex
- **Date** 2026-12-16

## Scope and findings

[observed] Three source files have partial differential evidence. The
four physical test files remain untouched. See [coverage](coverage.csv).
The crate is disabled on this host. The harness copies selected Rust
bodies from the pin into isolated test crates, supplies deterministic
effects and compares outcomes with K. The comparisons cover individual
decisions. The full GraphicsQueue and its dependent still need a live
test through the lead's adapter.

Failure at the second or third inspection publishes older completions
and still retires eligible objects. A trace-held completion does not advance
the serial. A fault behind a higher serial cannot jump the FIFO. A lost
queue refuses an offscreen target before checking either dimension.

## Completion baseline

[observed] The original [vectors](oracle/vectors) and [evidence](evidence.json)
cover the snapshot oracle. The named workload in README uses the same
208-byte, three-flight row on both sides with six retirements. The
[21 pairs](baseline.json) give a K/Rust median of 1.032 with a seeded
95% paired bootstrap interval of 0.994–1.166. Repeat Rust/Rust gives
1.064 (0.961–1.126). Neither loop allocates per call. Median peak RSS was 2,555,904 bytes in each arm,
including startup and prechecks. Both arms first compare all 26 words.
The initial harness accidentally included the bypass variable lookup
and an unoptimized test binding. Its 5.87 ratio measured instrumentation.
The recorded run compiles the untouched generated binding with rustc -O.

[inferred] The call boundary and residual bounds checks could matter on
these short prefixes. Measure batching only when a caller can preserve
inspection order. This comparator is equivalent optimized slice Rust.
The shipping VecDeque, driver waits, release effects and integrated queue
remain unmeasured. Keep Rust. The indexed loops need no syntax change.

## Admission and generation

[observed] The manifest graph reuses the lead's manifest and device
snapshots. No separate parser, hashing primitive or UTF-8 implementation
was needed. The [bundle harness](oracle/bundle.in) runs the pinned
manifest crate and the Rust host functions on synthetic sealed modules,
broken identities, header errors and seeded byte edits. Its success test
for a nonempty census injects an allowed seal in private K. The fixed
production census never changes. No real game bake was available.
One unresolved performance question is the cost of rewalking verified
records for their seals. K holds a 64-byte hex buffer and a 32-byte hash
plus the output loan and decoder scratch. It publishes no pointer.

[observed] The [generation oracle](oracle/generation.in) keeps Rust's
closure, retry and recovery decisions. Doubles log effects and emulate
time, sleep, context, surface and worker responses. An observer records
the release argument. Both normal and interrupted runs compare operation
order, targets, replies completed, ownership counts and progress. Guards
check ticket exhaustion and stale completions. The close and recovery
rows occupy 168 and 120 bytes. A late failed finish consumes earlier
completed work. This comparison excludes native waits or allocator costs.

[inferred] Keep the explicit request protocol. Using a bounded scalar loop
for the name decoder also bounds a deliberately damaged progress step.
The fixed record widths fit the existing K surface. No language change
is proposed. The timing gap on the real subsystem remains open.

## Submit and poll

[observed] The Rust test doubles run the original submit_work body and
the original work-tail predicate. The effect trace compares every
attempt, its target and the final seven flight words. A 41-word
submission row reserves 328 bytes. The polling fixture reserves 840
bytes including three flight slots, three fault slots and eleven reply
slots. No per-step allocations in these K controllers. The Rust oracle
uses test-only collections, so its elapsed time is unsuitable for a
claim about shipping queue speed. A live timing comparison is pending.

[observed] Poll compares the original reap, complete_front, record_loss
and publish_faults with synthetic transfers, timestamp results and reason
tokens. The test does not establish diagnostic rewriting, native release
or arbitrary readback byte streams. A second call on a full lost outbox
caught an omitted early return. A maximum generation exposed a second
boundary. The final sweep includes both cases.

[inferred] A small tag and an opaque storage loan make the suspension
points testable. A shared typed owner is still preferable to reusing
integer slots for unrelated lifetimes. Test that as a library composition
before any syntax changes. The completion benchmark remains the sole
timed workload and does not license replacing native submission.

## Session, projection and registration

[observed] The [session harness](oracle/session.in) stages from_context
with a context double and the pinned device ResourceTable. It runs the counter macro in debug mode
with overflow checks disabled to compare wrapping updates. It checks
identity, capability flags, loss, launch failures and warm-cache reasons.
Cache bytes and validation messages remain with the native providers.
The session projection takes 224 bytes including the query and answer.

[observed] A million seeded pairs compare one property name and one
manifest each. The two host entries share a generator. A separate
[projection](bundle/projection.lsrk) walks verified records in borrowed
storage. It requires nine words plus five per module. The registration
controller takes 22 words, nine per input or retained artifact and one
per staged module. It validates limits before creation, stages leases
privately and unwinds on failure. Input order and exact key and artifact
interning are caller obligations. The harness uses synthetic artifacts
and driver responses. It cannot certify a real baked shader.

[inferred] Repeated manifest walks could be avoided by retaining offsets
and lengths with an immutable loan. Measure that tradeoff with real
assets and check lifetime through device recovery. The K loops need
explicit capacity checks. The protocol currently expresses the checks
without changing K syntax.

## Composing shared owners

[observed] A separate [trial](oracle/owner.py) joins published handle
rows, objects, flights, command classification, presentation and submit
logic. It exercises the handle table's actual commit and cancellation
paths. The candidate roots are tokens. A submission lost at the driver
boundary keeps its staged objects on the retirement list. A normal
refusal cancels the handles without appending a flight. A successful
no-work frame leaves hazards untouched. Eight u32 words track the
transaction alongside caller storage. The full descriptor table and
the removal of destroyed objects from native hazard tracking still
require the finished frame reader and object owners.

[observed] The first commit sweep allowed seven changes. The new guards
distinguish capacity from the policy limit and verify empty batches,
hazard preservation and the absence of retirement on acceptance. A
second sweep exposed two gaps when capacity exactly matches the limit
and a count exceeds its loan on a successful frame. Both have tests.
Local record arrays accepted a direct loan but rejected a mutable prefix.
An explicit checked count now allows zero staged objects in spare storage.

[inferred] The shared K records make the commit rules easier to inspect
than the scalar requests. They also require staging imports separately
from the aggregate build. Test a single long-lived typed queue with real
providers before changing the language. There is no proposed language
change or sub-RFC. The lane forbids reviewers and outside calls. The
Astra 6.3, Fable and Neon design seats remain open.

## Reproduction limits

[observed] Early Rust staging failures included E0433 for a crate-root
super path and E0425, E0432 and E0433 after a test clock shadowed std.
Nesting the fixture and qualifying the imports fixed them. The generated
K trace mixed spaces and tabs and was rejected. It now emits tabs.
The first host mutation run left five survivors and two timeouts. A
bounded decoder loop, short loans and private census cases made progress
and rejection observable. The remaining equivalent edits are listed in
[the mutation ledger](mutation-survivors.tsv).

[inferred] Keep the shipping Rust path. A full timing run needs a
supported driver and the lead's adapter. Include actual waits, allocation
and peak retained memory for acceptance, refusal, loss and recovery.
Profile the integrated queue separately before repeating the comparisons.

## Update 7 follow-up for lib.rs

[observed] The requested pre-change rerun used the same 3214567e
compiler. Counts and evidence were unchanged. The new combined drain
then compared the pinned reap and complete_front bodies on one million
additional generated inputs, plus 48 saved rows. The first fixture used
a wide serial as the encoder slot and got status 4. Separate u32 slots
now leave full serials intact. An accepted `>` to `>=` mutation required
a command at u32::MAX. The revised sweep caught 40 of 40.

K owns the three flight slots, retirement and pending fault arenas, typed
reply outbox and view releases. It compacts the remaining input rows
on publication. Native objects and transfer data still need retention
by provider. The separate commit test continues to use shared handles.
The completion timing above measures the smaller prefix operation only.

[observed] The counter harness compiled Rust's macro under all four
debug and overflow settings and compared 40 additional cases including
state after caught panics. The new controls change a returned status
after a real call and independently substitute the oracle answer.
All 20 exposed queue entries failed each negative control. There are
no floating point parameters in these entries.

The shader projection also ran one million generated records. The
manifest graph now checks the local base text bytes against the latest
published snapshot. That changed a dependency of the projection and
host campaigns. Replaying with 007 preserved the three equivalent edits.
Other unchanged campaigns retained their compiler pins. Group totals
at this checkpoint were 1,352 vectors, 194 replay tests, six composition
tests, 397 of 400 mutations refused and 2,182 of 3,683 Lean sites approved
across the differential builds.

## Update 7 follow-up for generation.rs

[observed] The loss journal uses shared fault rows, spans into the
generation's reason bytes and an ordered output loan. It handles the
oldest flight, commands at u32::MAX, an absent command and recovery
suffixes. The first staging attempt failed on a crate-root pub(super)
and an omitted Seed import. The first native run trapped on a short
eq_at. Checking both the separator and prefix lengths fixed the trap.
A surviving separator edit exposed a missing empty final cause after
a removed fix clause. The final campaign refused 36 changes and left
four equivalent under the unpublished-output contract.

The full run compared one million additional generated journal inputs
and 48 fixed cases against the original record_loss and publish_faults.
Totals reached 1,400 vectors, 243 K replay tests, 21 negative controls
of each kind and 433 refusals in 440 seeded mutations. Lean approved
2,222 of 3,777 sites across the differential builds. Pacing flush,
native abandonment and replacement lifetimes still need live owners.

## Update 7 follow-up for host.rs

[observed] The host now stages a K map of offscreen extents in key
order, backed by GvOffscreenTarget rows. The map replaces an existing
size on resize and reports each attachment to the table owner. A
separate GvSurfaceEntry table makes native views unavailable. The
comparison exercises the original Rust method, including surface_live,
and checks the whole final map and each public diagnostic byte. Another
comparison uses actual Rc and log ownership in the Rust close method.
The K side retains all log messages until a context release is confirmed.

[observed] The catalog pairs stable byte offsets with the device's
GdShaderKey and the shared GvSpan. It distinguishes a duplicate from a
same-key change without truncating the key. Keys are ordered by
gd_shader_key_order. Only a full byte comparison establishes identical
canonical artifacts. A shorter second record, a key at either end of
the index and a conflict with equally long bytes all have fixed tests.
The test pool covers each of the 32 key positions. The typed input
assumes immutable provenance-checked records. Arbitrary unverified bytes
must first go through the manifest validator.

[observed] The first catalog campaign reported 37 refusals, two
survivors and a timeout when the progress step regressed. A bounded
binary search and new vectors caught all 40 on rerun. The first target
campaign left three survivors. A one-byte arena and a maximum native ID
exposed two. The last edit is equivalent because the published table
always needs a final count. Replaying a short output may overwrite
scratch but cannot publish it.

[inferred] Compact typed loans avoid reconstructing state between
individual operations. A batch still reconstructs its initial tables.
Measure the costs of the native-to-K handoff, retaining an append-only
artifact store and reusing maps with a real queue. The catalog can
move many rows on a reverse-ordered batch. Admission already produces
key order. Keep the flat views at the native boundary until the device
reader, real context callbacks and payload lifetimes can be tested.
No independently reviewed language changes are proposed.

[observed] The pre-registry queue check passed 19 differential cases plus four
counter configurations, 1,438 fixed vectors, 285 replay tests, six
composition tests and seven reproductions. The 24 entry points all
rejected each negative control. Each generated stream reached a million
comparisons, eight million total. The latest [report](REPORT.md) records
the remaining native gates and the separate repository check.

## Registry and flight ownership

The shared loan can unify serial and pool checks across owners. A mutable
slice supplies the snapshot to gv_queue_advance. Typed arenas live for
the call. Rejecting a stale echo or a short reply loan cannot partly
publish a completion. Explicit tests use inconsistent typed tables since
the wire form constructs a consistent encoder, flight and readback range
and would miss a removed cross-check. The frame trial uses borrows for
directory identity through the last chunk and separate staged tables for
publication. It exercises actual shared helpers, with no Rust substitute
for their decisions. A complete reader still needs the device data and
a completed command loan. This code adds per-call reconstruction and
lookup work. No integrated cost or performance win is established.

## Candidate recovery

Compare recover_device with unsorted view input including 0 and u32::MAX.
The oracle lends different chain identities to the initial and recovered
surface stand-ins. K visits the smallest remaining key, stops on the same
failed view, observes candidate loss and commits only after all views
succeed. This selection and keyed insertion are quadratic in surface
count. The oracle checks identity and order, with no evidence yet for a
large-window workload. The timeout test distinguishes eligibility to
release from delivery of faults. A successful callback post still needs
a host to execute it. The staged loader and actual window owner remain
outside this experiment.

## Typed host registry

The register_manifest oracle uses the real manifest decoder for generated
sealed records. It exercises the pinned host and registration method
bodies with module creation and destruction doubles. Pin and census
checks run independently in the bundle oracle. The new graph starts from
the verified packed bytes and previously interned keys. K retains stage
ordinals, original words and the immutable reflection byte ranges before
making new rows visible. A late create failure publishes only the same
generation's earlier live prefix. The trial materializes receipts for differential
testing. Recovery across a real device replacement would instead retain
the byte backing and recreate the native modules. No live validation
callback or native destroy order under abandonment has been demonstrated.


## Evidence after the shared registry update

The lane now imports all 19 requested modules for lib.rs, six for
generation.rs and three for host.rs. The ten production queue bodies
each occur once in the diagnostic native and Wasm assembly. The lead
still needs to resolve the manifest and import paths listed in NOTES.md.
Internal table tests are additional ownership checks. They do not
establish adapter coverage for whole files. The original prefix
benchmark still describes only that workload. A per-generation arena
that survives polls could avoid rebuilding these temporary tables.
Measure it alongside the integrated Rust queue on the same driver.
Keep the Rust implementation until correctness and workload parity
are demonstrated there.
