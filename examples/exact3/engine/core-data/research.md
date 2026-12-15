# Core data experiment under LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[confirmed] The lane brief limits the experiment to the crate directory,
excludes independent review, and keeps production Rust in place. Astra 6.3,
Fable and Neon seats remain open.

## Timing rule

[inferred] Measure live poll rescheduling on one retained entry over 200,000
clocks with missed beats. Compare release K via the generated binding to
shipping release Rust with the same entry reads and writes. Warm once and
rotate three runs for 15 rounds including a Rust repeat as noise control.
Require equal checksums. Report median paired time ratio and middle half,
plus min and max. Count storage separately from build artifacts. No adoption
from these measurements. Full turn and additional workloads remain necessary.

## Poll clock

[observed] 33 vectors through Samples.reschedule_live include all nine
embedded cases. The first 32 let a change from <= to < through. The extra
first-beat cutoff (10,10,20) killed it. Lean approved 7/7 sites. See
oracle/bench.csv. Paired K/Rust median 1.383, middle half 1.261–1.634,
range 0.911–1.722. Rust repeat median 1.033, range 0.868–1.369.
Each arm retains the same 72-byte Rust entry outside the loop. The K
clock is scalar with certified no allocation. Stack and process peaks
were not measured. [inferred] Keep Rust. Test batching separately.
No language change proposed for this calculation.

## Hosted state

[observed] oracle/state.txt includes both refresh sizes, both seed modes,
the release batch, nine tree updates and eight member settlements. The
initial result was 47/48. The oracle reports eight cancellations. A first
repair counted those correctly but lost the repeated releases in the total.
Now 48/48 pass including a refused allocation. Seeded edits to tie order,
refresh, cancellation, visit count and phase all fail. Deadline storage
is two 16-byte nodes per row before capacity rounding. A CdMember row
has a u64 value handle and metadata. The eager path adds one u64 per
member. Each native arena includes 1024 inline bytes. These sizes exclude
referents. The clock baseline does not measure a complete turn.

[inferred] Keep state in hosted arenas. Keep immutable Rust test cases and
collect observations from temporary instrumented copies in scratch. The
separate integration run must restore all originals. The K experiment uses
opaque numeric value handles for members. It has no authority to dereference
a Rust pointer. No language extension is needed for tree propagation.
