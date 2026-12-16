# Core data experiment under LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-16

[confirmed] The lane brief limits the experiment to the crate directory,
excludes independent review, and keeps production Rust in place. Astra 6.3,
Fable and Neon seats remain open.

The sections through Snapshots and cache bytes are a chronological
record of experiments. They include superseded interfaces, failures and
intermediate counts. For the current results see Shared boot data
at the end of this file. Earlier tables are historical.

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

## Paired release measurements before the second audit

[observed] On the shared arm64 macOS host, run ./check.sh bench then
python3 -B oracle/ratios.py "$CARGO_TARGET_DIR/core-data-oracle".
Times in the CSV files are nanoseconds.
The first poll run is archived in clock-first.csv. The historical table below uses
bench.csv and tree.csv at 9bfa24c20. Each interval resamples the observed paired
ratios with replacement 10,000 times, seed 42, using the 2.5th and
97.5th percentiles of the median. These describe these runs only.
Other compilation was active. No randomization across machines or
accounting for serial correlation.

| Workload | Pairs | K / shipping Rust | K / layout-matched Rust | Rust repeat / first |
|---|---:|---:|---:|---:|
| 200,000 live clocks | 15 | 1.698 [1.665, 1.707] | Same scalar update | 1.000 [0.999, 1.001] |
| 100,000 tree updates at 64 leaves | 16 | 1.498 [1.356, 1.602] | 2.233 [2.103, 2.380] | 1.002 [0.932, 1.130] |
| 100,000 tree updates at 4,096 leaves | 16 | 1.341 [1.324, 1.361] | 1.847 [1.811, 1.952] | 0.944 [0.886, 1.016] |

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
the port's coverage tables. The earlier comparison with the local merge (superseded by the second audit) found that all 178 vendored K files matched their upstream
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

## Update 2 (superseded by the independent audit)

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

## Update 3 and independent audit

[observed] The external Linux audit of 57ddbe47c reproduced the
previous counts and refuted the integration claim. The dependent
called only cd_failure_new. Seven rows had relied on separate public
examples and private traces. All 14 source rows are now partial at
rung 2. The three test files remain replayed there. There is no rung
3 or 4 credit. See [the response](AUDIT-RESPONSE.md) for all 16 findings.

[observed] I reproduced eleven disagreements before changing the code.
The Rust inputs and answers were committed first in 5bb3afe0e. The
repaired overlay agreed on all 23 observations, including real objects
on both sides of the 16 MiB boundary. The cap belongs to validation.
Projection still accepts the larger object. A leading plus in a
four-byte Unicode escape is accepted by the original radix parser.
The poll marker needs a separate presence bit. A reserved infinity
silently treated a present, invalid marker as absent.

[observed] The new host adapter passes type and field tables to K.
The string choices, missing list element and choice of delivery limit
are resolved there. Plan table construction and the numeric, boolean
and optional defaults remain Rust. For the viewport, const constructors
must remain callable from a Rust constant initializer. A native ABI
call cannot be evaluated there. I retained both Rust constructors and
compared K's runtime equivalents in a separate probe. Rust still owns
the terminal and viewport schemas, live downcasts, editable Entry vector,
nonlocal root enumeration and the original lifetime of borrowed Values.
The partial overlay has a 32-bit length and index boundary. Conversions
on oversized inputs can still panic.

[observed] An initial generated projection comparison failed on input
13. An in-memory Rust page containing infinity could be collected, but
the byte decoder refused it. The reference for the wire operation now
decodes the identical input first. In-memory finiteness and argument
refusals are checked separately. This distinction matters for interpreting
the evidence. Wire-level agreement does not demonstrate equivalence
for every possible borrowed in-memory page.

[observed] The raw kmutate run used seed 17 and up to 12 faults per
file across 28 implementations. The declarations file had none.
The run sampled the local implementations while tests were being added,
using the original snapshots for unchanged files and repaired snapshots
for changed code. Of 336 edits, 305 were initially refused and 31
survived. No timeout was reported. A raw refusal can include a build
failure or CPU limit. Replaying every matching token position against
the final vendored code and tests produced 23 failing tests and 13
survivors with separate equivalence arguments. This supplements the
earlier 1,106-fault sample in the parent of f67032954. Neither sampling
campaign establishes exhaustive mutation detection.

[observed] The four 64 MiB output buffers are gone. Host projection,
validation and poll events request 256 bytes initially. K reports
CE_SPACE separately from failure. Only that status causes a retry with
twice the previous space. Poll words are unchanged across the retry.
This lowers initial buffer space for small samples, but the adapter
can repeat a parse on each growth step. No integrated end-to-end
memory or throughput conclusion follows from the buffer size.

[observed] Two preliminary archive runs stopped with Cargo's
`package ID specification exact-core-data did not match any packages`
in the added charge-table probe. It was running outside the temporary
Exact3 workspace. The corrected command passed the reference clone
test in that workspace. No compiler or reference source was changed.

## Historical Update 3 run

[observed] The final check ran from a git archive of only this crate at
797e579e9 on macOS arm64. All 326 files retained their hashes and
modification times. Both joined libraries matched the standalone
build with RUST_TREE and lane identifiers unset. The Rust workspace
copy matched all 17 reference sources after the run. The compiler,
owner, joined source and appended vector hashes matched evidence.json.
All 178 K dependencies and the libm license matched the merged copies.

Lean approved 2,529 sites with 1,452 residual in the joined library
and 40 with 31 residual in the owner. These counts overlap. The
session test exercised and destroyed two independent slots. All 318
K tests passed on optimized native, ASan/UBSan and Pilot, including
two dependency tests. All 117 portable Wasm tests passed. All 66
hand-seeded faults caused test failures. Unicode whitespace matched
Rust on 1,112,064 scalars. Floor matched libm and native math on
8,206 cases with zero maximum ULP. NaNs compare by class and other
results by bits, including the sign of zero.

The differential run matched Rust on 18 operations at one million
generated inputs each, including refusals. Several operations use
the same input stream. Both builds matched all 23 audit observations.
The original core-data and core-fetch suites passed 10 and 32 tests
and reached 19 and one distinct bindings respectively. Public
examples reached 30, private probes 23 and diagnostic binding controls
10. These groups overlap. All 71 distinct forced entry skips failed
a case or probe. The only dependent call was cd_failure_new.
The offline repository gate passed all 22 budget tests, issue
formatting and the reference check. The final diff passed whitespace
checks. Linux with the new pin and hosted Wasm remain unverified.

## Second audit and Updates 4 and 5

[observed] The second audit's four wrong answers all reproduced in K
before the fixes. The wrong cases have small distinguishing inputs.
An unrecognized poll field invokes zero and then needs conformance
even for an empty list nested inside a record. A synthesized missing
surface field takes a different path. Repeated interpreted fields all
receive the same value, so their positive limits intersect. A String
enum can expose window field names while remaining ineligible for
record projection. The check now compares the 15 additional Rust
observations independently of the earlier 23. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the mapping.

[observed] Each binding used by a control also appears on a path through
the installed Rust callers. In a separate scratch experiment, I replaced
finite and within_steps with the original Rust answer in three ways
each. Skipping K lost the corresponding path trace. Calling K and
discarding a successful value let a corrupted result pass the test.
Ignoring a returned error let a skipped entry pass the test. Each of
these is a failing condition for the integration runner. Hashes of the
installed source before adding any probes also catch edits to rarely
exercised branches. Do not count control-only calls as adapter coverage.

[observed] Shared files were refreshed against the local integration
merge 513a16a27. Snapshot 006 fixed the 20 lowercase and 21 uppercase
differences observed with the old exported tables on Rust 1.100.1.
Core data itself uses whitespace, decimal parsing and hex escapes.
The entire exported casing surface remains covered by the platform
probe. The old leading-plus workaround is gone. The stack-limited
Wasm store test now borrows a local arena populated by fill. The
large input and the assertion are unchanged.

### Complexity and memory

[derived] The old duplicate-key scan made 199,990,000 pair comparisons
on a valid 20,000-field object. The parser now keeps the preorder
tree intact, fills a reusable u32 arena with the immediate children's
key offsets, heap sorts by decoded scalar sequence and checks adjacent
pairs. This takes O(n log n) key comparisons per object. A comparison
still reads the common prefix. The cost is sensitive to long keys.
The 64-key test checks a comparison budget and escaped duplicates.
The large paired comparison separately rejects a final escaped alias
of the first key.

[derived] Each CdJson node has six u32 fields and one u64 field.
At 20,000 scalar children the tree contains 640,032 bytes of record
payload including the root. The added offsets cost 80,000 bytes.
The analogous 2,000-key case uses 64,032 and 8,000 bytes. These are
logical sizes, excluding the input, spare capacity, allocator overhead,
stack and parser temporaries. No Rust heap parity or peak RSS claim.

### Language and integration

[observed] The new local arena loan removes the need for the large
fixed test array. A counted table plus explicit optional descriptors
makes it easy to conflate missing schema and absent input. Separate
flags now preserve their distinct behavior. Using u64 at the page
scalar boundary also avoids sacrificing a valid native index to the
u32 sentinel. The Plan decoder, retained arena handles and generated
slice lengths still use bounded indices. A native port needs a common
representation for those indices or bounded transfers with a separate
native identity. See the existing target-sized integer RFC and the
[arena budget experiment](arena-budget.rfc.md). No new language
change is proposed in this repair. The lane forbids reviewer calls,
so the independent design seats remain open.

[proposed] Profile the entire subsystem before another adoption
attempt. For object keys compare the heap with a collision-safe table
of decoded keys, measuring prefix-heavy and duplicate workloads as
well as numeric suffixes. Measure the table's extra storage. For the
deadline owner, combine the root reads with the update and compare
calls with the same return contract in Rust. Keep the current Rust
paths until the open ownership boundaries and aggregate cost can be
tested together.

## Verified Update 6 run

[observed] The compiler changed during the Update 5 check. Its
record was superseded before publication. The new check ran on
macOS arm64 with compiler 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039,
Rust fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1.
The clean archive used da221790e. Its crate and base snapshots are
identical to the corresponding files in the compiler merge 05483ec4d.
All 178 vendored K files matched the merged sources. The isolated
crate-only build required no Rust checkout or lane identifiers. Both
joined source hashes matched. All 17 restored Rust sources matched the
reference and each path appeared once in the port coverage tables.

- Lean approved 2,606 sites with 1,495 residual in the joined library,
  and 41 with 30 residual in the owner. These counts overlap. Two
  independent owner slots ran and were destroyed.
- All 336 tests passed on optimized native, ASan/UBSan and Pilot.
  Two come from dependencies. The 117-test portable Wasm prefix
  and the full 336-test Wasm replay passed. All 74 permanent mutations
  caused test failures.
- The separate seed 29 sweep under Update 5 sampled all 29 files,
  including one with declarations only. Of 224 edits, 208 failed
  initially and 16 survived. Replaying the 16 under both pins produced
  12 failed tests and four equivalent edits. The fifth equivalence
  in mutation-survivors.tsv is the independent NM11. The earlier
  seed 17 campaign remains in revision 9bfa24c20.
- All 1,112,064 whitespace checks, 2,224,128 casing checks and
  8,206 libm floor cases matched. Native floor had zero differences.
  NaNs compare by class. Signed zero compares by bits.
- The original and overlaid builds matched all 38 audit observations.
  Each of 18 operations matched on one million generated inputs,
  including refusals. Operations share some input streams. The
  unchanged core-data and core-fetch suites passed 10 and 32 tests.
  The dependent reached only cd_failure_new. The new adapter probes
  reached 13 distinct bindings. All 71 forced skips and nine changes
  to successful answers were detected. No rung 3 claim follows.

[observed] The table reports the median of paired K/Rust ratios
and bootstrap 95% intervals with the same 10,000 resamples as the
earlier experiment. Run python3 -B oracle/ratios.py for the summaries,
including the repeat controls. The raw pairs are in oracle/bench.csv,
oracle/tree.csv and differential.wide_objects in evidence.json.
The parser comparison uses the original shipping parser directly
on identical bytes. Timing excludes construction of the input.

| Workload | Pairs | K / shipping Rust | K / layout-matched Rust |
|---|---:|---:|---:|
| 200,000 live clocks | 15 | 1.743 [1.704, 2.132] | Same state |
| 100,000 updates at 64 leaves | 16 | 1.434 [1.274, 1.591] | 2.145 [1.835, 2.451] |
| 100,000 updates at 4,096 leaves | 16 | 1.352 [1.186, 1.412] | 1.838 [1.790, 2.082] |
| 2,000 JSON keys | 9 | 3.286 [2.631, 4.209] | Same parser contract |
| 20,000 JSON keys | 9 | 4.308 [3.950, 4.742] | Same parser contract |

[observed] The parser's separate medians were 0.896 ms K and
0.259 ms Rust at 2,000 keys, then 12.758 ms K and 3.137 ms Rust at
20,000. The old K code took 2.286 seconds in one local observation.
The clock entry remains 72 bytes on both sides. Retained bytes for
K, shipping and matched Rust were 6,416 / 3,088 / 2,064 at 64 leaves
and 135,440 / 196,624 / 131,088 at 4,096. The host was shared.
No workload establishes parity. Keep shipping Rust.

[observed] Update 6 permits shared numeric records, internal arena
loans and compile-time function parameters. The K machines already
retain typed rows. Installing those rows into the live Book still
requires the common transaction and borrowed Rust payloads. Stored,
runtime-selected callbacks are outside the new function parameter
subset. Executable owner code remains in its entry module. The
remaining partial boundaries and 32-bit slice limits still apply.

## Third audit and retained terminal samples

[observed] Compiler Update 7 at 3214567e49a7c269f30b969994aa3e2fde1541a2
supersedes the preceding run. I merged the integration revision e8e8008207
and ran from a fresh archive of ab6be32169. The Rust reference remains
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The lane is experimental under
[LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md#how-the-work-is-organized).
The owner borrows only for the duration of one operation, consistent with
[LLP 0011.000 §4.1](../../../../llp/0011.000-laser-v2-core-spec.spec.md#41-three-level-privilege-lattice-osvald-llp-0013000).
The old claims on sample ownership, measurements and snapshot identity
above are historical.

[observed] The third auditor found no new divergent output. I reproduced
the two dependency assertions, refreshed the published bytes, verified
the full checkout against the peers and built the standalone archive
with no reference tree. Seven base files match 007. The other 172 K
files match their upstream copies. See [the response](AUDIT-RESPONSE.md)
for the separate SDK issue and A–H. Test reports on this compiler include
each entry's path and status. A native timeout, a missing entry or a
compiler error cannot count as a failed assertion in the permanent gate.

[observed] A terminal slot now owns two arenas. One holds sorted u64 IDs.
The other holds UTF-8 fields separated by lengths, keeping both counters
as u64 until projection. K compares all fields, reserves before overwriting,
rolls the logical length back on refusal and truncates on shrink. An
independent raw byte caller could originally install malformed text.
The new test first saw Ok(1) where refusal is Ok(2). Each field now goes
through the existing Core evaluator decoder. Tests also cover duplicate
and descending IDs, short outputs with unchanged canaries, changing only
a field boundary, embedded NUL, a high counter and an empty sample.

[inferred] Using the same owner interface makes ownership visible,
but its fixed allocation charges every deadline session for the extra
arenas. An independent owner type could avoid this tax. The Rust API
still returns a borrowed row slice and can accept a stored, caller-selected
Project. K can dispatch its built-in projector. A private function
parameter with a concrete target cannot store or call an arbitrary
Rust function pointer later. Rust therefore retains the pointer and a
stable materialized view. The K owner interface only accepts slices
through i32::MAX, so it bounds the combined bytes at the same value.
An exhausted arena still has no matching error return in Book. Keep
the source rows partial. No new syntax is proposed for this experiment.

### Measurement design

[observed] The release terminal test pairs 20,000 replacements per
round, alternating changes and repeats. It warms all three arms once,
rotates their order for 16 rounds, checks the old counter checksum and
checks the final sample. The shipping arm calls the original Book method.
The direct arm compares and moves the same Rust Sample. The K arm uses
the installed storage adapter with instrumentation disabled. Each gets
the same owned input, including cloning cost. This measures replacement
at that boundary. It excludes lowering, rendering and an entire Core turn.
A direct comparison using K's packed byte layout remains open.

[observed] The retained K header takes 72 bytes including a 32-byte
Session handle. The single-slot layout takes another 6,512 bytes.
The example has 22 text bytes in inline storage and no linked rows.
The Rust registry header takes 128 bytes plus the 22 text bytes.
The direct Sample takes 96 bytes plus text. These are layout and live
payload costs. Transient copies, allocator overhead and peak RSS are
unmeasured. The K path reconstructs a previous sample even on equality.
That extra copy and the three binding calls are candidates for a separate
profile. A future test should measure returning the old value into caller
storage only on change and isolating terminal storage from deadline slots.

### Clean run on ab6be32169

[observed] The archive passed ./check.sh all on Darwin arm64 with rustc 1.100.1,
Rust fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and K
3214567e49a7c269f30b969994aa3e2fde1541a2. Both generated source
hashes match the standalone build. The restored Rust files matched
the reference byte for byte. The compiler binary and replay digest
were checked independently against evidence.json.

- Lean approved 2,610 sites with 1,491 residual in the library and
  67 with 48 residual in the owner. These counts overlap. Two owner
  slots passed isolation and destruction checks.
- Pilot, optimized native and sanitized native passed all 339 cases
  including two dependency tests. Portable Wasm passed 117 cases and
  full Wasm passed 339. All 82 permanent edits caused test failures.
- All 18 operations agreed with Rust on one million generated inputs
  apiece. Some reuse streams. Both builds passed 38 fixed observations.
  Unicode checked 1,112,064 whitespace decisions and 2,224,128 mappings.
  All 8,206 floor comparisons passed with zero native differences.
- The partial overlay passed 10 core-data and 32 core-fetch tests.
  All 78 forced early returns and 19 changed successful answers were
  detected. The dependent reached only cd_failure_new. These totals
  do not establish rung 3.

### Paired release comparisons

Ratios are median K time divided by Rust time. Brackets give the
95% bootstrap interval for the paired median. The host was shared.

| Workload | Pairs | K / shipping Rust | K / alternative Rust |
|---|---:|---:|---:|
| 200,000 live clocks | 15 | 1.715 [1.693, 1.755] | Same entry |
| 100,000 updates at 64 leaves | 16 | 1.562 [1.503, 1.737] | Matched layout 2.129 [1.926, 2.367] |
| 100,000 updates at 4,096 leaves | 16 | 1.344 [1.268, 1.546] | Matched layout 1.971 [1.700, 2.167] |
| 2,000 JSON keys | 9 | 3.144 [2.987, 5.469] | Original parser |
| 20,000 JSON keys | 9 | 3.865 [3.454, 4.262] | Original parser |
| 20,000 terminal replacements | 16 | 3.562 [3.536, 3.648] | Direct replacement 3.586 [3.569, 3.681] |

The live clock entry takes 72 bytes. Deadline storage in K, shipping
and matched Rust takes 8,592 / 3,088 / 2,064 bytes for 64 leaves and
137,616 / 196,624 / 131,088 bytes for 4,096. The terminal change adds
2,176 fixed bytes to each one-slot deadline session. The terminal
registry alone uses 6,584 bytes with the inline payload, versus 150
bytes for shipping Rust with the example text. There is no parity
evidence. Keep Rust and profile the integrated subsystem separately.

## Update 7 ownership pass

[observed] The clean pre-change archive at 35407e3dad passed all 339
replays, 117 portable Wasm cases, 82 permanent edits, 18 million generated
comparisons and 38 fixed observations. The Rust overlay passed 10 data
and 32 fetch tests, rejecting 78 skips and 19 changed answers. The
pre-change deadline ratios to shipping Rust were 1.583 [1.493, 1.646]
and 1.366 [1.317, 1.400] at 64 and 4096 leaves. K accounted for 8,592
and 137,616 bytes. The old representation truncated the domain of Due
payloads to 32 bits. Its narrower size makes it a poor parity baseline.

### What changed and what remains

[observed] Five imported fixed-layout records now describe links, issued
identities, destinations, live tickets and member key spans. One K
directory retains the lowering indexes and the issued capabilities.
Plan names may repeat. Signature lookup chooses the first declaration.
Fetch and mutation lookup choose the last. Prepare reserves the live
prefix before installation. A 256-byte version demonstrates that a
rejected expansion leaves the original record readable. The public
adapter still needs the external Turn to issue an identity. A different
session must never be able to issue the same record on its behalf.

[observed] The family map now stores complete UTF-8 keys and IDs in K.
A cloned draft carries surviving bytes into a fresh owner. This limits
dead spellings to a single draft. Work issuance, assignments, ticket
numbering, cancellation sorting and sweep swaps run in K. The integer
table also indexes projection payloads and tracks staged mutations.
The latter uses a count and an assignment bit per mutation, with zero
representing a cancelled count. Logical removal retains a row until
the draft dies. The issuing and sweep probes cover order independent
of declaration order. The clock probe feeds raw bit patterns to all
three floating parameters and compares raw result bits with Rust.

[observed] The kept codec writes and validates the actual image at the
public boundary. The externally editable map remains authoritative.
The Plan string pool passes through once per table conversion. K owns
the first-use offsets. Three sample registries now publish immutable
row slices at the end of lowering. No Rust lookup table or lazy
terminal row cache is needed for those registries. The Rust API still
allows mutation through its own viewport and poll types.

[inferred] The new import and record syntax removes duplicate layouts
inside K. The generated owner interface still encourages converting
records to unlabelled integer arrays. The private named operation is
adequate for a known body. The open Turn, Scope and Project calls
have different lifetime requirements. See the local proposals for
[owner loans](owner-borrows.rfc.md) and [operation loans](operation-borrows.rfc.md).
The lane excludes reviewers and remote commands. The Astra 6.3, Fable
and Neon seats remain open. No substitute review was performed.

### Clean archive and performance

[observed] The clean archive 2ceb179e1d passed ./check.sh all. The isolated
crate built all three release libraries without the Rust checkout.
Pilot, optimized native and ASan/UBSan each passed 344 tests. Wasm
passed 117 portable and 344 full cases. All 82 permanent edits were
detected. The generated probes agreed with original Rust on 21 million
comparisons across 21 operations, with some shared input streams.
Both paths passed the 38 fixed observations. The overlay ran 10
core-data tests and 32 core-fetch tests. It rejected 112 skipped
bindings and 56 altered successful results. These controls apply to
the paths reached in the suite and probes. The only dependent call
was cd_failure_new.

Median paired K time divided by Rust time follows. Brackets give a 95%
bootstrap interval on the median from 10,000 resamples of the pairs.
The direct terminal baseline compares and moves the original Sample.
The other two additional baselines use a Rust tree with wide IDs and a
sorted Rust vector for ticket lookup. The shipping paths use the original
deadline module and Data.target. The clock and parser have a single
Rust reference. Rounds rotate or repeat the arms on a shared machine.

| Work per round | Pairs | K / shipping Rust | K / alternate Rust |
|---|---:|---:|---:|
| Poll, 200,000 beats | 15 | 1.740 [1.633, 1.767] | same baseline |
| Deadlines, 64 leaves | 16 | 1.608 [1.508, 1.678] | 1.958 [1.747, 2.153] |
| Deadlines, 4096 leaves | 16 | 1.535 [1.414, 1.668] | 1.957 [1.804, 2.156] |
| Object, 2000 keys | 9 | 8.484 [3.113, 20.988] | same baseline |
| Object, 20000 keys | 9 | 4.235 [3.827, 7.419] | same baseline |
| Terminal, 20,000 replacements | 16 | 3.462 [3.451, 5.078] | 3.461 [3.433, 3.478] |
| Lookups, 64 tickets | 15 | 1.300 [1.285, 1.317] | 1.767 [1.749, 1.776] |
| Lookups, 4096 tickets | 15 | 2.237 [1.377, 2.294] | 1.913 [1.770, 3.193] |

[observed] Each deadline round sets and reads 100,000 keys. A K node
is now 24 bytes. The memory comparisons in tree.csv include
the slot allocation. Shipping and paired Rust each use 3,088 and
196,624 bytes at 64 and 4096 leaves. K uses 9,616 and 203,152 bytes.
Its four calls per update include the separate timestamp, kind and
full-width ID results. The owner handles are 32 bytes, with 6,512 bytes
of layout for CdBook and 4,336 for CdDirectory. The terminal wrapper
header is 64 bytes including its handle, compared with
128 for Rust and 96 for the direct sample. The test uses 22 text
bytes and no linked rows. Each published row adds one usize. The
clock fixture keeps one 72-byte Rust entry in both arms.

[observed] Each lookup round queries 100,000 live records and changes
the session on every fifth query. All three checksums must match.
K uses 40 bytes for the wrapper plus the directory layout. Each
live row adds 104 bytes in the arena, or 6,656 and 425,984 bytes of
row storage for the two sizes outside the inline buffer. The sorted
Rust vector uses 104 bytes per row. A shipping hash entry has
112 bytes of fields and the observed map capacities were
112 and 7168. Capacity excludes control bytes and allocator
overhead. Member and declaration index records use 16 bytes apiece
plus the member spellings. These figures exclude scratch serialization,
the allocator and peak RSS.

[inferred] Keep Rust. The shipping hash lookup and the sorted baseline
have different locality and insertion costs. This test times reads,
including argument conversion, and excludes building the index and
shifting rows on removal. It cannot predict the cost of a complete
turn. Profile conversion, duplicate probes, row movement, cloning the
family key arena and the multiple owner calls before choosing another
representation. A combined deadline read and a single family draft copy
are candidates for a separate integrated measurement. Full Book timing,
memory high-water marks and adoption remain open.

[observed] Lean approved 2,646 sites with 1,530 residual checks in
the joined library, 70 with 50 residual for CdBook and 136 with 63
residual for CdDirectory. Shared code makes those counts overlap.
Both owners passed creation, isolation and teardown with two slots.
The platform probe checked 1,112,064 whitespace decisions, 2,224,128
case mappings and 8,206 floor inputs with zero native differences.
The isolated archive's generated bindings agree after normalizing
the scratch target path in a generated comment.

[observed] The repository gate timed out at 60.13 and 60.03 seconds.
The separate checks succeeded. The final combined npm run check passed
in 52.96 seconds, including all 22 budget cases, the issue check and
2,288 references with zero errors and zero unchecked.

## Fourth audit, December 15

[observed] The integration head was aa4e82d684. The independent
review found no wrong answers in its 37 edge cases or its million
generated images. It showed that the overlay could ignore a K result
and still pass. In a second local reproduction the two repinned Rust
callers ignored the altered order and both tests passed. That is now
a failure of the gate. See AUDIT-RESPONSE.md for the full controls.

### Kept image names

The previous implementation re-read every preceding name. A valid
sorted image now costs at most one comparison per adjacent pair.
At the first decrease K finishes framing, then heap-orders offsets
in the key column of the caller's index. Extracting equal maxima
rejects a duplicate, including equal strings at different offsets.
Distinct inputs get their key column back from the length prefixes.
This takes O(n log n) comparisons in the disordered case, including
equal-prefix costs within each comparison. It uses the existing five
u32 words per entry and allocates nothing else for duplicate detection.
Rejection need not restore scratch. The caller publishes no entry until
the validation succeeds.

[observed] The new comparison uses EXKP version 1 with eight-byte
unknown names and nine-byte Number values. The two sizes occupy 220,008
and 522,508 bytes. Both implementations reject every input. Rust can
reject the first name against an empty Plan. K validates all framing
before the first Plan lookup. This is a real remaining cost. The test
preallocates 80,000 and 190,000 bytes of row scratch for K. It excludes
Plan conversion, fixture construction and buffer allocation. One timing
pair consists of a K call and the average of 256 Rust calls to resolve
short timings. The order rotates. Each group drops a warmup pair.
The audit's 418 ms and 77 ms are separate observations with different
builds and machine load. They do not supply a paired speedup.

### Correctness and ownership

[observed] Live reservation, member permutation and directory setup
propagate allocation refusal on fallible paths. The quota probe and the
two adapter failure modes leave the ticket table readable. The owner
headers, terminal buffers, snapshots, key cloning and several API paths
that have no error channel still include infallible allocations.
No general out-of-memory result or multi-gigabyte input equivalence
is claimed. Ordinary byte slices use u32 lengths. Generated owner
methods reject slices over i32::MAX. The global image cap is 512 KiB.

[observed] The poll adapter previously always stopped a full sequence.
At the boundary Rust's own arithmetic now supplies the checked panic.
If overflow checks are off, action 3 selects the wrapping increment in K.
The probes check both opposite combinations of debug assertions and
overflow checks. Comparing only a successful timestamp would miss a
change to the stored Value after a panic.

[inferred] Update 7 can lend the index as an editable slice across
the heap calls. This avoids a second buffer or hash collision policy.
The proof still needs checks for recovered offsets. Explicit copying
between public Rust values and K rows remains costly. A borrowed edit
within K cannot supply a reference from an exported owner or invoke
an arbitrary caller's Turn. I reran all ten negative examples in
BLOCKERS.md and the positive private-operation control. The same limits
hold. No new language change is proposed. See the existing target-sized integer RFC and the
[arena budget experiment](arena-budget.rfc.md). The brief excludes reviewers and remote commands,
so Astra 6.3, Fable and Neon seats remain open.


### Release comparisons

[observed] The clean archive 1299733d44 passed ./check.sh all. Pilot, sanitized
native and optimized native each passed 352 tests. Wasm passed
117 portable tests and 352 full tests. All 84 permanent edits
were refused. The original and installed builds matched 38 fixed
observations. The release comparison matched 21 million generated
cases in 21 families with shared inputs. The overlay passed 10
core-data and 32 core-fetch tests. Each of 112 bindings has an early
return and a result or state control. The dependent only exercises
cd_failure_new. Lean approved 2,655 sites in the data library with
1,572 residual checks, 70 with 50 residual in the Book owner and
136 with 63 residual in the directory. The standalone K archive built
without Rust sources or lane variables.

Each interval below is a 95% percentile bootstrap on the median
of paired K/Rust time ratios, 10,000 resamples with seed 42. The
first table shows median times for the nine pairs per image case.

| Entries | Name order | Rust ns | K ns | K / shipping Rust |
|---:|---|---:|---:|---:|
| 4,000 | ascending | 10 | 79,000 | 7900.000 [6429.200, 8782.333] |
| 4,000 | descending | 10 | 992,834 | 110314.889 [67383.400, 181569.444] |
| 9,500 | ascending | 9 | 152,625 | 16958.333 [16930.556, 16981.556] |
| 9,500 | descending | 9 | 1,669,666 | 185518.444 [184717.556, 591240.385] |

The alternate arms use the wide-index Rust deadline tree, direct Rust
Sample replacement and the sorted Rust ticket vector. The shipping
arms use the original deadline module, Book and Data.target. The
clock retains a 72-byte Rust entry. A deadline round uses 100,000
updates and reads. At 64 and 4,096 leaves the two Rust trees occupy
3,088 and 196,624 bytes each. K occupies 9,616 and 203,152 bytes.

| Work per round | Pairs | K / shipping Rust | K / alternate Rust |
|---|---:|---:|---:|
| Poll, 200,000 beats | 15 | 1.641 [1.602, 1.712] | same baseline |
| Deadlines, 64 leaves | 16 | 1.607 [1.527, 1.788] | 2.120 [1.914, 2.360] |
| Deadlines, 4096 leaves | 16 | 1.483 [1.387, 1.582] | 1.805 [1.743, 2.095] |
| Object, 2000 keys | 9 | 3.130 [3.042, 3.300] | same baseline |
| Object, 20000 keys | 9 | 4.019 [1.803, 9.557] | same baseline |
| Terminal, 20,000 replacements | 16 | 3.654 [3.445, 6.069] | 3.683 [3.464, 6.078] |
| Lookups, 64 tickets | 15 | 1.364 [1.287, 1.553] | 2.129 [1.754, 2.808] |
| Lookups, 4096 tickets | 15 | 2.603 [2.320, 3.643] | 2.399 [1.634, 3.633] |

The terminal header occupies 64 bytes with the K handle,
128 for the shipping path and 96 for the direct sample. The fixed
owner layouts cost 6,512 bytes for CdBook and 4,336 for CdDirectory.
The directory wrapper is 40 bytes. A K live row takes 104 bytes,
the sorted vector uses 104 bytes per row and shipping map fields
take 112 bytes per entry. The observed shipping capacities were
112 and 7168. These numbers omit allocator overhead, control
bytes, scratch serialization and peak RSS.

[inferred] Keep Rust. These pairs do not establish parity. Directory
measurements omit construction and removal. Integrated Book timing
still needs callback execution, resource publication, family cloning
and owner traffic in the same turn. Profile those costs separately.
An early Plan lookup during framing could short-circuit unknown names.
Check all valid, duplicate and late-invalid images again after any
such change.

[observed] The repository-wide npm run check reached its 60-second
limit in the reference scan on both attempts (60.12 s and 60.01 s).
The budgets, 22 cap tests and issue format checks passed. Running
python3 -B ref-check separately verified 337 LLP documents and 2,371
references in 66,342 files with zero errors or unchecked references.
The clean crate check itself passed.

## Shared boot data, December 16

[inferred] Measure two workloads with the same validated bytes. First
construct and release a scoped, one-entry retained table and query it
once. Then include the default facts and selected sample and perform
256 lookups and exclusive resize commits on that owner. Rotate release
K, an optimized Rust equivalent and its repeat, and Rust with the
shipping HostFacts and KeptImage. Compare per-round elapsed time,
including allocation and release. Use 15 pairs and a seeded percentile
bootstrap of median K/Rust ratios. Require a reproducible win with the
upper 95% bound below one against both Rust paths for both workloads
and an integrated comparison before adoption. A crossing interval
leaves the result open. Compare logical retained bytes and process
high-water memory separately. The consumer experiment cannot establish
the cost of a whole mounted engine.

### Ownership and syntax

[observed] The new [module](shared/core_data.lsrk) is independent of
the joined implementation. A descriptor holds one generation and
zero-based arena spans. A typed facts copy can change its delivery
metadata, locale, window, activities and surfaces without mutating
the previous version. Surface updates copy the sorted descriptors.
A sealed image owns the resource names, keys, canonical Value bytes
and trimmed validators. Selection checks account, name and key.
Boot refuses foreign generations and unfinished images. A nonzero
environment selects Core's sample. Without a new environment, resize
keeps that handle. An accepted exclusive resize overwrites 34 words.
A speculative resize appends 136 bytes to keep the old loan usable.

[observed] The defaults require 16 text bytes. Each interpreted string
adds eight descriptor bytes and its content when appending at the tail.
A branched update copies prior descriptors as needed. Each retained
surface version costs 16 bytes per live name plus newly saved bytes.
The table fixture holds 52 bytes of account, name, key, value and
validators plus a 40-byte entry. Adding the default facts and a viewport
brings live arena data to 244 bytes before allocator capacity, arena
headers and mounted descriptors. Rejected individual writes rewind
their own suffix. The caller must rewind a larger discarded draft
when it owns that suffix exclusively. Accepted append-only changes
accumulate until the owner releases the arenas. An owner number cannot
prove the caller paired the right arenas with a descriptor.

[observed] Direct imports support nested records. The importer needed
CdDataSpan and the delivery record even where signatures alone used
them. Importing an unused surface type failed the hygiene check.
[The example](shared/core_data_test.lsrk) contains the complete import
list. The Wasm mutation builder initially rejected exported arena
arguments. The synthetic single-file runner now internalizes helpers,
while the unmodified public module is imported and exercised separately.
Named private operations and checked arena indices suffice for these
consumers. The remaining live Rust interfaces still motivate the
existing [owner](owner-borrows.rfc.md) and
[operation](operation-borrows.rfc.md) proposals. This section proposes
no additional language change. The lane excludes independent agents,
reviewers and network commands. Astra 6.3, Fable and Neon remain open.

### Consumer checks

[observed] The Rust executable builds an account-scoped image from
a declared resource with negative zero and padded ETag. It decodes
the bytes through the unmodified crate. The importing K test checks
the exact bytes, trimmed fields and Rust defaults. A second replay
feeds that same fixture through cd_decode_for_account, the new table,
boot and the existing viewport functions. Five importing tests and
one linked replay passed on Pilot, optimized native and sanitized
native. All five importing tests passed on Wasm. The new permanent
set refused 12 edits. Of 40 sampled faults, 34 failed immediately.
The six ambiguous survivors covered 13 token positions. Eleven failed
the added tests. The two stricter minimum lengths at the name and
value prefixes can only affect inputs already refused for a missing
key or empty value. See [the replay](oracle/mutation-replay.tsv).

[observed] Two supplementary scratch checks used unchanged files from
6af607bf61. One imported core-plan/types.lsrk and shared/{state_types,
mounted_state}.lsrk alongside core_data.lsrk. It stored a mounted data
row in an arena indexed by CpState.data, looked up the seed, rejected
one resize, accepted the next and dropped the mounted state. The
other substituted core-engine's vendored kept.lsrk and image.lsrk
in the linked replay. Both passed all three arms. These checks were
local compatibility probes. They neither change the dependent trees
nor count as their unmodified Rust suites.

### Paired costs and limits

[observed] The archived [shared.csv](oracle/shared.csv) contains 15
paired rounds per workload. The first measures 20,000 create, match
and release operations per round. The second measures 500 mounts each
with 256 commits. Both use one generated binding call per owner.
The 95% ranges below use oracle/ratios.py. Ratios above one mean
that K took longer.

| Workload | K / Rust spans | K / Rust public types | Rust spans repeat / first |
| --- | --- | --- | --- |
| Construct and match once | 1.876 [1.847, 2.121] | 2.420 [2.379, 2.603] | 1.002 [0.998, 1.005] |
| Mounted lookup and resize | 10.529 [9.470, 12.146] | 10.948 [9.927, 11.630] | 1.060 [1.007, 1.280] |

[inferred] The measurements do not support adoption. The Rust span
model uses Vec and binary search over a single validated row. The
public-type path constructs the real KeptImage and HostFacts and
looks up the BTreeMap directly. Both Rust paths use a flat sample
copy. Neither calls the Plan-dependent entry_by_key, decodes wire
data or drives a whole Core turn. All paths consume the same key and
observe the sign byte, first sample word, environment and locale.
The Rust compiler can eliminate unobserved copies and hoist repeated
work. Rust also has no external binding call and no generation or
arena budget machinery in this model. The ratios cannot separate those
costs or predict larger tables. A separate integrated profiling pass
should first vary hit rate, key position and all observed viewport
words, then isolate byte comparisons from copying and allocation.
The open Rust ownership and transaction dependencies still prevent
a full integrated timing.
