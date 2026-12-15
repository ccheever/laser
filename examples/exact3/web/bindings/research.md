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

The earlier counts above describe successive checkpoints. The current
[differential and linked run](evidence.json) uses Rust 1.100.1 and
Laser 91ed8193. It compares 244 byte results and 3,205 query rows. Equal
queries share test bodies. The 939 tests passed in native O3, native
ASan/UBSan and Pilot. The Wasm run checked 4,954 calls including short
buffers. The harness refused all 44 targeted edits and caught each of
28 simulated bypasses. The native generator exercised 15 readers on
one million seeded inputs apiece against their Rust counterparts.
This covers the readers. It leaves end-to-end source resolution open.
Lean approved 3,415 sites and retained 2,149 runtime checks on each
target. The unchanged Update 4 source had 3,413 approved and 2,151
residual sites.

### Mutation evidence

The 13 per-file [sweeps](oracle/audits) sampled 40 edits each. They
refused 482 of 520 and accepted 38. The sweeps started under Update 4.
A compiler switch interrupted the constants sweep. Its partial results
were discarded and both constants and stops ran again with the archived
matching compiler and checker. The [recheck](oracle/recheck.json) ran
under Update 5 against all 38 rows, separating ambiguous positions
and deduplicating repeats. Of 43 distinct edits, 33 failed after the
new tests and 10 preserve the result for the reasons in
[mutation-survivors.tsv](mutation-survivors.tsv). The recheck also
includes the original positions of repeated operators. The boundary
run uses 15 tests across native O3, native ASan/UBSan and Pilot.
Its 4,967 Wasm calls include the main corpus and private probes.
The two runs overlap. The [repeat of the 40 constant
edits](oracle/constants-retest.tsv) on Update 5 used seed 1 and
refused 34. All six survivors map to the explained positions.
kmutate returned 1 because equivalent edits survived.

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
copies were checked against revision 74a884c05. The later merge includes
a different core evaluator for edited public steps, extended positions
and traps. This experiment only supplies unedited K-lowered bytecode
from plan ranges. Its results apply to the pinned copy. A dependency
upgrade needs fresh comparisons.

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
Wasm. Both targets verified 3,449 sites with 2,172 runtime checks.
Scope::at_arm still needs to construct the table and determine
failure bindings for enclosing match arms. The version walk still needs scoped derive validation
and calls. The list-site and lazy flags come from Rust until viewport
supplies their mapping. Projection still supplies the source tables,
census effects and writer cache. K now owns the constant evaluator
and stop request sequence at this boundary. The expression helper
can print an argument list from preselected names. A comma-delimited
list cannot safely recover arbitrary JavaScript argument boundaries.
The shapes consumer needs the individual spans.

## Paired timing and memory

Rollback and row DOM use 4,096 owned calls per sample. Constant
evaluation uses 6,144 calls on a literal initializer, a derive with
two reads and an interpolated string. It uses the original private
function and the linked adapter in one release test binary. The
clock excludes plan construction and includes the API conversion.
The control invokes the same Rust body as shipping Rust, compiled
with release LTO disabled for this comparison. Each workload uses
a warm pair followed by nine alternating pairs. The second and
eighth sorted ratios give a nominal 96.1% median interval with
independent continuous observations. Shared host contention makes
that assumption uncertain. Median elapsed times are separate from
the median ratio. RSS includes process startup and fixture setup.

| Workload | Median K / Rust ms | Median paired ratio and interval | Median K / Rust peak RSS in bytes | K / Rust sum of result capacities |
|---|---|---|---|---|
| [Rollback](baseline.json) | 4.461 / 3.447 | 0.767 [0.196, 4.476] | 2605056 / 2686976 | 1161216 / 430080 |
| [Row DOM](dom-baseline.json) | 142.774 / 62.677 | 1.426 [1.199, 3.568] | 2588672 / 2949120 | 20504576 / 6189056 |
| [Constant evaluation](constant-baseline.json) | 6.333 / 2.986 | 1.819 [0.870, 4.873] | 10436608 / 10452992 | typed values, capacity unmeasured |

All checksums and call counts matched. Rust/Rust ratios ranged from
0.800 to 12.822 for rollback, 0.554 to 2.754 for DOM and 0.439 to
2.343 for constants. A noisy rollback result leaves parity unresolved.
The DOM interval favors Rust. The constant median favors Rust but
its interval straddles parity. The DOM output reserve is large.
The constant adapter serializes strings, computes fixed-slot facts
and allocates scratch on every call. Profile these costs separately
from the evaluator before changing representations. The fixtures
cover a small subset of constant expressions. There is no paired
integrated comparison and no basis for replacing shipping Rust.

## Assembly and linked controls

The current [assembly](combined.json) includes the lead's sanitize
dependency. Four groups passed Lean on both targets with 4,785
approved and 2,801 residual sites. Seven groups including derives,
windows and shapes passed with 8,800 approved and 4,643 residual
sites per target. Both checked 189 embed calls. The larger Wasm
binary also checked 4 derive runtime outputs, 68 cold counts and
9 normalized key handoffs. The complete tree and the expressions
subsets fail as recorded in NOTES.md. Those failures remain open.

## The design-mode matrix discrepancy

At f4506bff7 the Update 4 linked run accepted 2,693 of 2,701
mechanisms and pairs. The unexpected refusal on owned-delayed-state
plus design-mode reported BadColor for TextColor at binding 21.
Restored Rust passed the matrix. Running just those inputs from
the original fixture files in a separate directory succeeded on five
consecutive calls on each binary. The paired diagnostic in
[oracle/matrix.rs](oracle/matrix.rs) also tests switching from the
preceding pair.

The full Update 5 matrix passed all ten tests. The extra linked
fixture failed at step 6, the seventh publication, after publishing
owned-delayed-state with design-token. BadColor again named TextColor
at binding 21. The other nine calls and all ten stock calls succeeded.
For [the follow-up](matrix-repeats.json), each Cargo-built test
executable was copied out of the shared target directory before
reuse. The K constant symbol was present only in the linked copy.
Both ran ten fresh processes with ten pair publications per process
and no further failure. The differing first results remain unexplained.
The sample gives no assurance that the difference is harmless.

## Integrated comparison on Update 5

The [linked runs](integration.json) and [stock controls](stock.json)
preserve the full failure set. Web had 1,038 passes, 46 failures and
250 ignored. The dependent exact-web-routes-check had 85 passes,
six failures and 21 ignored. All 52 failed again in the corresponding
stock test at the same panic location. Eleven web cases printed
left and right assertion values. Every such value matched between
the logs. The failures include publication bytes and digests, input
refusals, offline browser and server cases, route snapshots and
a route source budget. This result compares the failing cases only.
The auxiliary pair count is separate. Neither matching stock failures
nor the occasional success of the pair qualifies a row for rung 3.
The unmodified Rust tests, original Exact3 checkout and shipping
implementation are intact.

## Compiler audit after the merge

The roll to Update 5 changed both the compiler and the checker.
Runs spanning the replacement were discarded and repeated with
matching binaries. The nested-loop reproducer now verifies with
four residual checks. No entry in SILENT-FINDINGS or
STALE-BASE named bindings. The production unit had no duplicate declarations,
unresolved names, f32 arithmetic, signed 64-bit slices or oversized Wasm
locals. The 32 KiB fixed output in the generated native test is absent
from Wasm. The replay uses dynamic eq_at needles after checking the range.
The new negative probe compares different equal-length values. A bounded
arena also checks its eighth and ninth pushes. The check verifies the
published snapshot and the byte identity of vendor copies at build time.
