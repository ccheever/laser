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
unchanged local copies from exact3/plan. Base text 006 is joined in the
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
Base 006 radix owns decimal slot counts. The scope header crosses the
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
006 number and fields supply the Rust-format decimal spelling. Vectors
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
and kept 2,059 checks on both targets. The [limits run](limits.json)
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
survivor. [Replay](replay.json) and [limits](limits.json) include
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
cache and the durable row and scope owners remain in Rust. A sparse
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
frozen WebRowPlan. The Rust carrier holds dependency and fast-slot
vectors and the optional key across calls. Bindings passes raw ranges
for per-call work until projection supplies generation-scoped handles.
The [focused provider build](frames.json) joins the unchanged
expressions/frames.lsrk with bindings and imports the shared record
declarations. Mode 3 resolves a shifted view of the supplied frame
table. The resulting region ids fed 296 guard and visit-name pairs on
Wasm. Both targets verified 3,636 sites with 2,082 runtime checks.
Scope::at_arm still needs to construct the table and determine
failure bindings for enclosing match arms. The version walk still needs scoped derive lowering and first-use
publication. The invocation writer passed 22 calls into the K set. The list-site and lazy flags come from Rust until viewport
supplies their mapping. Projection still supplies the source tables,
census effects and writer cache. K now owns the constant evaluator
and stop request sequence at this boundary. The expression helper
can print an argument list from preselected names. A comma-delimited
list cannot safely recover arbitrary JavaScript argument boundaries.
The shapes consumer needs the individual spans.

## Assembly and linked controls

The [combined check](combined.json) retains 34 conflicts in the
42-group join. The four-group build passed with 5,009 sites approved
and 2,674 residual on each target. The seven-group build with derives,
windows and shapes passed with 10,064 approved and 4,017 residual.
The probe checked four runtime variants, 22 invocation strings,
68 window lengths and nine keys. With expressions, both versions of
the focused join fail the cutpoints of web_expressions_copy and its
callers. No changes were made to sibling sources.

## Compiler audit

The nested-loop reproducer verifies with four residual checks. No
entry for this directory appears in STALE-BASE. The inventory checks
declarations and the vendored snapshot. The dynamic eq_at comparison
is tested on equal and unequal two-byte strings. A 32 KiB output
array and the large lowering fixture are confined to native replay.
The production Wasm uses memory lent by its caller.

## Paired timing and memory

Each timing compares optimized Rust with the released K archive and
its actual adapter. The first three batches have 4,096 calls each.
The 6,144 constant calls use an initializer, a derive with two reads
and an interpolated string. Plans are built before timing. Each batch
includes conversion to the output type. The version benchmark starts
from discovery-order strings and includes building either the Rust
tree or the packed K input and result. The sums count owned result
string capacity. RSS is the peak of each process. Neither measure
isolates transient allocation. There are nine pairs per workload.
The paired ratio's range below runs from the second through the
eighth observation in sorted order. The time columns give separate
medians, so dividing them need not reproduce the median paired ratio.

| Workload | K / Rust ms | K/Rust median [range] | K / Rust peak RSS bytes | K / Rust result capacity bytes |
|---|---|---|---|---|
| [Rollback](baseline.json) | 1.416 / 1.571 | 0.866 [0.602, 2.792] | 2605056 / 2654208 | 1161216 / 430080 |
| [DOM](dom-baseline.json) | 90.286 / 41.177 | 2.314 [0.885, 4.338] | 2588672 / 2916352 | 20504576 / 6189056 |
| [Versions](versions-baseline.json) | 1.696 / 1.130 | 1.402 [0.107, 3.235] | 2801664 / 2752512 | 98304 / 98304 |
| [Constants](constant-baseline.json) | 10.964 / 2.955 | 3.198 [1.631, 5.480] | 10469376 / 10452992 | typed values |

For the same workloads in order, Rust/Rust timing ratios ranged over
0.455–1.627, 0.476–1.394, 0.789–1.821, 0.269–2.240. All checksums and counts matched.
The constant workload favored Rust across the central range. The other
ranges cross parity. This is a shared host with concurrent builds.
No primary workload establishes parity. Keep shipping Rust and profile
the full publication path separately, including constant input packing,
scratch creation, DOM result reserve and duplicate version storage.

## Linked reliability

The full comparison added a million generated sets to the 15 native
readers in the earlier harvest. All 16 million inputs agreed. The
[linked suites](integration.json) failed 46 web and six dependent
cases. All 52 failed in the [stock control](stock.json) at the same
panic locations. The emitted values of the 11 web assertion cases
that printed them also matched. Reproduction does not establish
coverage of any omitted K body.

The full mechanism matrix passed all ten tests. A separate probe
reused owned-delayed-state with design-mode, including trials
following design-token. It ran ten processes of ten publications per
implementation. [Stock](matrix-repeats.json) reported BadColor for
TextColor once, on step 5. All 100 linked trials passed. The earlier
run at fbda96971 had observed it on the linked side. Neither result
identifies the cause. Rust remains the implementation of record.
