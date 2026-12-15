# Core data experiment under LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[confirmed] The lane brief limits the experiment to the crate directory,
excludes independent review, and keeps production Rust in place. Astra 6.3,
Fable and Neon seats remain open.

The sections through Snapshots and cache bytes are a chronological
record of experiments. They include superseded interfaces, failures and
intermediate counts. For the current conclusions see the release table
and Update 2 below.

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
oracle/clock-first.csv. Paired K/Rust median 1.383, bootstrap 95% 1.261–1.634,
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

## Families, queues and projections

[observed] A five-turn family trace grew the ID table to 3, 4 and 5
entries before shrinking to 1 and 0. Duplicates share the first request.
The 15 send probes vary mode and batch size across 1, 3, 64, 65 and 66.
Queue admits one active and 64 waiting. Parallel admits 64. Newest
retains one refresh writer while publishing superseded calls. Each
accepted trial lands one reply. These traces use one target, app calls
and no HTTP completion. They do not exercise every interleaving of
assignment, follow-up and an immediately refused fetch.

[observed] Binding traces reached cd_derive and cd_cache_project after
adopting the shared Plan reader. The projection adapter now delegates
key charge storage to a K owner, including replacement and ordered copy.
Only the extra oracle probe exercises key charge replacement. A charge
is 16 bytes. A pending send is 64 bytes, each mutation row 48 bytes,
each identity 56 bytes and each occurrence 8 bytes. These are generated
C layout assertions, excluding payloads and arena capacity.

[inferred] Reconciliation's linear lookup is quadratic on all-distinct
keys. Compare a hashed index that still chooses the first prior hole.
A pending work journal should compact after install. Key charges use
binary search and linear insertion. Reconstructing every derive table
per resource is avoidable if one lowered Plan owns all row projections.
The compiler supports the private record and explicit arena forms used
here. Keep shared names and element types in the existing plan records.

## Snapshots and cache bytes

[observed] The five additional viewport tests cover a folded layout
limited to 1, 2 and 3 segments and a changed and unchanged resize.
The selector tests distinguish a matching subscription from another
surface, reject a bad matching schema, and require an object even
without a reader. Terminal record projection is implemented. A later
audit counted terminal_surface.rs as partial because its private
Samples also stores the Project callback and source rows.

[observed] Cache storage compares exact serialized bytes for duplicate
writes. The oracle checks two resource names inserted in reverse order,
repeated writes, identical and changed ETags, removal and two complete
wire images. A CdEntry costs 36 bytes plus its key, value and validators.
Values are retained by span. Stale bytes survive replacement and removal
until the whole arena drops. Equality of wire bytes can diverge from
Rust equality for signed zero. The validator updater takes extracted
fields. Rebuilding an image after decode and projecting the entire fetch
declaration from Plan remain outside this test. No storage adoption.

## Paired release measurements

[observed] On the shared arm64 macOS host, run ./check.sh bench then
python3 -B oracle/ratios.py "$CARGO_TARGET_DIR/core-data-oracle".
Times in the CSV files are nanoseconds.
The first poll run is archived in clock-first.csv. The table below uses
bench.csv and tree.csv. Each interval resamples the observed paired
ratios with replacement 10,000 times, seed 42, using the 2.5th and
97.5th percentiles of the median. These describe these runs only.
Other compilation was active. No randomization across machines or
accounting for serial correlation.

| Workload | Pairs | K / shipping Rust | K / layout-matched Rust | Rust repeat / first |
|---|---:|---:|---:|---:|
| 200,000 live clocks | 15 | 1.726 [1.582, 2.296] | Same scalar update | 0.960 [0.678, 1.000] |
| 100,000 tree updates at 64 leaves | 16 | 1.570 [1.488, 1.601] | 2.098 [2.050, 2.334] | 0.970 [0.900, 1.004] |
| 100,000 tree updates at 4,096 leaves | 16 | 1.387 [1.328, 1.476] | 1.964 [1.832, 2.047] | 0.949 [0.932, 1.075] |

[observed] The tree includes a root read after each change. The
original file is compiled directly from the reference copy. The second
Rust tree uses K's 16-byte key and the same ordering. Both trees and the
K Session see identical inputs. Calls rotate within each round. The
repeat control for trees is the second Rust tree. The K measurement
includes the generated set, first_at and first_kind calls. Initialization
is excluded in every arm. All reported checksums matched.

| Retained bytes | Shipping Rust | Matched Rust | K through Session |
|---|---:|---:|---:|
| 64 leaves | 3,088 | 2,064 | 6,416 |
| 4,096 leaves | 196,624 | 131,088 | 135,440 |

[observed] These totals include handles and requested backing storage.
The K column includes the generated owner layout for a single session
with all four inline arenas plus an exact fill of 2 × rows × 16 bytes.
Neither allocator overhead nor stack and peak process memory is included.
Clock storage is the same 72-byte Rust Entry in both arms.

[inferred] No evidence of parity. Include a batched version in a future
profile to isolate the three boundary crossings. Compare keeping the
full session against allocating just a tree. Time a real integrated
turn with publication and cancellation before any replacement decision.
The Rust comparator has no reason to make three ABI calls and its smaller
layout removes most of the observed storage advantage. These data say
nothing about throughput of a complete engine.

## Review and proposed change

[inferred] See [the local draft on allocation budgets](arena-budget.rfc.md).
The lane cannot modify the compiler or run a panel. No reviewer seat was
filled. Existing shared record work covers integer declarations but no
loan lifetime or user callback interface was assumed.

## Evidence scope

[observed] The local source inventory agrees with all 17 assignment
rows. Counting newline bytes with wc -l gives 6,509 lines, including
379 lines in the three test files. These paths each occur once across
the port's coverage tables. All 178 vendored K files match their upstream
sources byte for byte. Only files in the build manifests participate
in the verification totals. State tests use copied fixtures at their
observable boundaries. A value tag, a measured cursor or the length of
a repeated list does not stand in for execution of the entire VM.
The rerun of the original Rust tests therefore remains essential.

[confirmed] The lane forbids network access except for missing Cargo
dependencies. Running the repository gate without suppressing npm's
default updater caused one automatic GET of npm version metadata.
There was no package install. Use npm_config_offline=true and
npm_config_update_notifier=false for that gate in this lane.

[observed] The offline rerun of the repository gate passed with no
HTTP fetch in the npm log. The owner release run uses a copied generated
binding solely to read its allocation size during benchmarking.

## Update 2

[observed] Merged the local coordinator branch through 95645d51d.
The environment now pins 378c10b8. The earlier mismatch with dc92ac9b
is resolved. The harness reads the revision from the environment,
hashes the executable and records rustc from the reference workspace.
The binary rejects an undeclared call with LSR0102 and passes both
48-byte arena tests on all arms. That closes the original admission
proposal. A separate application quota still bounds ticket staging.

[observed] SILENT-FINDINGS listed two generator matches and zero
actual faults in this lane. Both generate literal needles. The build
checks declaration uniqueness, prefixed calls, literal comparisons,
Slice[i64], floating expressions and fixed-array size. The scan is
a guard against previously observed forms. It cannot prove that every
program fits the Wasm stack. The new declaration tests caught a short
header compared with an eight-byte literal. A one-byte name trapped
with `slice.eq_at(0, len=8) out of bounds (slice len=1)`. Test the
remaining length before comparing. Truncated tokens, malformed field
tables, signed zero and sequence advancement on refused poll values
also have regression checks. A negative period distinguishes a missing
clock clamp. Finite clocks near the precision limit exercise stalls.

[observed] The updated evaluator expression module also references
CE_WORDS and ce_alias. Taking the full file without the evaluator led
to LSR0102. The locale dependency takes the complete ce_rem declaration
verbatim from that file. No replacement stub or forked types. The build
still joins modules because private records and arena parameters cross
the file split. Both libraries also built with RUST_TREE and all lane
identifiers unset. Their joined inputs matched the oracle build.

[observed] Seven files replace their operations through the adapter.
A sweep asks whether it needs root data before the adapter enumerates
bindings. Eagerly requesting roots originally panicked in the release
capacity test. The deadline tree runs in an owner slot. Poll operations
consume current editable fields and return both state and projected bytes.
The value accessor uses a K-selected index into the caller's entries.
Terminal defaults, viewport constructors, reload selection, snapshot
copies and host projector routing run at runtime. Rust retains interface
records, converts values to and from wire bytes, supplies the Book type
tag by downcast and owns external input facts and the live registry.
Tests cover the pinned host. Platform-specific variants remain unmeasured.

[observed] The remaining seven files still need cross-crate ownership
contracts. Book stores sample ranges, seals and ticket state by ID.
Kept request hashing now builds the declaration from names, parameters,
headers, argument values and a typed graph. The sorted image retains
byte offsets, without a public mutable KeptImage map. View collection
uses PlanValues with retained children and explicit release. A landing
still needs references into the same draft. Evaluation accepts tagged
gate, mount, key and argument completions. Parameter lookup forwards
outer reads and send work matches completions by ID. Rust retains the
Scope and VM, lowered graph, mixed transaction and live Core authority.
The frozen record declarations cannot issue or retire the caller's
capabilities. Numeric handles require a common owner. The scratch
experiments do not establish a whole-engine lifetime for them.

[observed] A new store trace initially failed 0/1. Rust compares
Value numbers with floating equality even when they occur under a
record and a list. Exact byte comparison marked a switch from positive
to negative zero dirty and missed repeated NaNs. K now walks the
canonical wire in place, compares tags, lengths and text bytes and
tests scalar numbers as f64. The Rust trace includes both zeros,
NaN, infinity and finite replacements, then checks both published
images. Reverting numeric equality alone fails the seeded check.
This is a trusted encoding from Value. External images still go
through the typed decoder before admission.

## Standalone audit

[observed] The new Plan returns a status code for a projection.
Using a boolean failed with LSR0105. The adapter now distinguishes a
missing view from an invalid one. A separate poll marker restores the
checked Rust sequence overflow panic before attempting conversion.
The release comparison measures the clock only. Size calculations use
wide arithmetic for counts and checked conversions at the Rust boundary.
The harness requires runtime calls for each claimed replacement and
checks the restored source bytes together with each coverage row.

[observed] Replaced local whitespace and floor with the shared base
implementations. Matched Rust on all 1,112,064 Unicode scalar values
and libm 0.2.16 on 8,206 floor inputs. NaNs match by class. All other
results match by bits, including signed zero. The host floor differed
from libm on zero inputs, with a maximum distance of zero ULP.

[observed] The checked sources at 9dea2dc2f were extracted from git
archive on macOS arm64. The runner writes exclusively into its scratch
tree. The crate hashes and modification times before and after matched.
The two library inputs also match the build without RUST_TREE. Linux
x86-64 remains untested here. Rust fa6a2bcc used rustc 1.100.1. Lean
approved 2,480 sites with 1,404 residual in the joined program and
40 with 31 residual for the owner. The counts overlap. The generated
Session created, exercised and destroyed two independent slots. All
303 tests passed on native O3, ASan/UBSan and Pilot, including two
evaluator tests. All 63 hand-seeded changes caused test failures.
All 117 portable Wasm cases passed. Hosted Wasm remains blocked by
LaserArena.

[observed] kmutate sampled 1,106 edits over all 28 local implementation
files. The declarations file had no candidate edit. The initial sample
refused 880 and reported 226 survivors with zero tool timeouts. A
refusal can include a build error or CPU limit. These campaigns ran
while tests were added, so the raw sample records the suite at the time
of each run. The follow-up replay covers all matching columns including
ambiguous repeated tokens. Of 250 positions, 224 failed a K test, one
failed the zero-length Rust binding assertion and 25 have individual
equivalence arguments. Those arguments assume validated input plans.
This sample does not cover all possible edits.

[observed] The unmodified suites passed 10 core-data tests and 32
core-fetch tests. They reached 19 and one distinct bindings respectively.
The dependent reached cd_failure_new only. Extra public examples reached
30 bindings and separate private probes reached 17. The K-backed public
replay reproduced the original vector bytes. All 17 source files in
the temporary Rust copy matched the reference afterwards. The source,
owner and replay digests matched evidence.json. The highest rungs
1 through 4 contain 0, 10, 7 and 0 files. Seven partial sources and
three replayed test files remain at rung 2. Keep shipping Rust.
