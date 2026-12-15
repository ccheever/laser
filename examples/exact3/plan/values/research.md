# LLP 0042 working notes for plan values

**Type** Research

**Status** Draft

**Author** Codex

**Date** 2026-12-15

**Systems** Exact3, Language, Compiler, Interop

[observed] This group extends the parallel study locally under the lane
write fence. The shared owner contract follows LLP 0041, Parallel handoff.
Use u64 credit and u32 indices per LLP 0041.004, Conversions. Keep exact
sentinel and output checks separate from the effect verdict as in LLP 0037,
Results and decisions. No change to the compiler or shipping selection.
The lane forbids reviewers. Astra 6.3, Fable and Neon seats remain open.

## Page

[observed] See oracle/page.csv for 15 alternating pairs of 262144 queries
over a 4096-byte array. Both paths use scalar locals with no heap.
The K call crosses a checked generated ABI per word. Rust can inline
Page::from_bits and in_background. This measures call cost as well as
selection. It gives no evidence for adopting K. Try batching at a real
consumer before changing the language. The wire's optional background bit
must be cleared on re-encode when absent. Lookup handles the name exception
separately from the list of declared fields. Splitting an inner comparison
from a nested for loop restored Lean without weakening bounds checks.

## Parallel authoring

[observed] No source changes to the frozen types. Its functions, sums and
private declarations prevent importing the whole file. Joined the lead
reader and writer for record arguments. The initial lead driver embedded
another lane path and GNU find flags. Maintaining a portable group harness was an extra setup
step. The merged lead driver runs writers in a scratch copy. The Exact3
workspace uses thin LTO. Rust LLVM bitcode
required Rust-side LTO here. Apple ar rejected rcsD on the early compiler. The updated driver
uses the compiler default and has no archiver override. The Cargo adapter needs both
an extern binding and a dependency search path for transitive consumers.

[observed] The median paired K/Rust ratio was 1.99 (1.51 to 2.71),
with Rust/Rust 0.98 (0.70 to 1.29). Retain Rust. The merged subsystem
and equivalent non-inlined Rust boundary remain unmeasured.

## Shared and wire baseline rule

Compare 2048 complete decode, encode, copy and release calls over the
same list of 32 records per sample. Both write to a reusable byte buffer.
Keep 15 alternating pairs, a Rust repeat and min, median and max ratios.
Compare bytes outside the clock. Record the live payload, header and
writer footprint separately from allocator slack and transient stacks.

[observed] The 32-record round trip (oracle/wire.csv) measured median
2.30 times Rust, range 1.09 to 2.96. The Rust repeat ranged from 0.42
to 1.59 with median 1.00. K held 66 headers of 32 logical bytes and
160 cells of 16 bytes (4672 bytes), plus 1189 output bytes before copy.
The Rust layout in shared.rs implies 96 item cells, 33 item headers
and 32 text blocks of 16 header plus 18 data bytes (3152 bytes before
rounding), plus the same output length. Both exclude allocation slack,
scratch and the common input/output. This is an allocation-heavy end to
end call against the shipping implementation. There is no tuned Rust
arena comparison. Retain Rust. Profile staging, extra copies and arena
growth together after integration.

[observed] All 3264 UTF-8 cases included the declared boundary. Of 625
text pairs across four representation combinations, the first replay
failed for empty forced shared text. Rust uses a static singleton. K now
uses an immortal zero payload and excludes it from the free list.
The decoder uses a direct mapped, per-job weak cache. Its slot and
generation identities replace addresses, so allocation-dependent hash
collisions may differ. Each cache hit takes a hold before dropping the
candidate. Release links retired headers into an allocation-free work list.
A test exercises stale handles and rollback after retaining a prefix.

[observed] The initial two-file experiment imported PlanValuesSlot.
After the lead merge, the native build extracts 48 eligible frozen
declarations to fields.lsrk and adds PlanValuesSlot. Its consumer imports
27 names including PlanPage and PlanValue. See evidence.json for the
list. No shared type is edited. The driver omits --target=native64 on
that graph. The lead checks page.lsrk separately, which required splitting
page from its field operations. Record-valued functions, the remaining
83 declarations, four sums, local frames and writer helpers still join
by concatenation. Three-arm tests and Wasm need the standalone layout.

The first cutpoint failure in the value traversal took several reductions
to isolate. Reading the current frame in a helper before popping it
verified. The same technique separated advancing and pushing a path.

## Presentation baseline rule

Measure 8192 queries for the first bad field of a Station list, returning
its complete UTF-8 explanation. Use the same alternating 15-pair rule and
Rust repeat. Input marshalling, schema copying, result allocation and UTF-8
validation belong in the K timing. Rust receives its native Plan and Value.
Record input/output sizes and live minimum store bytes. This measures the
integrated adapter cost. It cannot isolate the cost of K's path walk.

## Results and limitations

[observed] The pre-owner paired runs are in oracle/{page,wire,path}_final.csv.
Each cell gives the median time ratio followed by the observed range.
These are alternating pairs on a shared host. The range measures scatter
and gives no statistical guarantee.

| Workload | K / Rust | Rust control / Rust |
| --- | --- | --- |
| Background bit | 1.63 (0.91–3.45) | 1.00 (0.65–2.10) |
| Decode, encode, copy and drop | 2.61 (2.06–3.61) | 1.00 (0.71–1.30) |
| First mismatch via adapter | 2.49 (0.92–3.63) | 1.00 (0.65–1.81) |

The previous repeat medians were 1.62, 2.27 and 2.10. All 15 final wire
samples were slower. The other ranges cross one with substantial control
noise. The path input occupies 59 bytes, schema 110 and answer 55 of a
256-byte destination. K holds four slots including the sentinel and six
cells, 224 logical bytes. Rust already has three item headers and six
cells, 144 logical bytes. This excludes the path stack, schema rows,
text scratch, capacity slack and allocator metadata. These are layout
estimates, not measured peaks. The wire fixture stays below both cache
thresholds. Longer jobs can add 4096 and 8192 16-byte cache entries.

[decision] Retain shipping Rust for all three workloads. To separate the
algorithm from integration cost, compare persistent stores with an
equivalent Rust arena, match call boundaries, then profile the merged
consumer. A batched page query, reusing validated name projections and
reserving a known output size are candidates. Check the same refusal
prefix, byte accounting, cancellation and last-hold release before timing
any change. End-to-end parity and peak memory remain open.

## What coordinating the group cost

[observed] I had to map the frozen descriptors to tags and session-local
holds, and build typed row projections for checking shapes without a
published schema owner. The group uses the plan's names, types, fields
and maxima. The oracle projects the pinned Plan separately. That adapter
and its allocation cost disappear only when the surrounding consumer
can lend those rows directly. The Rust enum has public variants and
layout tests. This prevented a simple handle substitution at the Rust
boundary.

The lead's change to base snapshot 002 required inserting vendor/base/text
before reader and repeating the differential and native runs. I discarded
a separate Unicode debug table in favor of the lead's debug and pool
helpers. I copied all ten exact-num modules unchanged. The aggregate
collector selects top-level files, so five relative links and an order
file expose the needed modules without forking them. The numeric names
keep their upstream prefix. No separate local dependency port remains.
Local code replaces ArcStr, ThinArc and Rc for the K session, including
the free list, generation checks, cache, inline packing, explicit stack
and writer rollback. UTF-8 validation comes through the lead reader.

The native record graph required a second build and per-record inspection.
A trial aggregate join exposed eight unproved cutpoints in texts. Removing
values reproduced them. Removing texts eliminated them. See BLOCKERS.md
for exact diagnostics and for the smaller compiler probes. This group
cannot change those sources. Only the assigned rows are claimed here.

## Draft sub-RFC for owner projections

[proposal] A typed, immutable projection of a live owner range would
let joined K clients lend contiguous items and UTF-8 without a copy.
The signature must tie one range to one live root. Reject a second
mutable loan, relocation, reuse, release or suspension while the range
is live. A Rust binding would need to carry that lifetime, validate
bounds and representation and refuse invalid UTF-8 before exposure.
Chunked K text would still need a contiguous representation. A PlanValue
word is not a Rust enum layout contract. This capability alone would
not make the public Rust API interchangeable.

[alternative] Keep offsets and explicit synchronous copies. This works
with the pinned compiler and bounds the surface of the generated ABI.
Evaluate any proposal with stale-generation, cross-owner, alias and
cancellation tests and matched Rust and K borrowing costs. No language
change has been adopted. The current lane prohibits external review.

## Evidence before the owner change

[observed] Native joined and imported builds each certified 960 of
1325 sites with 365 residual checks. All 4654 Rust vectors matched
across the three test builds. The 50 tests per build include lifetime,
overflow, generation retirement, cancellation, output sentinels and
capacity refusal followed by retry. All 32 mutations failed an intended
test. Wasm checked all 290 page cases. The native Rust runs passed 167
unchanged tests and three additional integration tests with three
upstream ignores. REPORT.md records the breakdown. The differential
tests sample allocation and malformed-input boundaries. They cannot
establish every possible collision, allocator failure or input size.

## Completing the shared and value rows

[observed] A persistent projection does not need an arena slice. It
needs a live root, a stable extent and immutable contents. The Rust
adapter publishes a string or item sequence to PlanValuesStore. K
validates text, creates slots and child links, sets the count and
returns a generation key. It copies text into the caller's window and
provides an item extent in the input's order. The adapter keeps a
Rust-owned immutable view for lifetime-bound Rust callers. The Rust
projection is a second representation. It costs memory and copies.
The application-visible equality, count, identity and final release
go through K. Neither arcstr nor triomphe is referenced by the new
shared module. Cargo warns that the pinned manifest still declares
these two dependencies. The adapter preserves that manifest and lockfile.

[observed] The generated owner binding cannot move between threads.
The Rust integration uses a weakly registered route and per-thread
clients. A dedicated thread owns the session and serializes requests.
After the last client and projection disappear its channel closes and
the worker destroys the session. An integration test sends a shared
string to another thread and checks counts before and after cloning
and joining. No raw addresses or unsafe Rust were added to the adapter.

[observed] The Rust Value enum and str_value! pattern are part of the
consumer ABI. All original production impl blocks are removed before
testing. Each projection carries the tag, raw floating-point bits or
key, and any text bytes. K selects the payload and presence. It builds
the container or option and returns the kind and extent for the Rust
view. An Option projection still uses Rc because consumers can match
the public payload directly. Joined K code uses PlanValue with slots
and indices. Its last release uses the existing iterative work list.
The adapter can stage an item graph more than once, including nested
options. It should not be used for a throughput comparison of the
joined implementation. The full cost matters to Rust consumers.

[observed] The earlier lookup failures in texts disappeared after
merging origin/port/exact3 at a4758abd. I reassembled the lead's 68
sources after both changes. Lean approved 3036 of 4465 sites and the
release static library built. A qualified import cannot accompany
--owner at this pin. The imported native build and the standalone
owner build are separate gates. See repro/ and BLOCKERS.md.

## Silent-result audit

The audit covers each production join, the owner and the test sources.
It compares declarations and calls against an explicit set of IR
primitives and methods, rejects duplicates and refuses eq_at entirely.
The numeric snapshot converts f32 arithmetic operands to locals. Its two
f32 literal bindings are comparison thresholds. There are no Slice[i64]
arguments or exported arena parameters. The page Wasm join has zero
local fixed arrays. No production hit required a correction.

The previous physical exhaustion tests use exactly 1024 bytes, which
both backends currently implement. I kept them and separately tested
logical limits on unlimited arenas. One child and six encoded bytes
succeed at the exact bound. The smaller attempts leave the earlier
publication intact. Changing either comparison to reject equality
causes the intended test to fail. No budget is inferred from an
allocator's capacity rounding.

## Owner cost and repeated measurements

[method] The new direct timing uses 8192 iterations per pair. Both
paths take the same 18-byte input, publish a string, clone it, copy
out the text, observe two holds and release both. The generated K
owner copies the bytes on publication. The shipping Rust arm reads
the clone. The second comparison uses 256 iterations with the exact
Rust ABI library tested by Cargo. It includes the copies, channel,
scheduling, lifetime routing and view checks. Each binary links the
two pinned implementations in one process. Preserve the alternating
15 pairs per workload and repeat Rust within each pair. The samples
are elapsed times on a shared machine. A min–max interval cannot
establish parity.

[observed] The new runs below use oracle/*_steer.csv for the first
three and owner_direct.csv and owner_projected.csv for the last two.
Ratios are medians followed by min and max.

| Workload | K / Rust | Rust repeat / Rust |
| --- | --- | --- |
| Background | 1.63 (1.61–1.82) | 1.00 (1.00–1.00) |
| Value round trip | 2.60 (2.09–3.95) | 1.00 (0.79–1.64) |
| Nested mismatch | 2.38 (1.19–2.90) | 0.99 (0.64–1.29) |
| Direct shared string | 5.65 (1.46–14.12) | 1.00 (0.13–1.00) |
| Shared string via Rust adapter | 50796 (16029–143187) | 0.93 (0.84–1.24) |

The direct shared fixture needs two 32-byte headers including the
sentinel and two 16-byte cells for the 18 bytes, a 96-byte minimum.
The Rust string has a logical 16-byte header and 18 data bytes.
The adapter adds a mirror, Arc storage, temporary buffers, queued
messages and a session thread. These are lower bounds. Allocator
high-water usage and the worker's resident stack are unmeasured.
The very short Rust control and scheduling variation make the adapter
ratio unstable. The median elapsed time of 224 ms for 256 operations
is already reason to reject this bridge for deployment.

[decision] Keep Rust. In a separate integration pass measure a
consumer lending a K session directly, then amortize each transition
over a batch. Compare both against the same Rust batching and
validation strategy and the shipping crate. Recheck aliasing and
cross-thread release under load before considering adoption.

## Draft sub-RFC for transferring an idle owner

[proposal] Allow a generated binding to be transferred to a new thread
only when the module has no thread-affine resources, no outstanding
loans and no executing methods. Require an exclusive transfer and keep
ordinary methods exclusive. Do not infer thread safety for host effects
or allow concurrent mutation. The alternative is the current message
route. Test cancellation, destruction, stale handles, double transfer
and interrupted handoff. Measure a locked binding against the route and
a caller-local session before proposing a compiler change. This study
did not change the compiler or convene reviewers.

[observed] A second run through ./check.sh ownerbench measured the
direct call at 5.47 times Rust (2.94–6.17, control 1.00 at 0.67–1.53).
The adapter measured 2895 times Rust (1594–3747, control 0.98 at
0.78–1.34). Its 256 calls took a median 12.6 ms. The variation from
224 ms is much larger than the control variation. This supports
rejecting the bridge but gives no reliable slowdown estimate for a
different scheduler. The paired raw samples are owner_direct_repeat.csv
and owner_projected_repeat.csv in oracle/.

## Verification before Update 2

The two native layouts approved 1031 of 1400 sites each. The 369
remaining checks stay enabled. The owner and standalone release
libraries built. All 4762 Rust vectors matched, 55 tests passed per
build and 48 seeded mutations failed their intended checks. The
190-byte and larger UTF-8 cases remain part of the same gate. All 290
page inputs matched under Wasm. Cargo passed 170 tests including
three bridge tests. In the dependent's string round trip, the runtime
marker after plan_values_project confirmed execution through K.
Three existing ignores are listed in REPORT.md. The byte-for-byte
checks on test modules and vector receipts cover the pinned examples.
They do not exhaust arbitrary allocator failures or hash collisions.

## Update 2 audit

[observed] The environment selected rustc 1.100.1. Its K_PIN was still
the previous compiler revision. The driver resolves the executable,
reads Git HEAD in the compiler checkout, hashes the executable and
checks both again before writing the receipt. The check uses no custom
archiver. The new compiler reported no missing functions in the joins.
There was no plan-values entry in the silent findings list. The only
f32 literals in the joined numeric support already use typed locals.

[observed] An out-of-range TypesId made a lookup resemble an ordinary
miss and both predicate methods return false. The reference panics for
all three and mismatch. The oracle runs each original bounds failure
in an isolated process with a hook before abort. K now distinguishes
the invalid projection from the missing field. The scratch adapter
maps each refusal to panic and tests all four with catch_unwind.
A full-width transport length and its successor exercise the checked
conversion without allocating four GiB. The 150 additional Rust codec
vectors combine bad tags, truncated and non-finite numbers, invalid
UTF-8, count, depth, trailing input and exhaustion. Both error payloads
and the streaming position participate in comparison.

[observed] The first diagnostic replay missed plan_value_as_str,
plan_value_from_bytes and plan_values_roundtrip. Routing decode events
through the accessor and exercising exact, short-output, short-usage
and trailing-input round trips closed those gaps. The native trace
counts calls in a disposable translation unit. Only the diagnostic run
inserts counters. The fault runner builds unchanged compiler output and
checks private controls, all eleven Rust vector sets and two concurrent
holds in one generated owner. The K session allocates and frees both
strings, compares them and publishes their projected bytes.

### Mutation method

[observed] The sample used kmutate seed 1 with its default cap of 40
per file. The sampled root contained the plan prerequisites and a copy
of values. Each child process joined the copy, read the committed gzip
fixtures, built native K with Lean and ran oracle/replay.py. All initial
survivors were tried again after adding tests or identified as equivalent.
The earlier test for the page field count also had a short output, so
two independent refusals could produce the same answer. A full-size
output now isolates the count. Explicit path and comparison arenas make
one-frame exhaustion testable without changing the normal allocation
policy. The guard for text append also has logical u32 limit cases.

The five linked number modules were sampled in a separate copy of the
sibling num harness. Replace the five corresponding modules in that copy
with the versions from vendor/num. Four were identical. Its records
file additionally needs the sibling's NumSegment declaration for tests
of newer template functions. Keep that test-only declaration outside
the mutated file. Use the sibling oracle/join.sh with d set to scratch
after loading the tool environment. Join direct.lsrk with the sibling's
committed oracle/vectors.lsrk and the extra declaration, then run the
186 native tests. The numeric results include fallback parsing paths
unused by plan values. The remaining five files in vendor/num are
snapshot material outside the join. No vendored file was edited.

The per-file results in oracle/kmutate.tsv include replays of initially
accepted faults. A second sample of a changed file replaces its earlier
sample in that table. No duplicate trials are counted. The direct tests
for malformed transport, allocation, cancellation, stale generations,
cache keys, equality and presentation run on all three backends in
the main check. Mutation sampling is a separate experiment. It gives
no assurance for unsampled changes or arbitrary allocation failures.

The final tally is 549 faults in group code including the generated
owner's K source and 160 across the five linked number modules. The
checks rejected 541 and 154 respectively. No sampled run timed out.
Eight group changes and six numeric changes have equivalence arguments
in mutation-survivors.tsv. The two changed shifts differ by 128 and
the generated u64 operations mask counts with 63. For numeric digit
carry I checked the sibling audit's exact rational exponent bound
for all integers from −1075 through 1025. A repeat sample after pulling
the text capacity check into its own function exposed a missing
allocation test. One-byte limits on the slot and cell arenas now
exercise refusal before indexing and rollback of a reserved slot.

[observed] During staging of the separate numeric test the environment
setup reused the join script's variable d. That first attempt wrote
four generated K joins in the shared tool directory and failed to
find direct.lsrk in scratch. All four files had the creation and
modification time of that attempt and one link each. I verified their
contents against a fresh scratch join, removed only those new files and
verified their absence. The retry set the destination after sourcing
the environment. This staging issue did not change the compiler.

## Update 2 measurements

[observed] Both benchmark commands ran with compiler 378c10b8 and
rustc 1.100.1 on the same shared macOS arm64 host as the group tests.
The five oracle/*_audit.csv files retain each of the 15 alternating
pairs and its Rust control. These are elapsed times. The comparison is
with the optimized shipping library. K times include the ABI cost
described for each workload above. No tuning or shipping change was made.

| Workload | Median K / Rust | Middle interval | Full range | Rust repeat / Rust range | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Page background | 1.61 | 1.61–1.62 | 0.38–5.99 | 0.23–1.49 | 14/15 |
| Value round trip | 2.96 | 2.53–3.60 | 2.50–4.32 | 0.79–2.43 | 15/15 |
| Nested mismatch | 2.40 | 2.35–3.19 | 0.46–7.51 | 0.20–4.54 | 13/15 |
| Direct shared string | 5.59 | 5.58–5.61 | 1.53–5.62 | 0.09–1.01 | 15/15 |
| Shared string through adapter | 26,652.60 | 12,078.86–58,700.95 | 5,830.72–149,828.85 | 0.21–1.30 | 15/15 |

The interval uses ordered ratios 4 through 12. A two-sided sign
interval for a continuous median with independent pairs at these
ranks covers about 96.5 percent. Scheduling and control scatter make
independence uncertain. Treat the intervals as descriptive. For the
adapter, the median 256-operation sample took 113.03 ms. Its ratio
depends heavily on scheduling and a short Rust denominator.

The wire fixture again reported 66 slots, 160 cells and 1189 encoded
bytes. Logical data storage remains 4672 bytes for K versus 3152 for
Rust before buffers and rounding. The mismatch fixture carried 110
schema bytes, 59 input bytes and a 55-byte result. Page and string
storage assumptions above are unchanged. Neither peak memory nor
the cost of an equivalent Rust arena implementation has been measured.

[decision] Keep production Rust. This run supports neither parity nor
a speedup. Profile the integrated consumer and batch crossings in
a separate comparison, preserving the refusal and ownership tests.

## Verified archive

The final executable sources came from git archive 52eb6dbbf after
the ff3c572c6 integration merge. With no lane variables the build-only
run succeeded without RUST_TREE. The full check matched all 4912
vectors, ran 70 tests per backend, rejected 49 targeted faults and
matched 290 Wasm page results. The 162 native function counters were
all positive. Integration passed 167 original and three bridge tests
with three existing ignores. The 742 files under plan retained their
hashes and modification times. I copied the successful scratch receipt
to evidence.json explicitly. The host was macOS arm64. Linux x86-64
execution was unavailable.

## Independent audit at d45a2a5d3

The reviewer found three real gaps in the tests and no wrong answers.
An equal encoding cannot distinguish identical siblings with one hold
each from siblings sharing an allocation. I now harvest strong counts
and pairwise identity after both streaming and bounded decoding. The
64th object and 64th string enter their respective tables. Warming with
63 small objects keeps the 31, 32 and 33 item probes compact. The
adjacent-slot input also detects the shift change the reviewer set
aside. For equality the observable answer is Rust's comparison result,
including signed zero and NaN. See AUDIT-RESPONSE.md for all four
rejected edits and the tests that detected them.

The first archive run stalled on the reversed free-list condition.
The previous runner's own subprocess timeout could count as an ordinary
nonzero result, obscuring the difference between a wall timeout and a
test failure. I stopped that run and tested three changes individually.
With the native diagnostic visit limit, the observed messages were

```text
loop limit in laser_plan_values_alloc at 6348
loop limit in laser_plan_values_check at 9788
loop limit in laser_plan_values_write at 9032
```

These mutants reverse the empty-list test, drop the child descent
entirely or fail to pop a finished cursor. The gate now leaves clock
timeouts to kmutate and fails on any such result. The loop check is a
property of this finite replay only. It places no input limit on K.
The separate function trace, native release builds, owner integration
and all three ordinary test arms omit the loop instrumentation.

The split had three costs in this pass. First, changes to lead sources
moved the Lean totals by four approved sites with unchanged residuals.
Fresh checks now report drift against the saved evidence. Second, the
lead and group tables both listed the same paths. R6 assigns these to
the group. I gave the lead the deletion list in BLOCKERS.md. Third,
the numeric snapshot had fallen behind by one declaration and two
modules outside the join. The refreshed copy includes NumSegment.
I verified the concatenated numeric tests against the published seven
sources. The sampler can now run with only the plan tree in an archive.

### Checked archive and owner measurements

The second archive came from 50e066b87 with new build caches and targets.
The no-Rust build and full run produced identical rung 1 and source audit
records. The full run took 723 seconds on macOS arm64. It reported stale
audit, vector, trace, mutation and Lean fields in the old evidence. I
verified the scratch receipt against the pins, fixtures, ledger, compiler
digest and all 21 mutation logs and copied it to evidence.json. All 873
plan files kept their hashes and modification times. This was the first
run in which the gate checked the full 709-edit sample itself. It refused
695, including the three non-advancing walks. The 14 equivalent edits
matched the TSV exactly. No wall timeout was recorded.

After switching artifact discovery to Cargo JSON I ran ./check.sh
ownerbench against the same successful adapter. The raw samples are in
oracle/owner_direct_response.csv and oracle/owner_projected_response.csv.
Each row below uses 15 alternating pairs and the earlier descriptive
ranks 4 and 12 for the median interval.

| Path | Repetitions | Median K time | K / shipping Rust | Rust control / Rust |
| --- | ---: | ---: | ---: | ---: |
| Direct owner | 8192 | 0.481 ms | 3.98 [3.74, 4.54] | 1.00 [0.97, 1.01] |
| Projected owner | 256 | 15.269 ms | 3475.80 [1469.13, 3778.81] | 0.94 [0.88, 1.23] |

The projected owner remains sensitive to scheduling. The direct owner
also loses to shipping Rust. Storage assumptions are unchanged. The
rerun measures linkage and the two existing paths. It leaves equivalent
Rust arena cost and peak memory open. Retain shipping Rust.
