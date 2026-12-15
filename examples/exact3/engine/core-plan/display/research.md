# Display inspection study

[Observed] The initial carried-style pass used the style roster from the
schema disposition test, four boundary IDs and 32 deterministic random IDs.
One neighboring-ID mutation failed. The original release libraries here
contain LLVM 23 bitcode. Passing ThinLTO to rustc let Rust link it before
Apple's LLVM 21 linker. Native Laser tests use the platform linker on Darwin
because ld64.lld 21 rejected the SDK's arm64e.x1 TAPI architecture.

The paired [baseline](baseline.txt) counts six hits in 65,536 ID queries
on each side, with no working heap in either predicate. Eleven timed pairs
after warmup had medians of 33,833 ns Rust and 69,542 ns K. Combined peak RSS
was 2,031,616 bytes. Calls include Rust's black box and K's checked FFI.
The long tails on this shared host preclude a parity claim.

[Observed] Adding the plan scan and formatting raised this to 332 distinct
answers and 41 test functions. Skipped nodes, direct and nested strings,
the TextInput exception, all twelve edges and UTF-8 diagnostic text are in
the corpus. The test builds the projection from Rust rows including raw
instruction bytes. K walks the pinned plan layout and borrows the base
validator and radix formatter. The Rust boundary supplies storage and
interns the finite result dictionary for static Rust lifetimes. A short
output discards the dirty prefix. Input is a decoded plan, so this scan
cannot substitute for bytecode validation.

[Observed] A scratch observer at the display_in_scope boundary harvested 535
calls (206 distinct) from the unchanged crate tests. All 206 replayed on
the three Laser arms. The projection retains the other groups' instruction
order, component scopes and flow verdicts. K resolves the dependencies by
repeated scans. Its fixed point leaves cyclic inputs unavailable. In the
worst case this revisits each body once per dependency level. Slot order
is enforced separately. Pending frame paths are deduplicated by caller,
depth and remaining budget. Breadth-first traversal suffices because all
paths must agree and the callbacks are pure.

[Observed] Selection, grid, panel, offset and positioning functions joined
in scratch with the scope. All three assigned Rust modules were replaced
for the adapter run. The upstream census error persisted with identical
candidate bytes. Sibling groups still supply code walking, theme, catalogue,
layout callbacks, style parsing, region membership and literal semantics in
the Rust integration. These are projection inputs to this port.

## Final design and evidence

[Observed] The K library has 1,140 production lines in 13 fragments.
The Rust boundary is substantial because each callback has a different
borrowed signature. Query projects decoded rows and strings, never Rust
pointers. Immutable inputs can be repeated across calls. K builds readiness,
cycles, panel safety and root proof state in the loan and controls its
publication. There is no persistent allocator in this group. The owner
supplies capacity, grows on a frame retry and releases at admission end.
The offset proof initially invoked the parser too early. Now K rejects
duplicate or unwritten heights before requesting a scalar, asks for the
top witness before bottom regardless of declaration order and only commits
a completed parent proof. Tests check the pending reply as well as the
published cache.

[Observed] Unmodified copies of base snapshot 006 text.lsrk and radix.lsrk
supply UTF-8, whitespace and digit writing. plan/code/layout.lsrk supplies
the instruction layout. The group-local byte and number appenders, string
equality, direct-expression reader and dictionary implement the remaining
small operations. There is no external math library call in these paths.
No local copy of the lead's schema is required. The group uses the
lead's assembly recipe for the private helper calls and the replay.
Update 3 supports records across modules and multi-file wasm32 builds.
The manifest supplies layout and radix in the new graph. The lead
supplies base text and the common schema once.

[Observed] The release library has 719 Lean-approved and 666 residual
sites. The replay and wasm32 build each have 877 approved and 720 residual
sites. Residual checks stay enabled. The Rust differential covers 682
distinct harvested answers and 206 scope traces. An observer
renames the reference scope entry in a disposable copy and records its
inputs and answer without changing its body or any test. The independent
adapter run replaces all three modules. Integration tests exercise cache
reuse across bindings. The scope TSV replays each distinct input cold.
The other methods use targeted public vectors and internal boundary
cases. The generated Rust test additionally exercises the bytecode
scan used by tier2 on one million plans. Each case varies the operand
sequence, node type, skip set, direct strings, truncation and style.
It sweeps all tag bytes, checks ordered triples, the need flag and the
diagnostic against Rust, and compares the valid prefix and error length
for a second generated UTF-8 input. The scanner operates on a decoded
plan with valid string IDs. This test makes no claim about accepting or
rejecting a serialized plan. The carried-style and general query probes
both failed when their respective calls to K returned early in scratch.
We have no call-by-call transcript for every style or promotion
operation. There are no assigned Rust test files.

[Observed] A git archive of display and the shared schema built from
an empty cache, with no Rust tree or lane variables. The three Laser
arms and Node ran 127 test functions over 888 Rust answers and 479 private
cases. Three explicit faults changed a carried ID, the TextInput branch
and a diagnostic string. Each failed its Laser test subset. The
per-file sample now uses the default kmutate maximum, seed 1 and
the native development build with the same committed packet corpus.
The shared compiler changed during an earlier run. The new check
compares the SHA-256 of the executable at entry and exit. The current
evidence uses Update 5 with the Rust 1.100.1 reference.

[Observed] The steering audit used the active compiler pin from the
environment. The shared scan attributed seven false alarms and zero
confirmed faults to core-plan. Display had one dynamic eq_at call.
Although Update 2 fixes this form, the helper now compares window bytes
in K. The replay tests a nonzero start, an exact match, a different
final byte, an empty comparison, a short word and invalid spans. A
declaration scan checks the isolated join before every build. The group
has no f32 arithmetic, signed 64-bit slices, arenas or exported arena
arguments. The largest local arrays are confined to the test driver
and total 37,408 bytes in one frame. The wasm test links 128 KiB of
stack explicitly. The production code borrows the larger buffers.
The offset proof calls base_whitespace. All 1,112,064 scalar values
matched char::is_whitespace under the pinned Rust compiler.

[Observed] The first expanded mutation pass tried 503 changes and
accepted 93 of them. New tests put exact capacities next to short ones,
vary each flag and span, force a cached slot to wait for a forward
dependency, exhaust scratch inside an initializer, exercise duplicate
callers, and distinguish root, child and insertion edges. The full
sample covers 40 changes in each of 12 files and all 23 candidates in
tier2.lsrk. It does not establish exhaustive mutation coverage.
The per-change evidence is in [mutation-sample.tsv](mutation-sample.tsv).
The [survivor ledger](mutation-survivors.tsv) gives the reasoning for
changes with indistinguishable published results. Before the audit, of 503 changes,
498 were refused and five survived. Three involve decimal output or
the failure sentinel, one repeats a length guard and one repeats an
unchanged readiness pass. The latter can increase work on cycles.
The ledger checks output equivalence, with no timing claim.

[Limit] The direct dependent is exact-engine-origin. Other candidates
failed on the stock tree as detailed in [BLOCKERS.md](BLOCKERS.md).
The failure of the pinned census prevents a passing integrated result.
The lead uses inventory.tsv for sizes. The parent now provides
base_read_decimal from snapshot 006. The join checks the schema
projections against the common source before omitting repeats.
Runtime integration of the entire K session remains outside this evidence.

[Limit] The predicate benchmark includes FFI, measures combined process
RSS and says nothing about peak memory of the integrated projection.
Re-scanning tables to resolve dependencies and projecting whole nodes
can cost more than the original indexed structures. The remaining work
for a whole-crate timing study is to link the other providers in K and
measure a full admission with real plans. No performance parity claimed.

[Observed] The [earlier repeat on the carried-style predicate](baseline.final.txt) had Rust
times of 33,208–33,875 ns and K times of 65,292–65,833 ns per scan.
Medians were 33,458 ns and 65,708 ns respectively. The median paired
difference was 32,083 ns. Both counted six every time. The combined
process peaked at 2,031,616 bytes RSS again. This is an observed slowdown
for this FFI microbenchmark. The data do not isolate call cost from
predicate execution.

[Observed] The [Update 2 rerun](baseline.steer.txt) retained the
same checksum over 65,536 IDs. Eleven pairs had medians of 34,584 ns
for Rust and 67,666 ns for K. The median paired difference was 33,083 ns
and combined peak RSS was 2,048,000 bytes.

[Observed] The [Update 3 run](baseline.update3.txt) measured 33,541 ns
for Rust and 65,625 ns for K at the median of 11 pairs, with a median
paired difference of 31,958 ns. Both predicates found six hits per scan.
Combined RSS peaked at 2,048,000 bytes. The earlier standalone packet runners
from a fresh archive checked 1,289 of 1,289 packets each, native and
wasm32, without a Rust source directory.

## Independent audit follow-up

[Observed] The shared-range plan and absent-parent case both failed
before their fixes. Plan validation permits repeated binding ranges.
The projection already represents each visit separately. Its word count
is a safe upper bound for output capacity. Parent presence must be
preserved through both caption passes because the callback is observable.
The new fourth header word is required on both calls.

[Observed] The additional text differential tests one million inputs per
path against Rust. An early offset experiment agreed everywhere while
denying every parent. A closed slot made the positive path observable.
The final sample accepted 638,814 offsets and exempted 6,919 positioned
boxes. It also checks 62,500 malformed byte inputs per operation. A
new probe counts ABI calls in scratch to catch an adapter substituting
a Rust result. The scope comparison covers both component modes, both
initial decisions and cached reads.

[Observed] All eight independently chosen changes now fail. The original
append guard could only be exercised through a real slice. Factoring its
length check allows the same arithmetic to be tested at u32::MAX without
allocating the backing memory. The production library has 719 approved
sites. Replacing safe subtraction with addition traps on the large
span. The dedicated native probe reports status 2.

[Observed] Repeating the per-file sample rejected 499 of 503 faults.
Both decimal and both scope survivors have explanations in the ledger.
Changing source length changes the sampled sites, so the difference
from the pre-audit count is not a measure of increased coverage.

[Observed] The [post-audit scan](baseline.audit.txt) found six matches
in 65,536 IDs in each of 11 pairs. Median times were 33,333 ns for Rust
and 65,709 ns for K including FFI. The median paired difference was
32,208 ns. The largest K time was 1,213,333 ns. The shared process
peaked at 2,031,616 bytes RSS. This scan measures carried-style lookup
only. It does not measure the increased capacity of the promotion buffer.

## Second audit and Update 4

[Observed] The [mixed-mode reproduction](oracle/audit.rs) disagreed
with the reference in both orders. Two separate single-mode checks did
not expose this. A query packet contains the caller table as well as
the mode bit. Changing just the bit could leave readiness words from
a different graph. The adapter invalidates both loans together on a
switch. The new packet still passes through K even when Rust would
short-circuit. Same-mode repeats continue to use the cached operation.

[Observed] The [entry tests](oracle/entries.rs) compare each adapter
with its reference in a new process. Calls to one use of operation 33
cannot satisfy the other use. The guard payload test resets the counter
before each combination of fill table, depth and instruction. The
injected bypass must run and the comparison must fail. The diagnostic
comparison also runs once per plan in [generated.rs](oracle/generated.rs),
including plans with empty promotion lists.

[Observed] The A10 mutation changes an externally visible decision in
the projection. A caller-only input becomes a late prop, which a settled
reader cannot use. Dropping the conversion makes that reader available.
The [packet](oracle/private.py) checks both the decision and the three
readiness words on cold and cached paths. This exercises a component
argument that random plans without component definitions cannot reach.

[Observed] The Update 4 release library retained 719 Lean approvals and
666 residual checks. The test suite added four approvals and two residual
checks relative to the first response. Its new test-only path initializes
a parent-cache cell from a packet and lends a one-element slice. The
standalone probe gained three approvals and two residual checks. The
production K source and storage protocol are unchanged. Native and
wasm32 both passed the [replay](replay.lsrk) with that path enabled.

[Limit] The integration classifier uses the stock census run for
the reference failure, the observed plan suite for host-specific totals,
and the adapter run for results with the dependent. The small synthetic
tests exercise its classification. Only the actual Cargo phases count
towards integration. The scope trace was collected from the original
test suite. The new mixed-mode input is a separate adapter comparison.

[Observed] With the [Update 4 benchmark](baseline.update4.txt) each
implementation found six hits per scan of 65,536 IDs. The median of
11 paired differences was 33,291 ns. The separate medians were
34,500 ns for Rust and 67,792 ns for K including FFI. Combined peak
RSS was 2,031,616 bytes. This does not measure scope mode changes.

## Final audit and Update 5

[Observed] The [fixed-vector harvest](oracle/audit.rs) now exercises a
validated Text node with two display declarations. The order changes
which declaration appears last. The edge promotion appears whenever
either declaration pushes inline. The original 1,356-packet replay
accepted the last-value mutation Y4. Packet 691 now refuses it.

[Observed] Two paths reach the same fill caller at equal frame depth
after different numbers of visits. With 254 parent edges the shorter
route reaches its terminal arm on visit 257 and the longer route needs
visit 258. Dropping steps from the coalescing key previously passed the
replay. Packet 705 now distinguishes Y2. These cases use a supplied
caller table and the original private guard. The three frame answers
and eight display answers are [committed](oracle/vectors.tsv).

[Observed] The old quick check exited 0 on an adapter that called
operation 32, discarded its reply and computed the same mask in Rust.
The new quick check rejected the identical edit. Changing a reply after
K succeeds and checking for an observable difference is complementary
to skipping the call. [The test](oracle/entries.rs) targets one
successful reply per entry. This establishes dependence on that reply
for the selected input. It does not establish dependence on every
field of every reply or on all branches.

[Observed] Under Update 5 the production library retained 719 approved
and 666 residual sites. The expanded suite has five additional approvals
and the same residual count as the previous suite. All 503 sampled
substitutions gave the same outcomes. Both files listed by the earlier
stale-base scan still equal snapshot 006 byte for byte.

[Observed] The [Update 5 predicate scan](baseline.update5.txt) found
six hits in each of 11 pairs over 65,536 IDs. Median times were 24,375 ns
for Rust and 69,833 ns for K including FFI. The median paired difference
was 45,499 ns. Combined peak RSS was 2,031,616 bytes. These figures
describe a single predicate on a shared host.
