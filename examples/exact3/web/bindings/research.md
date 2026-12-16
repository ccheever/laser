# Web binding experiments

Draft local research for LLP 0042, Language and Interop, 2026-12-15.
Author assessment only. The lane brief disallows independent reviewers,
so the Astra 6.3, Fable and Neon seats remain open.

## Rollback protocol

Primary baseline before measurement is a batch of four rollback calls,
including warm and cold success, missing and duplicate hooks. Compile
both at O3, consume every output byte, drop each result and alternate
order after a warm pair. Use the median of nine paired K/Rust ratios,
the second through eighth ratios for uncertainty and nine Rust/Rust
controls. Report peak process RSS and result capacity separately. The
decision requires the upper ratio below one and integrated evidence on
all primary paths. Shared-host observations can be correlated.

The Rust comparison uses the two original bodies directly. K includes
UTF-8 validation, the safe generated ABI, a private arena and a copy to
an owned result. The comparison includes those costs. Neither process
peak nor result capacity measures transient allocator traffic.

[observed] The first rollback run at commit 72366ba27 had a median paired
ratio of 0.542 with a central range of 0.172 to 2.362. Peak RSS medians
were 2,588,672 K and 2,670,592 Rust bytes. The small batches and large
Rust control spread leave parity unresolved. A private in-place shift
keeps repeated hooks ordered. Moving loop bodies to separate functions
allowed Lean certification. Keep this K syntax and revisit allocation
costs after integration. No language change proposed.

## Cache and scope hooks

[observed] 164 Rust answers including all five membership tests' input
families passed in three builds and 326 Wasm calls. Fourteen mutations
changed the output or status. A host reservation at __heap_base caused
a Wasm bounds failure at the 10,186-byte mutation template after smaller
arena calls. Reserving fresh host pages with memory.grow before the first
K call isolated them. The runtime scripts are committed byte literals.
An arena draft avoids a fixed template size and is dropped on every exit.
The existing rollback benchmark samples the same splicer, with no evidence
of parity for the larger templates. No language change proposed.

## Plan decisions

[observed] Plan reader, entry, types, opcode layout and decode are
unchanged local copies from exact3/plan. Base text 007 is joined in the
same module so that plan_utf8 can prove no_alloc. The shared plan
decoder owns operand widths, truncation and instruction order. There is
no duplicated decoder. For the scalar leaf walk a sentinel bit preserves
the depth of an all-composite stack. Each of 32 instructions can add
at most one value. Three 32-entry u64 arrays hold the saved stack,
locals and pending join result and target, 768 bytes before lowering.
No per-instruction heap allocation is needed. The stop proof keeps
16 eight-byte payloads until success. Equality is on raw bits to
preserve signed zeros. Slot decisions consume handlers, scheduled
writes, delivered values and special slots as separate sets.

[observed] The probe adds child functions to read private Rust results
without changing production bodies. The length fixtures supply actual
compiled rows. The writer fixtures exercise dependency decisions, while
the full document and the deliberately incomplete inventory need the
linked suite. Stop vectors preserve the source map's writer order,
including repeated expanded calls. They do not validate a K parser or
source resolver. The stand-alone compiler and parser groups lack the
CompileSession symbol and source map path used here.

[observed] 1,304 query rows and 164 byte rows ran in the differential
check. Identical query rows share tests. The 279 three-arm tests include
short buffers and invalid inputs. Wasm ran 2,213 calls. A test held a
shared facts view across a mutation and failed Law 1 with LSR1003.
Lending each slice at its use kept ownership visible. No syntax change
is proposed. Performance of the decision paths is unresolved.

## Writer inventory, visits and DOM

[observed] At this checkpoint 244 emitter rows and 1,718 query rows
passed 685 three-arm tests, 3,135 Wasm calls and 32 targeted mutations.
The Rust inputs include the deliberately incomplete writer inventory.
A K scratch byte per slot suffices to deduplicate arbitrary writer
order. The caller's cached set is still a Rust BTreeSet. The worst
case scans the whole slot domain even for one writer. The Rust
implementation may win for sparse plans. The first mutation sweep also
found missing malformed-reference and branch cases. The expanded
suite includes unpublished short output and malformed index tests.
Visit operations borrow frame and route identifiers and return a
depth or an optional pair, so resource quoting stays in its owner.
Base 007 radix owns decimal slot counts. The scope header crosses the
48-node boundary in the oracle. The viewport, shape and route facts
still need integration. These are partial sources and timing of the
new paths is open. No language extension proposed.

## Finite CSS choices and larger DOM templates

[observed] The K parser refused a function-typed parameter (LSR0005).
The printer issues a request index to its caller, default first. The
caller can stop after the first mapper error. After successful mapping
the printer consumes the replies exactly once per attempt. A capacity
retry reuses the immutable replies. This retains the refusal order
without passing closures through the ABI. The CSS and emitted JavaScript
are UTF-8, and zero uses Object.is to distinguish the sign bit. Base
007 number and fields supply the Rust-format decimal spelling. Vectors
include the smallest normal and largest finite binary64. No new language
form is proposed because the index protocol is sufficient for this
bounded callback.

Before timing the larger splicer, use the original dom function on the
four combinations of sheet and scan flags, each with the original row
template, pins and placement from the probe. Consume all bytes. Use
the same nine alternated pairs, Rust controls and uncertainty rule as
rollback. This captures real template sizes, copying and ownership in
the interface. It excludes style callbacks and end-to-end publication.

## Evidence at the expanded boundary

Earlier counts above describe successive checkpoints. Rust 1.100.1
and Laser 335a4d45 produced the [differential](differential.json).
The 244 byte results and 3,251 query rows share identical test bodies.
All 984 tests passed on native O3, native ASan/UBSan and Pilot. Wasm
ran 5,048 calls including short buffers. Lean approved 3,602 sites
and kept 2,059 checks on both targets. The earlier limits run
overlaps the main corpus and adds raw Wasm representation checks,
for 5,062 calls. The K limits file and private suite contain 16 tests.

### Mutation evidence

The [audit response](AUDIT-RESPONSE.md) documents the new exclusions.
The check requires all 29 simulated bypasses, 14 independent faults and
46 other edits to fail. The private Wasm probes run first on unchanged
code. The three formerly accepted mutations also have to fail the
native and Pilot replay suite. The original stage checked the public
Wasm exports without invoking the private boundary tests.

The 14 per-file sweeps seeded 560 edits. The 33 surviving rows resolved
to 36 distinct locations, including repeated operators on one line.
The final recheck refused 24 and matched the 12 documented equivalent
positions exactly. The row suite now distinguishes enclosing-arm and
container-class failures. [Audit details](AUDIT-RESPONSE.md) record
which sweeps were retained and how the current compiler reran every
survivor. Replay and limits at 22cbb8c2f4 include
the last row cases, which arrived during the linked Rust suite.

### Constant and visit evaluators

The input rows identify a root range, slot and derive bodies, and
wire strings by offset. A fixed depth of 64 mirrors the Rust active
set limit. Saving a cursor per frame allows a dependency to finish
before its parent scans the next instruction. A second visit to a
slot holding Unit repeats its evaluation, as in the original sentinel
scheme. Derive entries distinguish an empty cell from a stored Unit.
The mutable arena stores values by offset and lends a view only
during evaluation. Its growth cannot invalidate a saved slice. The
linked adapter reconstructs owned Rust values after success and
retries storage shortages. Each attempt repeats the private computation.

The visit evaluator presents a single synthetic record at the supplied
depth. Other local accesses and unexpected requests refuse. Malformed
raw tables, missing rows, exact string ends, non-boolean results and
limited scratch memory have separate probes. A local tagged request
and a pair of indices work for both scopes. The cost is a wide
signature and repeated plumbing for evaluation scratch. A private
workspace owner could narrow that signature in a future pass. No
syntax or compiler change is required for this experiment.

The K core evaluator and its libm dependencies are the byte-exact
imports listed in [the manifest](oracle/vendor.json). All 29 non-base
copies match b6a8643bd. The seven changed evaluator files include
64-bit instruction positions, operand masks and wire bounds. All
calls here use unedited steps lowered from plan ranges. This exercise
does not establish equivalence for arbitrary external step tables.

### Version input set

Rust inserts each discovered value into a BTreeSet before adding the
router with a lower-bound search. K receives the candidate text in
discovery order and an end offset per string. It checks the spans,
builds a local arena of three-word records and heap-sorts those records.
A private comparator takes the shared base_compare function as a named
operation. The source id breaks ties. The scan emits one id per distinct
value and keeps a distinct zero id for the router, immediately before
a literal nav when one exists. The caller moves each selected String
once. The heap takes linear space and sorting takes O(n log n) comparisons,
including duplicates. Rust can discard duplicates as it discovers them.
Flat input packing and keeping every candidate through the call may
matter more than the comparator on small sets.

This is useful Update 6 syntax for a static target. The stop printer's
captured Rust mapping may update census and fail. A private named K
function cannot take over that closure until the style provider
supplies its effects. No additional syntax change proposed. First
measure the copy and allocation cost separately during integrated
profiling. Keep shipping Rust in place pending that comparison.

### Graph, style, row and stop decisions

The graph selector borrows owner, operation and read tables and
computes graph and control bits. A derive with a gated read has a
different admission rule from an unconditional one. The row proof
walks parent and arm indices and returns a next action. A normalized
key is compared byte for byte, including its length. The passive-list
cache and lexical scope construction remain in Rust. A sparse
plan can make projection cost dominate the decision.

Style classification separates emission policy from literal
admission. A single JSON string must consume the full input apart
from JSON whitespace. The pixel rule scans ASCII whitespace and
rejects percent signs independently. The stop proof asks for the
initializer before each writer in order and stops on refusal. It
cannot certify the symbol edges used by the Rust resolver. Keeping
the two phases separate makes the ordering testable and leaves a
measurable marshaling cost. No language change proposed.

### Stand-ins after the lead merge

The lead accepted WebMembership and WebRowPlanDeps alongside the
frozen WebRowPlan. K builds a normalized dependency string and writes the row descriptor.
The key aliases that string. The host keeps those loans and fast ids across calls. Bindings passes raw ranges
for per-call work until projection supplies generation-scoped handles.
The [focused provider build](frames.json) joins the unchanged
expressions/frames.lsrk with bindings and imports the shared record
declarations. Mode 3 resolves a shifted view of the supplied frame
table. The resulting region ids fed 296 guard and visit-name pairs on
Wasm. Both targets verified 4,123 sites with 2,297 runtime checks.
Scope::at_arm still needs to construct the table and determine
failure bindings for enclosing match arms. The version walk still needs scoped derive lowering and first-use
publication. The invocation writer passed 22 calls into the K set. The list-site and lazy flags come from Rust until viewport
supplies their mapping. Projection still supplies the source tables,
census effects and writer cache. K now owns the constant evaluator
and stop request sequence at this boundary. The expression helper
can print an argument list from preselected names. A comma-delimited
list cannot safely recover arbitrary JavaScript argument boundaries.
The shapes consumer needs the individual spans.

### Moving the five partial consumers

[observed] The first run on 3dfd1fda9d's predecessor rejected the stale
006 directory. All 18 imported files were identical to their 007
counterparts. After the directory refresh the unchanged full check
at 1c948d92e1 had 46 web and six dependent failures. Restoring Rust
reproduced each failure. This establishes the pre-change control.

The visit join searches ordered span rows by UTF-8 bytes. Rust created
a map and repeated quoted strings for excluded routes. K repeats the
search per full dependency but keeps no intermediate exclusion list.
The simple reserve of six bytes per input byte had a false upper bound
on long names. K now uses six bytes per scalar and the sanitizer's dash
state. The scalar calls can cost more than scanning one contiguous
allocation. The first sweep of this discarded version had 34 refusals,
five survivors and one timeout in a mutant that removed the loop's only
push. The replacement was swept independently.

The row constructor requests lexical values from the shapes owner,
normalizes them once and makes the optional key a handle to that result.
A single descriptor survives the call. This replaces Rust's additional
key allocation and duplicated normalization. It still pays to pack
the lexical environment and copy bytes across the ABI. Measure that cost
in the complete retained subtree before considering adoption.

A dense table indexes slots for the writer pass. Counting and scattering
stores keeps the plan's slot order, action order and program counters.
The temporary storage is linear in slots and accepted stores. The
sparse Rust map can win on a plan with very few numeric lengths.
[The proof experiment](proof-bits.json) uses the original comparison
loop from binding-stops.rs. Its supplied source replies include raw
bit patterns that a successful source parser would ordinarily filter.
Both entries agreed on 302,525 acceptances and 697,475 refusals.
Accepted values preserve the complete IEEE word in all three positions.

For membership, a heap of name spans uses discovery ordinal as the
tie-breaker. The ordered arm runs and all three region printers now
live in K. The benchmark supplies lowered fragments to both sides
and uses the original frame closure and match arms. It excludes
recursive scope traversal and the key-expression provider. The K side
reserves a 512-byte host output and allocates an arena draft. Rust
allocates intermediate format strings. Result capacity is a useful
cost signal but does not measure peak temporary allocations.

Style decisions use WebStyleParts to direct one lowered expression to
a static or live destination. The flags for shadow, paint and declared
masks are requests to the census owner. These tests cover decisions
and serialization. They cannot establish the equivalence of finite
mode lowering or the ordering of effects in a full Site call.

### Proposed sub-RFC · Borrow a numeric arena as a row slice

The [minimal reproduction](repro/arena_rows.lsrk) fails with LSR0107.
The current binary search takes an exclusive arena loan plus first
and limit. A read-only `rows.as_slice()` on an arena of fixed-width
Copy records would let consumers reuse existing slice searches.
Allow only a shared loan with a lifetime bounded by the arena.
Reject growth, replacement and transfer until its last use. Check
layout at the module boundary as for Slice[Row]. Rerun the alias
rejection cases, the byte-order tests and the native and Wasm memory
comparisons before accepting the change. The existing wrapper works,
so this proposal does not block a source file.

## Assembly and linked controls

The earlier joined build at 03cc742837 includes all 42 groups
and 688 source paths. It passed with 43,848 approved sites and 19,129
retained on each target. The export check found 42 bindings functions.
The 5,091,671-byte Wasm passed 189 embed calls. Running the bindings
Wasm harness on the joined binary separately passed 6,574 calls.
Both integration probes exercised four derive variants, 22 invocations
and nine keys. One also ran nine scope projections. The other ran 68
cold lengths. This clears the prior images and expressions join
failures. The lexical and publication calls in NOTES remain missing.

On Update 7 the earlier linked run at 95b1fe9996 passed 1,038 web and
85 routes tests. It failed 46 web and six routes cases. The restored
[control](stock.json) matched every failing name and panic location,
and the 11 sets of printed assertion values also matched. The full
mechanism matrix passed 10/10. The [repeated pair](matrix-repeats.json)
passed 100/100 on each arm. That run did not reproduce the earlier
intermittent BadColor. No cause has been established. The control
covers the failures only and the integration gate remains red.

## Compiler audit

The nested-loop reproducer verifies with four residual checks. No
entry for this directory appears in STALE-BASE. The inventory checks
declarations and the vendored snapshot. The dynamic eq_at comparison
is tested on equal and unequal two-byte strings. A 32 KiB output
array and the large lowering fixture are confined to native replay.
The production Wasm uses memory lent by its caller.



## Paired timing and memory

These are optimized Rust and release K comparisons on 3214567e.
Each of the first four workloads has 4,096 calls per batch. The 6,144
constant calls use an initializer, a derive with two reads and an
interpolated string. Plans are built before timing. Each batch includes
conversion to the output type. The version benchmark starts from
discovery-order strings and builds either the Rust tree or the packed
K input and result. The sums count owned result string capacity.
RSS measures the peak of each process. Neither measure isolates
temporary allocations.

The harness alternates order after a warm pair. Each interval runs
from the second through eighth of nine sorted paired ratios. These
are descriptive ranges on a shared host. The two time columns are
separate medians, so dividing them can differ from the paired ratio.
The control column uses the same range for two runs of Rust.

| Workload | K / Rust ms | K/Rust median [range] | Rust/Rust range | K / Rust peak RSS bytes | K / Rust result capacity bytes |
|---|---|---|---|---|---|
| [Rollback](baseline.json) | 1.708 / 1.761 | 0.970 [0.735, 1.238] | 0.716–1.408 | 2,605,056 / 2,686,976 | 1,161,216 / 430,080 |
| [DOM](dom-baseline.json) | 115.739 / 46.959 | 1.901 [1.419, 5.047] | 0.535–1.277 | 2,605,056 / 2,949,120 | 20,504,576 / 6,189,056 |
| [Versions](versions-baseline.json) | 1.798 / 1.144 | 1.456 [1.141, 2.442] | 0.160–11.232 | 2,801,664 / 2,768,896 | 98,304 / 98,304 |
| [Membership](member-baseline.json) | 4.696 / 2.451 | 1.576 [0.422, 3.394] | 0.695–1.749 | 2,654,208 / 2,850,816 | 2,097,152 / 638,976 |
| [Constants](constant-baseline.json) | 6.087 / 2.456 | 2.392 [2.048, 2.969] | 1.028–1.180 | 10,518,528 / 10,518,528 | typed values |

All paired counts and checksums matched. No workload established
parity. Rust control variation limits any estimate of the size of
the differences. A separate integrated profile should measure
constant input packing, scratch creation, DOM reserve, membership
frame copies and duplicate version storage. Include the work to
obtain lowered fragments and publish effects in both versions.
Keep Rust in production pending end-to-end correctness and convincing
timing results on every primary workload.

## Compiler transition

The interim run at 2c3186b828 started under 335a4d45. The installed
executable changed partway through. Treat that evidence as a record
of the transition. The linked and restored implementations both had
the same 46 web and six routes failures. The separate publication
pair ran successfully 100 times on each.

The production K hash remained stable. Update 7 raised Lean approvals
from 3,895 to 3,899 per target, reducing runtime checks from 2,166 to
2,162. The harness now verifies the version 2 report against the
selected path and every private and public test name, including when
checking deliberate failures. Each invocation already selected one
assembled test file. No additional file was silently skipped by the
earlier runner. The [survivor ledger](AUDIT-RESPONSE.md) separates
the original compiler pins from the current recheck.

## Arithmetic and shared provider results

The new byte comparison caught a negative quiet NaN in the second
operand of an addition at [input 5,570](oracle/nan-failure.txt).
The archived failure is bc74839707. The K float operation produced
a canonical NaN. The pinned arm64 Rust binary propagated the supplied
payload. The constant scope now uses the unchanged engine frame and
stack with a local loop over the allowed instructions. For two numeric
operands, K inspects the integer words before arithmetic and quiets
a signaling operand first. Both operands and their cross product are
tested, including the smallest subnormal, signed zeros, both infinities
and multiple NaNs. The original 405 extra pairs and 27 constant vectors
agreed on arm64. The second audit subsequently identified two
nonportable results. The mixed-NaN vector now has separate answers
for the two architectures.

The earlier linked run and a constant benchmark stopped when the
steering changed. Their partial outputs contribute no suite or timing
counts. The current comparison uses the same production K hash for all
eight measured workloads. The large Rust control spread limits what one
can conclude from a lower paired median.

### Stop symbols

The [typed reader](symbols.lsrk) consumes the existing base 007 reader
and unquoter in source order. Reading a generic Value before the typed
visitor could hide duplicate fields. A decoded string occupies no more
bytes than its encoded token, so the text scratch uses a single input
length. Locations use numeric offsets. The lookup keeps a K arena of
definitions and one matching index, even if references occur first.
The earlier Rust implementation built a persistent tree keyed by
PathBuf, line and column. Each K lookup rescans the same overlaid
session reply. The repeated lookup trial below measures that cost
for one call site on a shared generation.

The Rust oracle uses the original Location, Reference and Symbols
derives. The new 48 vectors include an actual overlay reply with its
temporary directory replaced by a fixed prefix. Equal UTF-8 names from
the compiler match by decoded bytes. The tests do not establish
equivalence for arbitrary noncanonical host paths or ignored values
deeper than the JSON pull reader's nesting limit. An out-of-range
target is treated as unresolved. The ordinary Rust consumer assumes
valid compiler indices. Overlaid symbol generation, parsing and source
lookup still belong to Rust. Retain the partial row.

### Membership reach and classification

The shared plan converter projects offsets and lengths into packed
words. The K consumer appends active resource inputs in order, keeps
an end offset per resource and appends visible roots and handler code.
Mode 1 collects stores, then mode 2 visits seeded slot initializers
and drops the router after closure. The local-read query uses mode 1
for LoadSlot on all roots, and only checks common roots separately
when partitioning is possible. Rust retains visibility and drawing
projections, the lexical scope, the lazy-window decision and recursion.

The first synthetic fixture deliberately had an unmatched LoadResource
for a different guard test. Rust's active walker panicked indexing the
empty table. The comparison now uses compiled list and clock-tab plans
with valid references. The 34 added rows compare policy and reached ids.
Repacking every table and allocating the four working slices per call
may outweigh the benefit of sharing the walk. The membership timing
above isolates the frame printer. The new walker and symbol lookup
have separate trials below. The whole publication remains unmeasured. The numeric arena loan
proposal above remains the only new language request.

### Cost of the shared readers

The [release driver](oracle/provider-bench.rs) uses the same compiler
and K hash as the table above. It follows the same paired order,
control protocol and range convention. Each checksum matched across
both arms and all nine pairs. The symbol input is the captured
4,128-byte compiler reply. Both arms start with the UTF-8 reply and
end with a digest of the decoded path and coordinates. This excludes
the overlay query, syntax parsing and source map. Rust uses the pinned
serde types and the call-site map construction from Sources. It
reuses the map within a reply. K borrows the reply and repeats the
decode into a fresh arena and byte buffer on each call.

| Workload | K / Rust ms | K/Rust median [range] | Rust/Rust range | K / Rust peak RSS bytes |
|---|---|---|---|---|
| [512 replies, one lookup each](symbol-baseline.json) | 10.300 / 5.530 | 1.863 [1.341, 2.125] | 0.866–1.287 | 4,587,520 / 5,095,424 |
| [32 replies, 16 lookups each](cached-baseline.json) | 9.857 / 0.586 | 17.144 [13.638, 20.893] | 0.706–1.606 | 4,587,520 / 5,062,656 |
| [4,096 reached-slot queries](reached-baseline.json) | 3.675 / 3.744 | 1.004 [0.756, 1.133] | 0.917–1.234 | 11,567,104 / 11,632,640 |

Both symbol ranges favor Rust. The second workload repeats one
location to isolate reuse. Publication may query other locations.
A separate optimization pass should batch call sites per overlay or
build a K index once per generation, preserving source order and
discarding the entire index on overlay change. Test successive
generations with reused paths, multiple targets for the same site
and a malformed later reply. Measure retained bytes in addition to
process RSS before trading transient allocation for a longer loan.

The walk compares the unmodified active::reached with the actual
K adapter on a reused virtualized list plan, including the conversion
of plan facts on each K call. The Rust plan can retain its writable
set. The paired time range crosses one. A fresh-plan comparison
and a profile separating the projection from the walk are needed.
Neither the walk nor any other primary workload establishes parity.


## Round 2 reassessment

The [audit response](AUDIT-RESPONSE.md) records the failing words
and the new checks. An explicit target argument keeps the K function
portable across native and Wasm replay. Signaling priority is visible
in the integer predicates. A target flag outside this loop would miss
nested map calls. Preserving both signs and payloads also prevents a
NaN-class comparison from concealing a serialization change. The
compiler needs no new syntax for this operation. A future numeric
intrinsic would need a specified target argument and tests of the
emitted words on both architectures to replace this function safely.

The revised scratch helper takes the final representable loan before
returning exhaustion. The original retry doubled past the u32 limit.
Attempting the maximum allocation in a shared process would make a
test depend on host memory pressure. The test exercises the size
calculation, and smaller buffers exercise actual writes and retries.
Fields larger than a slice and allocation exhaustion at the maximum
remain unmeasured.

The new comparison uses the same c0a832f4265e build for all eight
workloads. The central paired ranges for DOM, versions, constants
and both symbol workloads favor Rust. The other ranges cross one.
The changed arithmetic and allocation policy share one build and
the host load varies. The results cannot assign the constant gap to
one particular guard or allocation. Profile packing, cold allocations
and repeated decode before optimizing. Reuse a workspace only when
the plan generation and output loans are disjoint. The integrated
publication cost is still unknown.

At 9103dc16d5 the [joined run](combined.json) found nine incompatible
route declarations and two definitions of web_split_stack. Restricting
the build to the 14 groups needed by the consumer probes and shared
gave 20,916 approvals and 9,831 residual checks on each target.
That Wasm ran all 6,728 bindings cases, the scope and window probes
and 189 embed calls. The full join remains blocked.

The [full comparison](evidence.json) finished with matching failure
sets and an incomplete rung 3. Both publication controls passed 100
times. There were 46 web and six routes failures. Restoring the
original Rust reproduced all names, panic locations and all 11 printed
assertion comparisons. The harness now distinguishes a matched baseline
from passing suites. The [second audit response](AUDIT-RESPONSE.md)
explains the remaining Linux verification gap.

## Shared style parts · 16 December

The earlier decision-only experiment used WebStyleParts. The current
consumer imports WebStyleCss, WebFile and the operations directly from
the lead. No new record layout or compiler syntax was needed. Declaration
and token changes happen before fallible callbacks. CSS publication
owns a fresh K arena for a single transition. Keeping the ink and static
rows separate matters when a fallback replaces a previous ink. A paint
pair records the old static count even with interleaved live and link
rows. The scratch adapter returns the split result, including earlier
rows and pairs. Only the validated StyleId names map back to static
token keys.

The flat-list reader [trial](oracle/style-state.rs) uses seed
d8c5040ada33fa75. Each of the two writers saw 875,473 valid cases and
124,527 invalid trailing records. The payloads include empty data, all
byte values, controls, multibyte text and 64 KiB values. The public
text path still requires UTF-8. The remaining difference in domain is
important. The crossing fits each list into a u32 byte length, and the
shared pool also has a u32 limit. The measurements do not prove that
every legal resource fits, or that allocation failure matches shipping
Rust. Even a valid Parts may contain many individually small strings.
Keep the source partial.

### CSS publication cost

[The driver](oracle/style-bench.rs) starts with a base row. Each block
adds a painted static, live, link fallback and ordinary static row. It
compares the full states after every prefix before measuring, and consumes
strings, ids and offsets in the timed checksum. Each process builds 1,024
nodes. The optimized Rust comparator uses the corresponding shipping
collection writes with identical post-lowering inputs. The K arm includes
the production conversion, flat loads, arena writes, store and owned
split. Both exclude declarations, tokens, mode callbacks and census work.
A complete shipping Site comparison remains open.

| Publications per node | Median Rust / K ms | Paired K/Rust median [central seven] | Median peak RSS Rust / K bytes |
|---|---:|---:|---:|
| [4](style-4-baseline.json) | 0.268 / 2.345 | 8.705 [8.186, 13.762] | 2,686,976 / 2,834,432 |
| [32](style-32-baseline.json) | 1.468 / 57.401 | 42.743 [33.035, 57.574] | 3,211,264 / 3,457,024 |

These use the same alternating nine-pair method and Rust controls as
above on assembly 3d501f191472. Returned string capacity per node was
58 and 352 bytes respectively on both paths. Peak RSS includes the
process. Neither distribution supports adoption. Repacking each prefix
requires quadratic total traffic for a growing row of fixed-size
fragments. A separate integrated experiment should lend the resource
owner's arenas directly to each K binding and split once per resource.
Profile conversion, row counting and allocator costs separately before
changing the representation. Rerun both sizes and end-to-end resource
publication with matching refusal and ownership checks. No new language
change is required to test this design.
