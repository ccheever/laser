# Bounded worker study

The first differential uses the stock test Probe and capacities harvested
from start and harness calls. Fourteen cases cover zero, real sizes, a
capacity larger than u32 and the u64 limit. Rust accepts large capacities
without allocating the limit up front. K should grow storage on demand.
The boolean check alone cannot prove delivery or refusal text. See
[evidence](evidence.json). No performance comparison yet.

The scratch observer appends raw input words, return codes, output fields
and the sixteen externally significant state words under the reference
mutex. It records test-only faults separately. The recorded 49 schedules
matched over 135,989 steps in native K. The first 180 steps per worker
(2,706 total) also ran under all three builds. One observer mismatch at
unbounded-seed step 18 exposed a test harness mistake. That seed disables
the full predicate only. Synchronous waits still see physical capacity.
The replay and adapter retain that distinction. This comparison cannot
establish channel ordering, destructor timing or typed payload transfer.

## Widening the comparison

The final observer also records idle waits, settlement results, URL presence,
closed pending deliveries, an AppKit frame during live motion and four
additional tests. A seeded generator varies observation identity, phase,
revision and pressure at five capacities. Other inputs include signed
zeros, the smallest positive subnormal, infinities, NaN, the largest
finite time, a missing window callback and a panic with queued work.
The original test sources remain byte-identical. Capturing a trace changes
scheduling, so the integrated run has no observer.

The extra traces caught a difference at terminal transfer. Rust detaches
all queued calls without reopening reserved completion credit. K originally
released that credit. The observer reported step 104, field 12 on the
capacity-one trace. Only normal dequeue now debits reserved ends.

The short suite alone missed mutations of the reservation mapping, idle
wait, optional receiver, join, wake, settlement and partial reads. The
private checks enumerate these conditions. One later survivor changed
the deferred wake guard from conjunction to disjunction. The final check
covers all eight combinations for drain and individual revision take.
