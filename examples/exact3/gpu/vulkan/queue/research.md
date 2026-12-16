# Queue evidence limits

K decides the confirmed completion prefix, inspection stop, retirement count and legacy view releases, fault publication prefix and offscreen target admission. Rust supplies typed driver statuses, table state and serials. The oracle compares the original reap, publish_faults and offscreen_target implementations on these snapshots.

The live GraphicsQueue needs a native Context and integrated command, allocation and presentation owners. Qualification, cancellation and re-creation require a real supported driver. The host manifest path also needs the full manifest decoder and shader registration, which these typed snapshots do not exercise.

The host check is reproducible from the Rust workspace with the command in
README.md. Only the rows with measured K comparisons receive rung 2.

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
1.064 (0.961–1.126). Neither loop allocates per call. Process peak RSS
includes startup and prechecks. Both arms first compare all 26 words.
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
completed work. The compare does not time native waits or allocator costs.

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
