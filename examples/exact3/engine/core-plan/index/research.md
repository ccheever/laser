# Size index reassessment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15
**Related:** LLP 0041, LLP 0041.004, LLP 0042

## Scope and measurement plan

[observed] The lane inherits the index experiment in
[the parent study](../research.md#actionhook-lifetime-and-the-index-handoff).
The lead owns the parent harness and shared declarations. All results
here are local. The lane brief excludes independent review. Astra 6.3,
Fable and Neon seats remain open.

[inferred] Measure the inherited prefix workload through the native
adapter. For an integrated index workload use construct, replace,
measure, prefix queries and drop, including host marshaling. Use
the original optimized Rust for both comparisons. Require identical
checksums, alternate process order and discard a warm-up. Report paired
ratios, a bootstrap interval on the median, Rust repeat noise and peak
process RSS including startup. Parity requires an upper limit at or
below one on both workloads. Retain shipping Rust if unresolved.
A whole application comparison belongs to the later integration pass.

## Observer

[observed] The original trace starts sampling work after construction.
The six new cases in oracle/charges.tsv measure before the call. Rust
checks the root exactly once on success. The original K returned zero.
The first run failed test_cp_index_construct on all three arms. Charging
the root at operation 0 passed all six, with 409/992 Lean approvals.

[observed] The first baseline after the constructor repair is recorded
in this commit's baseline.json. The full lifecycle median K/Rust ratio
was 4.29 with a 95% bootstrap interval of 2.32 to 5.23. The common
checksum was 15449189655762315116. The repeated Rust control varied
widely on this shared host. Keep Rust.

## Admission, storage and rollback

[observed] Rust sets the bottom of the scroll range to the negation of
leading. For zero leading and a viewport of one on the empty tree,
the reference produces 0x8000000000000000 in debug and optimized
builds on this host. Subtracting leading from positive zero lost the
sign in K. Setting the sign bit of the nonnegative inset and keeping
the available value on equality passed the 28 new offset vectors.
The original failing test was test_cp_index_construct. NaN is an input
in this fixture. Its answer is a finite lower bound. Cross-host tie
behavior has not been measured.

[observed] Three budget tests initially returned 4, 5 and 6 in
test_cp_index_journal_budget, test_cp_index_growth_refusal and
test_cp_index_partial_path. The first failed at a one-slot journal,
the second after tree growth followed by a short key arena and the
third after a partially saved leaf path. Recording the path mark
before the hash link now permits an immediate different edit. The
failed candidate's work survives truncating the speculative stores.
A failed journal reservation restores the previous rollback charge.
An extent refusal still charges the recorded row as Rust does.
The earlier unmeasured prefix was also missing from a failed splice
key append. The separate budget test checks that prefix and the
surviving middle row, then retries with a shorter key.

[observed] The group joins the lead's record and executable modules
in the slot of the local capacity function, before any call to it.
The native index-only adapter uses the host width. The Wasm build
uses the 32-bit isize bound. The combined lead join still uses the
local base calculation and the original adapter. A second replay
builds the original lead join. Its mutation templates must still
match once each. Checks against the lead join found an initial
signature change to cp_index_save_path and a missing overflow seed.
Keeping a separate cp_index_save_edit for optional hash links and
saving the prior rollback charge fixed both.

[inferred] Keep the arena operations and the language unchanged.
A small K helper could pair a mark with conditional truncation for
other owners. It must leave the existing prefix intact, charge failed
attempts and handle more than one related arena. Separate generic
scope-exit syntax would add little evidence here. The next useful
compiler work is completing existing owner imports and correcting
the native owner length guard. There is no proposed new language
construct or ratification. The lane forbids outside review.

## Boundaries of the experiment

[observed] The native generated owner rejects a slice longer than
i32::MAX. The lane blocker contains the single-method reproducer.
For representable lengths, K owns the tree, minimum epochs, zero
pruning, previews, reordering, membership, checkpoint, raw fingerprint
and all charge arithmetic. The adapter retains a Rust-owned borrowable
snapshot for shared_key and order. It preserves UTF-8 data but loses
caller Rc identity. Rust still spells Debug values, performs supplied
callbacks, binds the counter storage to a thread and provides the
host signature. The generated binding's arena allocation and the
reference Vec abort paths cannot be compared by an ordinary return.
A fixed arena budget exercises real push failures and retry. It does
not measure a system allocator abort.

[observed] The parent UTF-8 validator is a projection of the lead's
unchanged vendor/base/text.lsrk. The group check compares the complete
file to the newest base snapshot before replay. No other external
dependency is used in these paths. K uses a private hash index with
byte comparison, a sparse preview tree and an iterative positive
range walk. No new dependency stand-ins are needed.

## Differential and fault evidence

[observed] The live [vectors](../oracle/vectors.tsv) contain 2,490
operations in 35 traces and 54 scalar cases. The group adds 34
[constructor and offset cases](oracle/charges.tsv), nine operations
in a [measurement trace](oracle/boundary.tsv), private budget tests
and typed loan tests. All 53 cases passed on all three K arms and
on wasm32. Lean certified 999 of 1,714 sites, leaving 715 residual.
The parent join passed 40 of 40 with 674 of 1,359 sites certified.
The native test probe initially failed to compile with E0308 when
its signature matcher read the return type of a FnOnce parameter.
Consuming the complete argument list before classifying the result
fixed the probe. There is one instrumented binary and a separate
execution per entry. The faults return early with a default, error
or empty value, including on the release path. They test omitted
adapter work. They cannot distinguish a second implementation
returning an identical result.

[observed] All 176 named [seeds](oracle/faults.json) were refused.
The per-file sample, four edits on each of eleven source files, first
refused 40 of 44. Three survivors exposed missing cases. The K budget
tests force copy-out of a live key after its dead prefix is reclaimed.
The new Rust trace checks an empty and a past-last measurement and
denoising before measurement and after an epoch change. Testing
partial node allocation through the caller hid a defect because that
caller also truncated the candidate. Testing the private operation
at the point of failure observes its own cleanup. See
[the remaining equivalent comparison](mutation-survivors.tsv).
This sample does not exhaust all edits or allocation points.

## Paired cost before the shared handoff

[observed] The paired measurements at 02ee66b681 use opt-level 3
on the pinned Rust implementation and release K in the same executable.
Each arm runs in a separate process. There are 11 measured pairs per
workload, 16,384 rows and 200,000 queries per process. The two arms
and the repeat control produced digest 15449189655762315116. Times
and peak RSS are medians. Ratios are medians of within-pair ratios.
The intervals use 5,000 bootstrap resamples of those pairs.

| Workload | Rust ms | K ms | K/Rust, 95% interval | Repeat/Rust, 95% interval | Rust / K peak RSS bytes |
|---|---:|---:|---|---|---:|
| Prefix | 3.798 | 18.812 | 4.80 [4.47, 5.34] | 1.00 [0.91, 1.09] | 7,274,496 / 8,241,152 |
| Construct through drop | 5.704 | 22.351 | 3.92 [3.35, 4.82] | 0.91 [0.86, 1.04] | 7,356,416 / 8,208,384 |

[inferred] Both intervals exclude parity in the slower direction.
This is an index comparison including the host bridge. It does not
isolate tree cost or predict application cost. In a separate profiling
pass, compare per-call prefix against a same-owner loop that consumes
the same sequence of ends and returns every prefix bit pattern and
work delta. That isolates boundary crossings without dropping the
index invariants. Compare integrated memory again after that pass.
Keep Rust in production.

[observed] A separate native probe retained a caller clone of the key
"row" through replace_keys. The ordered key values compared equal.
Rc::ptr_eq against the caller returned true for Rust and false through
the adapter. Calling the original SumTree::capacity with 1,073,741,825
leaves, without allocating, returned 4,294,967,296 on this 64-bit host.
That exceeds the maximum count of a K node arena. The small test
of unchanged Rc strong counts during pushes does not prove identity.
These observations constrain the coverage claim independently of
the test census.

## Integration before the shared handoff

[observed] The native [bridge](oracle/adapter/overlay.py) edits a
disposable directory in the Cargo target. It compiles the emitted
archive and runs the inline test from the pin unchanged. The stock
source tree is read only. The [controls](oracle/adapter/controls.py)
matched 18 observer samples, nine error displays, two refused
replacements, 12 interleaved preview operations, 505 measurement
and geometry operations, seven fingerprints and 187 membership
operations. One million seeded calls matched Rust after each step
on results, work, order, total and fingerprints, including 156,977
refusals and 45,786 rollback requests. Together with the two budget
edits and the 55 entry bypasses, the parent counter reports 276
refusals and one equivalent out of 277 distinct sampled faults.

[observed] The stock and isolated adapter controls both failed
app_and_declared_fixture_plans at tests/census.rs:344 with
`census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
The pinned census expects 81 apps and 101 plans. Both runs report 83
and 103 with 16 fixtures. The output includes frame and
web-fixture/routes/appearance, and changes apple-appearance. The
missing entries include command.copyText and the scroll margin and
padding styles. A matched failure set permits comparison but leaves
rung 3 open. The stock census and tests were left unchanged.

[observed] The parent coverage renderer also fails independently on
clocks/session/live_store.lsrk. The [group ledger](coverage.csv) has
exactly three claims, all partial at rung 2. Integration requests
and the publication order are in [NOTES.md](NOTES.md). The lead
owns shared definitions and the full-crate join.

[observed] In an early paired run exact-core-cost passed 35 tests
on each side with 17 ignored by the suite. A two-thread repeat of
stock Rust failed an_equal_leaf_receipt_keeps_the_next_tail_edit_local
at column_edits.rs:306. The diagnostic read
`tail receipt after a size-preserving text edit: 4752121 instructions, untouched 1604176`.
engine/cost/src/counter.rs uses proc_pid_rusage for the whole process.
Two tests in one process can therefore contribute to one bracket.
The final comparison runs the full dependent suite with one test
thread on both sides. No test or threshold changed.

[observed] On the failed two-thread repeat, stock passed 34 and
failed one. The K-backed dependent passed all 35 enabled tests.
Both ignored 17. The comparison exited with
`RuntimeError: integration diverged or incomplete: ['exact-core-cost']`.
The original failure and the two-thread settings are retained here
so the serialized comparison can be interpreted separately.

[observed] The final [run](evidence.json) returned 0 for the
comparison. Both dependent suites passed 35 tests, failed zero and
ignored 17. The held-byte reading on the first revision was 149,552
for one row and 81,677,636 for 10,000 on both sides. This is a
dependent-specific reading. It does not replace the peak RSS
measurements above. The plan suite returned 101 on both sides with
457 passes and the census failure. The check records
`integration_passed: false`.

## Published geometry interfaces

[observed] After merging 9103dc16d5 the five shared interfaces were
unchanged and the parent ledger passed. The geometry extension moves
the follow-end projection and the rejected key range into K. The
callback uses the lead's request and single-use reply. The shared
debug and ordered-key views validate the offset tables in K. The
first sweep missed an empty splice key. With that case present it
refused all four sampled edits. The new million-input native reader
comparison uses Rust UTF-8 and IndexError formatting for bytes, and
independent bounds and layout checks for malformed loans. It covers
empty and short inputs, control characters, mixed UTF-8, malformed
offsets, truncated debug words and individual row projections.
The adapter still cannot recover the caller's Rc from the published
byte span. The lead request specifies the missing handle lifetime.
The row stays partial under R12.

## Published reservation

[observed] The first group version read only the base of the shared
reservation. The new allocator uses first and end to bound insertion
and releases only the suffix on a failed push. The saved entries field
survives failure. This is checked with a real short arena, a retry and
32-bit and native arithmetic limits without a large allocation.
A mutation that erased the push made the initial length-driven loop
run forever. That run was stopped and not counted. Iterating over the
planned range removed the reliance on implicit progress. Four of four
sampled edits then failed. The wider native reference range still
blocks this row. The original lead allocator remains in its own join.

## Published thread observer

[observed] The thread now binds a generated owner. The total lives
in K. Operation 52 borrows CpIndexWork and calls cp_index_observe.
The group forwards overflow-checks independently of debug assertions.
The initial unchecked addition failed the Wasm limit test at the wrap.
Subtracting the space up to u64::MAX and carrying the remaining delta
into a zeroed observer avoids an overflowing intermediate. The clean
Wasm case and all four mutations then gave the expected results.
The independent Rust probe runs count and entries with both overflow
modes and opposite debug assertion modes, including catch_unwind.

[observed] A separate adversarial check exposed a remaining R12
difference. With two height-one rows and the thread total initialized
to u64::MAX - 1, prefix(1) panics under checked arithmetic on both
sides. Rust retains the first read and returns u64::MAX on the next
entries(). K receives only a completed charge and retains u64::MAX - 1.
Charging one unit at a time would break a single slice charge. A
synchronous observer loan at each read or copy is required. See
NOTES.md. No completed-file claim is made for this row.

## Shared interface retest

[observed] On the same workload and measurement protocol the
[replacement baseline](baseline.json) has the same checksum. The
median paired ratios differ from the ratios of medians in the table.
The repeated Rust arm varied substantially. There is no basis to
attribute the change in timings to a specific interface.

| Workload | Rust ms | K ms | K/Rust, 95% interval | Repeat/Rust, 95% interval | Rust / K peak RSS bytes |
|---|---:|---:|---|---|---:|
| Prefix | 4.108 | 39.967 | 5.97 [3.63, 13.93] | 1.09 [1.05, 1.23] | 7,307,264 / 8,224,768 |
| Construct through drop | 10.125 | 46.002 | 2.96 [1.98, 9.16] | 1.02 [0.81, 1.66] | 7,323,648 / 8,257,536 |

[inferred] Retain the optimized Rust source. The extra ownership and
overflow logic has no measured speed advantage. The lead's records
are sufficient for ordinary byte and debug views. The missing
identity, segmented storage and charge-boundary loans described in
NOTES.md are interface changes. No language syntax change is proposed.

[observed] The shared build passed 56/56 tests on each K arm and
wasm32 with 1,059 of 1,782 sites certified. The lead join passed
40/40. A million input sets included 480,561 invalid UTF-8 sequences
and 224,684 short outputs. All 55 omitted adapter entries and all
12 new host edits were rejected. The verified portable cache stayed
unchanged. The parent total was 288 rejected of 289 with one
equivalent. The ledger now passes. The plan runs had the same 457
passes and one census failure. Both single-thread dependent runs
passed 35 tests with 17 ignored and the same held-byte readings as
before. See [evidence.json](evidence.json) for individual commands.

## Original handles and diagnostic rendering

[observed] Before editing on compiler 3214567e the whole check again
passed 56 tests per group arm, 40 on the lead join and 288 of 289
fault controls. Both Cargo arms reproduced the census discrepancy.
The old byte snapshot failed pointer identity. Distinct equal strings
make this observable even when all text comparisons pass.

[observed] A private ordered arena now names host Rc roots. On first
membership edit in a checkpoint, K saves the ordered ids and pins each
slot. Releasing, reusing and restoring a slot are K actions. Foreign
objects are held by the Rust caller. The interface needs no second key
map. Saving or restoring a checkpoint and changing the front can now
take linear time. Repeated order calls allocate fresh outer Rc slices.
These costs and strong-count differences matter even though all
individual keys preserve identity. A future performance pass should
test a deque and a journal of slot changes against front-heavy traces.

[observed] The initial identity fixture wrongly assumed pop_front
would remove a central row. Stock returned false and a later push
failed with DuplicateKey("same"). The corrected fixture checks false,
then empties the index by replacement. The first two surviving slot
mutations required a genuinely exhausted checkpoint arena and an
unchanged replacement through the owner. A renderer mutation needed
an exactly sized destination. All three now fail in fast replay.

[observed] The first floating probe exposed arithmetic NaN
canonicalization in preview addition. For input 0xfff8000000001234
Rust retained the payload and K produced 0x7ff8000000000000. R4
compares that arithmetic result by class. The direct denoised result
still compares all bits. The native arm64 tie probe selects negative
zero for either mixed minimum and positive zero for the maximum.

[inferred] The source gate complements value comparisons, since an
equal return from the oracle is invisible to observational tests.
The gate rejects a different assembled Rust body before compilation.
It has to be reviewed again on any bridge change. It does not prove
that Rust primitive Debug conversions have moved. A scalar Debug
library and segmented owner loans would remove remaining adapter
work without new syntax. The open FnOnce remains caller code.

[observed] The first integrated run with original Rc roots failed
drawn_turn_work_counts_index_entries_and_allocated_bytes at
work_tests.rs:356. The million-row append measured
`[1, 0, 1, 521, 32047060]` against `[1, 0, 1, 1024, 98304]`.
Growing one Vec of fat pointers relocated the entire region. The host
binding now uses 256-slot pages. A new foreign reference can require
another page and directory growth, but existing references stay put.
K still selects every slot and release. The Rust counter does not
measure all K arena traffic. Passing it would not establish unchanged
total allocation or time.

[observed] The isolated original allocation test passed after paging.
The append sample reported 47,060 Rust bytes and the prepend sample
67,312. The test's Rust allocation bound was 98,304 on each.

## Tree capacity retest

[observed] SumTree already uses shared K records and arenas throughout.
The new compiler expands local array construction and borrowing but
the published reservation still uses u32 for base and exclusive end.
[The native capacity probe](oracle/tree_limit.rs) includes the pinned
implementation unchanged. For 1,073,741,824 and 1,073,741,825 leaves
it returned 2,147,483,648 and 4,294,967,296 cells. The matching
[arena test](repro/tree-limit.lsrk) passed 1/1 on all three arms,
showing why the second result cannot fit a single arena. Neither probe
allocates the tree. The production comparison still uses the real
reservation in oracle/sum_tree_test.lsrk. Coverage stays partial.

## Checked charges and partially applied edits

[observed] The geometry handoff at cc66d52b20 passed 59/59 per
group arm with 1,214 of 1,996 sites certified and 355/356 fault
controls. The adapted plan returned to the stock failure set. The
single-thread dependent passed 35 with 17 ignored on both arms.

[observed] The former word-9 aggregate was insufficient even without
a journal. Starting two slots below the checked limit, replacing an
empty index by two rows left Rust at u64::MAX with zero rows. The K
observer caught a single large increment after publishing both rows,
leaving u64::MAX - 2 and length two. The same error occurred in a
splice. An unarmed resize changed the gap from zero to one despite
the panic. A failed growth could publish a third row without binding
its original key. The checked K path now calculates indivisible
charges before publication. Unguarded direct increments retain
wrapping behavior with overflow checks off. The Rust bridge reports
the selected mode separately from debug assertions.

[observed] The new differential covers 29 remaining balances per
operation. It checks prefix, new and overlapping replacements, resize
and splice with and without a checkpoint, append and prepend. Each
case uses a fresh thread and compares the caught panic, counter, row
order, length, gap, leading inset and a capacity-sensitive fit query.
The direct count/entries probe remains in the same run. The test
exercises 261 cases per profile in addition to the direct charges.

[observed] The first work mutation run missed an omitted height
overflow check and a relaxed positive-base precondition. Setting both
heights to f64::MAX distinguishes the first after successful growth.
The isolated contract replay in oracle/contract.py calls the early
generation-exhaustion path. Base one succeeds on both versions.
Base zero traps on the original and succeeds on the mutant. The
positive sweep still records the survivor. The full gate counts that
fault once, after the negative control.

[observed] A separate [adversarial run](oracle/rollback_limit.py)
exits 1. After a checked failure during Undo::PushBack, both
implementations now report u64::MAX and length two. Rust has not yet
restored the saved leading inset. K has already applied every preimage
and restored the saved scalars. The diagnostic reports 3.0 versus 0.0.
A successful final count cannot establish equivalent intermediate
state. Further work needs the ordered shared journal and observer
described in NOTES.md. Partial writes during other checked panics
also remain unproven. No claim of complete overflow parity is made.

## Original handle and work retest

[observed] The [full run](evidence.json) certified 1,294 of 2,119
sites on the group join. All 59 tests passed on each native arm and
Wasm. The lead join passed 40/40. The generated stream matched on
one million calls with 156,977 refusals and 45,786 rollback requests,
including Rc identity and fingerprint observations. The bridge passed
56 runtime early-return controls and rejected 56 stock substitutions
at assembly. Of 358 controls, 357 were rejected and one original
geometry mutation remains equivalent. The two plan suites had 457
passes each and the same census failure. Both cost suites passed 35
with 17 ignored. None of this resolves the failing rollback diagnostic.

[observed] The [paired retest](baseline.json) used 11 measured pairs
after warm-up, 16,384 rows and 200,000 queries. Every checksum was
15449189655762315116. Times are medians. Intervals use resampling of
the paired ratios. The extra Rust run controls for host noise.

| Workload | Rust ms | K ms | K/Rust, 95% interval | Repeat/Rust, 95% interval | Rust / K peak RSS bytes |
|---|---:|---:|---|---|---:|
| Prefix | 3.436 | 16.808 | 4.85 [4.21, 5.39] | 1.00 [0.99, 1.08] | 7,258,112 / 8,765,440 |
| Construct through drop | 4.918 | 20.712 | 4.06 [3.89, 4.66] | 1.00 [0.85, 1.15] | 7,274,496 / 8,732,672 |

[inferred] Keep optimized Rust. Neither comparison shows parity.
The repeated Rust intervals are much narrower than the K slowdown.
The comparison includes the native call for every prefix. It does not
separate ABI overhead from tree traversal. Profile those two costs and
the linear slot edits in an integrated pass before changing the tree.
Neither syntax changes nor relaxation of ownership checks is warranted.
