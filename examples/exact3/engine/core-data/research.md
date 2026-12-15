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

## Pages and integration

[observed] 84 native tests including one dependency test, 49 portable Wasm
cases and 11 rejected edits. The ten app calls compare cursor bytes, staged
next indices, appended status and both budgets. The oversized shared tree
is charged by repeated doubling before the continuation. Projection vectors
retain actual derive bytecode and use list lengths for the repeated numbers.
The singleton cache replays one materialized item. They do not exercise
the plan VM or whole object graph. Page budgets use the vendored evaluator
CeSize and ce_add. lib.lsrk supplies the missing plan finite wire walk and
projection.lsrk the narrow checked-shape derive recognizer. Neither modifies
the frozen plan or core records.

[observed] The scratch overlay ran the original 10 core-data and 32
core-fetch tests. It replaces the deadline tree, poll clock, failure
constructor and selected page, projection and mutation decisions.
Rust still binds and stores the book. This is partial integration only.
The dependency rlib must be compiled in the Rust workspace with its pinned
rustc. The Laser checkout selects a different compiler.

[inferred] Prefer the existing joined module for record calls. The owner
interface takes scalar messages. References into a lazy aggregate require a
separate publishing protocol. No change to record syntax proposed.

## Samples and sweeps

[observed] 102 tests, 65 portable Wasm and 16 rejected edits. The three
dependent families ordered 2, 1, 0. New roots are settled in binding order,
including dependencies whose declaration order is reversed. This test does
not cover every source of a binding. K returns source and argument IDs to
the reload caller. The sample inputs include an unknown terminal field,
a sequence of u64::MAX, a printed multibyte value and four viewport
preference combinations. The field schema is a local stand-in for the
missing typed plan value interface. It carries kinds, UTF-8 names and
string constraints. The target sample record is resolved at the boundary.
A viewport has 34 u32 words. The output buffer belongs to the caller and
a zero length discards it. Terminal projection and field validation need
no heap storage. The host still owns incoming strings and layout facts.

[inferred] Keep ordinary explicit copies until the caller can supply
an immutable native record projection. Insertion sort on edits and the
linear derive lookup may cost more than the Rust maps for large sweeps.
Use the same order cases to compare a direct lookup table before adoption.

## Kept data

[observed] 127 three-arm tests including the evaluator order test and
90 portable cases. Snapshot 002 supplies SHA-256. Two unmodified
request_key_scoped results agree, including account framing. The oracle
supplies the eleven encoded declaration members. Header parsing trims
Unicode White_Space. The image scan returns a five-word index per row.
The byte budget bounds each publication. A caller must still check plan
membership and type conformance before accepting a decoded span. The
decoder is not a substitute for the full KeptImage API. Duplicate checks
are quadratic in the number of rows. No cache throughput claim.

## Type and surface validation

[observed] 145 native tests, 90 Wasm, 22 edits killed. 928 of 1479 Lean
sites approved. Empty Rust field tables first used a one-word sentinel
and gave 144/145. Passing a zero-length loan fixed the mismatch.
The iterative decoder uses snapshot 002 decimal conversion. The local
plan projection stores six u32s per type, two per field and a counted
name pool. Only pass compiler-validated schemas. Untrusted JSON is
checked separately including surrogate pairs and duplicate decoded keys.
String comparisons are linear and the object duplicate scan is quadratic.
The decoder's arena remains live until wire emission finishes.

[observed] Traces from the generated binding record 13 reached scalar
functions in core-data and cd_failure_new in core-fetch. Unreached
replacements are unproven by integration. The generated owner manages
the deadline tree separately. No full Book substitution or adoption.

## Live module samples

[observed] Eight additional module substitutions brought the total to
153, including three snapshots for each accepted module. All 25 edits
were refused. PlanBuilder and Book::due supply the output bytes and
deadlines. The first probe called inherent Data::due and panicked on
None because that method only checks mutations. Explicit Book dispatch
fixed the probe. CdPoll holds two indices and five u64 words. A value
is regenerated on read from an immutable schema. The Rust public
entries vector permits arbitrary mutation of its stored value, which
the regenerated representation cannot expose. This also means short
buffers leave the K sequence unchanged for retry. The measured poll
clock excludes these projection costs.

## Ticket owner

[observed] The original ten releases produced states 3 3 3 3 1 3 3
3 3 1. A mismatched record on a live ticket returned Consumed.
A refused mutation retained sequence 5 until settlement. Generic
owner tests cover separate sessions, staging, abort, retry and drop.
The 48-byte arena experiment passed in Pilot and failed both native
arms. Explicit slot admission fixed the 154/155 result. See the lane
blocker for an independent reproducer. The state machine uses a u32
slot limit and monotone tickets. Each slot has four u64s, two u32s and
a boolean. Refusal rows have three u64s. The prototype retains history
until session drop. Scanning for a flag is linear, with cancellation
order sorted by ticket within a batch. Drain each batch before starting
another if cross-batch cancellation order matters. A production queue
needs separate ordered drains, reclamation and a Turn-provided mapping
from record IDs to the immutable issuing record.

## Shared implementations after local merge a4758abd

[observed] Took the new Plan page fields, value reader, storage and
conformance, and the evaluator changes. Replaced local text compare,
find and hex quad with base snapshot 003. Number and digest stay on
002 as a pair. Their input contract is unchanged. The host parser
retains its own grammar, duplicate rejection and 32-level limit. The
first expanded run gave 177/178 with test_ce_numbers reporting a Pilot
binary operand mismatch. Joining the decimal implementation fixed it.
The harness checks all prefixed calls for a definition. The dependency
sets now include test_ce_order and test_ce_numbers.

[observed] A local trial validating the full kept entry wire with a
manual stack matched the typed-image corpus. Replaced that walk with
plan_value_from_bytes and plan_value_conforms when available. Rebuilding
the plan tables for every kept row is an expensive temporary bridge.
Store one immutable view per plan at integration. The initial type-print
walk failed Lean even after moving its step to a helper. Naming the top
slot before reading it passed. Use checked, immutable projection tables
and explicit sizes for links to host data. Rebuilds still join sources
because record parameters, private fields and arenas cross file boundaries.
