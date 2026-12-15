# Game session port study

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Interop, Verification  
**Author:** Codex  
**Date:** 2026-12-15

Part of [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
See [LLP 0041, parallel handoff](../../../../llp/0041-before-parallel-ports.research.md#parallel-handoff)
and [the game study](../../../../llp/0040.001-game-workspace.research.md#scope-and-method).
The brief excludes other agents, reviewers and remote work. Astra 6.3, Fable
and Neon seats remain open. All assessments here are the author's.

## Timing rule

Clock workload, 500,000 readings of a 60 Hz cap-four clock per sample with
regular intervals, jitter, stalls and backwards timestamps. Accumulate ticks
and exact phase bits. Compare shipping optimized Rust, an equivalent bounded
division implementation in optimized Rust and K through its public ABI.
Two warmups, 15 measured rotations including a repeated Rust control. Report
paired median changes and the range from third to thirteenth ordered changes.
Measure owner sizes and heap demand. Use these samples only as baselines.
An integrated performance comparison and repeatable wins over both Rust arms
are required before adoption. A tie leaves the question open.

## Clock

[observed] Clock credits use scaled nanoseconds as in Exact3. Subtracting
whole ticks by division keeps the cap and the remainder even for long stalls.
The maximum result fits far below u64::MAX, reserved for the injected overflow.
The adapter maps the debug seed and turns that result into the expected panic.
The clock's private record owns all mutable credit and sampling flags.
The host supplies timestamps and converts durations. No new language syntax
proposed. Private record parameters still require a source join, since
[record imports](../../../../llp/0040.001.000-native-record-imports.rfc.md)
only cover public integer fields and scalar or slice calls.

[observed] The [raw pairs](oracle/bench.csv) from `./check.sh bench` put the
K clock at +63.6% versus stock (+28.1% to +120.6%) and +82.1% versus division
(+66.6% to +426.3%). The Rust repeat differed by −1.7% (−18.9% to +0.1%).
The two Rust clocks occupy 40 bytes each. The generated clock is 32 bytes,
excluding the adapter's Rust seed. The timed paths allocate no heap storage.
This shared-machine run has large outliers. No adoption claim.

[inferred] Returning the phase and tick count in one call could eliminate an
ABI crossing. Recheck the saturation path in any such comparison. The division
comparator exercises ordinary readings only. It does not model the debug faults.

[observed] The first integration replaced clock.rs, retaining its two internal
tests. Both suites passed, 261 session cases and 37 hosted cases. 4,431
observations from nine public clock tests and a boundary driver matched on
native, forced sanitizer, Pilot and Wasm. Eleven targeted edits were rejected.
The remaining session bodies still ran in Rust during that run.

## Contact sampling and target size

[observed] The Rust samples in tests/admit.rs give a contact script.
The harness extracts that constructor and script and runs the original private
held.rs with original contact extraction. Additional i32 extremes exercise
the carry bit in the sum of squares. K decides the replacement range and
the paired take, including tie and no-anchor cases. Rust still lends the
opaque event vector owned by Sim, packs observations and applies the
returned splice. The adapter uses 256 stack bytes for up to 16 events and
a temporary projection above that. This is an outstanding memory cost.
The Rust allocation check covers only the warm pointer case.

[observed] lib.lsrk includes a local equivalent of core View::size_pixels
because the frozen core snapshot lacks it. It performs two binary32
operations and a saturating cast. The 168 size vectors include half pixels,
nonfinite inputs, invalid scale and either side of the target limit.
The private contact replay adds 60 calls. Seven more mutations were rejected.

[inferred] Compare the warm hold and take cycle on one contact and the
public pixels call on jittered widths, 100,000 calls each, using the
same rotation and paired range as the clock. Keep projection and splice
inside the measurement. A slice of typed core events would remove the
projection if the element layout could carry an owned tagged payload.

[observed] [Contact and size pairs](oracle/moves.csv) put projected contact
cycles at +77.5% (+76.9 to +95.1%) against shipping Rust. Rust control
−0.1% (−0.8 to +0.3%). Each arm retained capacity for two 72-byte events.
The K size call took 93.3% less time (93.3 to 94.1% less), Rust control
−0.2% (−6.0 to +0.3%). This compares a packed direct result with a stock
method constructing a View and full errors. The latter is a shipping
comparison only, with different error costs. Neither result warrants adoption.
All 298 adapter cases passed including the warmed allocation guard.

## Settings

[observed] 100 additional inputs cover overwrite and insertion, KeyD and
ArrowRight bindings from the Rust tests, malformed and truncated bytes,
duplicate buses, invalid UTF-8 and out-of-range levels. 13 mutations were
rejected. K validates the envelope before asking the input provider to parse
its binding span. It uses the unmodified core snapshot's gd_utf8 predicate.
Volume output is unpublished scratch until success. K requires 16 bytes per
volume slot plus 18 fixed and 10 per encoded volume plus binding bytes.
The Rust adapter also materializes Volume objects and parses the binding
text. The game/input snapshot has partial binding and parser rows pending
audit repairs. Device installation and restoration still need the live hub.
[inferred] A two-stage reader avoids error reordering. It costs an extra
crossing. Keep this comparison open for integrated measurement.

## Delivery and publication readers

[observed] The private Rust queue methods provide seven scenarios with
multiple entries per delivery, retention boundaries, foreign readers and
acknowledgement. Nine counter snapshots exercise reset, independent
decreases and crossing 2^32. The counter harness substitutes observations
for Looks and Names and includes the reference Work implementation.
The driver supplies Rc identity equality. K decides ownership refusal,
loss, prefix retention and where to start reading. Actual Rc identities,
entries, confirmed cues and checkpoint storage still belong to Rust.
The new K work record is seven u64 fields, matching the 56-byte debug
counter payload. Reader selection allocates no additional buffers.
The queue comparison excludes core emission and integrated timings remain open.

## Stepping and live time

[observed] The harness extracts both Rust step loops unchanged into a driver
whose effects count calls and can refuse. The K request loop distinguishes
staging, tape, arrival, zero turns, untimed and timed work, per-step history,
withdrawal and nudge. 152 additional input rows and a split-sampling test
bring the differential run to 513 passes. The host performs each requested
effect, supplies its result and keeps ownership of the game and wall clock.
The timed effects are available on the native Session specialization only.
One scalar request per effect requires no queue allocation. Measure the cost
of repeated crossings in the integrated driver before considering adoption.

## Devices and wheel travel

[observed] Held validation records the offending element and refusal, including
priority of a missing join over invalid axis data. The adapter projects
16 bytes per held item and leaves Hub and binding digest work with Rust.
Original Rust check, same, pad, units, host_pad, checked and Sum bodies run
against the provider types or a host that records pad sends and refusal ids.
Vertical axis tests include raw NaN payloads. For wheel displacement K keeps
a binary64 expansion in a borrowed vector with the high term last. It uses
the local software remainder from the shared workaround, a split product,
and a second unpublished expansion for digital steps. A sum needs its live
terms plus up to two spare doubles. A step reserves the live length plus
three doubles even for no movement. Source bucketing and callback lifetimes
remain in Rust. This adapter may allocate more than scalar-high Rust.

[observed] Initial replay failed test_gs_units_376 on all arms (548/549).
A negative sample just smaller in magnitude than half a grid unit rounds
to an apparent tie after subtracting floor. Compare with the truncation
residue on the away-from-zero path. Replaying then gave 587/587. A mutant
survived (31/31 passed) without an exact full line. Added both signs of
that case. No expected outputs were edited by hand.
Final device replay passed 589 checks and refused both exact-line mutants.

## View, renderer and world decisions

[observed] The development overlay passed all 298 cases after adding
clipped depth rasterization, sparse removal plans, encoding and upload
gates, generation checks, trailer lengths, native refusal composition,
history and value checks, tape and action policy and the development
seed selector. These are selected operations. Renderer, Sim, lifetime
objects, callback dispatch, panic isolation and owned handles still run
in Rust. The publication and input comparison borrows two byte slices.
The paint plane remains eight bytes per pixel. The dirty repair plan is
16 bytes and works in constant time even when the last entry fills
the hole and the last view moves at the same time.

[observed] The decisions harness extracts private Rust functions, expressions
and the painting loop. Stand-ins expose renderer writing, mock history,
a single retained lifetime, pending work and selected faults. For the
splitter the content provider accepts any already split table. For
reconciliation a skipped event returns zero. The view fixture runs the
actual dirty index update and derives the changed positions. Real integration
still uses the unmodified reference types. The first harness build failed
with E0433 (cannot find core in the crate root). Reexporting the pinned
core dependency at the original path fixed it.

## Examples

[observed] The example adapter called K to update a level, accumulate eligible
time, process AppKit key codes and advance the actor. The stock elapsed script
with its original save, replay, asserts and core returned splits of 781 and
10 ms in the overlay. The private harness extracts the tick body and actor
update. The host still owns AppKit lifetimes, World, playback and typed
messages. Projecting each message costs 16 bytes plus 8 bytes reserved for
a possible split. A first K build rejected elif with 'use an explicit return,
binding or assignment'. The message tags are disjoint, so independent ifs
also preserve the order.
