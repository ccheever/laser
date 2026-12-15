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
