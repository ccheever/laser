# Paragraph preparation study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

## Measurement plan

Use filter switches over a shared core and the complete prepared footprint
corpus as workloads. Compare optimized Rust with the integrated K path.
Alternate order, keep raw pairs and a Rust repeat as noise control.
Report median paired time ratios with 95% bootstrap intervals. Require
an upper bound below one on both and no memory or correctness regression
before proposing replacement. Preserve shipping Rust in this experiment.

## Checked offset and view changes

[observed] The first slice passed 324 Rust vectors, five tests in each
arm and Wasm, 15 seeded faults, the 81 engine and three balance cases.
The default suites never called set_filter. A supplemental matched trace
now compares the same 166 API cases through the binding. The u64
offset check precedes narrowing. A value beyond u32 signals refusal
and the host recreates the original panic. This makes the error visible
without a K trap.

[observed] See first-bench.json. The 21 pairs gave a median switch
ratio of 1.514 (1.496–1.535). The corpus ratio of 0.693 (0.521–0.968)
also had a low Rust repeat ratio of 0.807. Scheduling noise on this
shared machine rules out a speed claim. Both paths held 2,457,061
Rust heap bytes for 271 paragraphs in the final sample. Switching
retained no additional bytes. The kernels use stack arguments.

## Scheduled calls and sharing

[observed] The poll slice passed 454 vectors, nine tests per arm and
Wasm, 17 mutations and the two default Cargo suites. The release
iterator yields an extra final step only for more than eight pages.
The published shared modules supply the FIFO, shape wait and core
holds for the K lifetime experiment. Their arenas stay inside a call.
The adapter still relies on Items::drop to enqueue actual typed values.
The 21-pair repeat in poll-bench.json gives a 0.971 corpus ratio
(0.858–1.208) and a 1.506 switch ratio (1.501–1.517). These are
synchronous paths. Neither measures scheduled shaper latency.

## Prefix eligibility and rare data

[observed] The K checks separate soft and emergency safety. The vector
harness substitutes field reads in the pinned private expressions to
vary each header condition. The adapter test restores the original
method under each named bypass. The 22 bypasses produced the stock
digest and missed the selected native witness. The first sweep found
11 survivors in 240 faults. New tests cover withdrawal after a full
page, invalid holds and tickets, trim guards, duplicate completion and
unknown events. The final sweep supersedes these exploratory counts.

[observed] In analysis-bench.json the filter workload now includes
both an offer read and a width write through the ABI. The median ratio
rose to 2.240 (2.227–2.255). Corpus preparation measured 0.864
(0.773–0.984) with wide Rust repeat variation (0.909–1.147).
[inferred] The scalar boundary is a likely cost. Profile the joined K
caller separately. This experiment cannot support adoption.

## Run projection

[observed] The previous Rust loops kept a running cell index for
the next run and a separate glyph index that moved left for RTL.
The K cursor counts leading bytes before the requested offset on
the already validated Flow loan. It can move either way and never
stores the loan. A failed lookup leaves the pen and advances alone.
Shape input validation stays upstream. No libm calls are introduced.

[observed] The 192 projection vectors include interior byte positions.
The generated test compares 1,048,576 span requests and as many glyph
updates with Flow::index across 4,096 seeded paragraphs. The stock
and adapted traces agree, including the saturated byte estimate and
header flags for the footprint corpus. In projection-bench.json the corpus
K/Rust ratio is 0.977 (0.797–1.111). Switches cost 2.267 times Rust
(2.259–2.281). Median times include the Rust runtime bridge.

## Session storage and language assessment

[observed] The K session takes completed break rows from the shared
module. It charges before appending, resumes a pending step once,
stores two state IDs only in editable mode and rolls back a point if
the matching state cannot be stored. It publishes one lease after both
the edit and core rows fit. A missing settings ID retracts both. The
three native arms and Wasm run the same owner tests. Cargo consumers
still read vectors and Rc values. The additional ownership evidence
does not upgrade either source file.

[observed] The current compiler rejects a borrowed slice in a record
and a host callback at a public entry. The two minimal sources are
../oracle/limits/loan.lsrk and ../oracle/limits/request.lsrk. Integer
indices and generation checks were sufficient for the isolated
reply and cancellation tests. Native and Wasm both needed the explicit
guard before incrementing the terminal drain count. Keeping long record
initializers on one line and repeating argument labels for a 22-field
header made review harder. The checker did detect a swapped argument.

[inferred] Keep K unchanged for this experiment. First migrate the
style and shaper payload stores at the common session boundary, then
measure a direct K caller. A new callback primitive would require a
new proof of identity across suspension, re-entry and cleanup. There
is no evidence here for proposing a language change. No sub-RFC.
No independent review was performed. The lane brief forbids other
agents, reviewers and remote commands, so the Astra, Fable and Neon
seats are open. Shipping Rust stays in place.

[observed] All table and scheduling helpers come from this group's
sources and the lead's frozen files. No private copy of another crate
or base helper was needed. The release benchmark uses the counting
allocator from prepared_footprint.rs and includes the retained Vec
shell. It records live Rust heap differences, not transient peak
memory, allocator metadata or independent K arena residency. The
paired control always runs last, so it cannot remove process-order
effects. The traces and timings do not establish parity.

## Checks before the update 7 follow-up

[observed] The main replay matched 1,839 Rust vectors. The session
matched another 56. All 24 runtime entry checks detected a bypass
with the expected stock digest. The 34 targeted mutations failed as
expected. The first table sweep exposed a missing rollback assertion.
A capacity case now checks the point count after a failed state append.
The repeat rejected 40 of 40 table mutations and 275 of 280 other
mutations. The remaining five preserve results for valid Flow loans,
bounded page counts and saturating sums. See mutation-survivors.tsv
for the argument at each site. No survivor counts as a rejection.

[observed] The combined engine built for native64 and wasm32. That
checks linkage across groups. The Cargo comparison exercises only
the entries in this group's adapter. This distinction matters for
the open ownership and producer dependencies in BLOCKERS.md.

## Batch scan in prepare.rs

[observed] The full update 7 baseline reproduced 1,895 vectors and
31 tests per build before any edit. The compiler pin was already
3214567e. The new K scan now handles the two trim recurrences, identity
elision, the pending BreakSpaces item, prefix sums, both edge sums and
plain-text eligibility over batches of up to 32 cells. Rust converts
typed input fields and copies rows to the public vectors. Work charges
stay at their old positions. The last cell can finish a partial batch.
The reverse scan writes directly into the Rust output slice. The batch
limit does not cap the paragraph. The adapter carries a 32-row input
buffer through suspension and creates a 32-row output buffer per call.

[observed] The additional 28 Rust vectors and three tests brought the
total to 1,923 vectors and 34 cases in each arm and Wasm. An initial
33/40 rejections rose to 38/40 after testing identity, a one-sided edge
and empty inline flags. The two equivalent edits are documented in
mutation-survivors.tsv. All 24 successful result perturbations were
observable in the trace or failed the test. The 66 floating cases
matched bitwise. The generated projection count was 1,048,576 per
entry. All previous scheduling and footprint tests still passed.

[observed] The 21 release pairs in width-bench.json measured a corpus ratio
of 1.063 (0.922–1.116) and a switch ratio of 2.262 (2.246–2.420).
Retained Rust bytes were unchanged. These measurements give no evidence
of parity. The binary comparisons include both row conversions.

## Prepared view searches

[observed] The K cursor edits a lower or upper bound after receiving
one requested key. It can index a table with u64 endpoints and never
keeps a payload pointer. The filtered scan borrows TeBreakPoint rows
and style flags. K compares the projected hyphens against both Rust
and the shared discretionary arena. Changing the return or output of
any of the 27 entries changed the trace or failed its test. A separate
control restored the Rust method at each entry and detected the absent
K return in every case. The new 674 vectors and five tests bring the
total to 2,597 vectors and 39 tests per build. Generated tests compare
1,048,576 paired queries for each of next_filtered_break and spaced_hyphen
with the pin's original method bodies under private test names. The
generator visits usize::MAX, table end, long emergency runs and batches
that terminate partway through the input.

[observed] The first reader sweep rejected 38 edits. A test of Layout
on an unread invalid row raised the count to 39. Allowing cell equal
to end leaves a zero difference, below the eligibility threshold.
Across the four samples 392 of 400 edits were rejected. The older
280 and 40 samples were reused. Only widths.lsrk and readers.lsrk
received new kmutate sweeps. New sweeps used two jobs and 40 edits,
with Wasm first and no timed out faults.

[observed] In bench.json the median paired ratios and 95% bootstrap
intervals across 21 pairs were 1.004 (0.979–1.086) for corpus creation,
2.694 (2.593–2.745) for filter switching and 3.496 (3.386–3.584) for
reading. All three paths retained the same 2,457,061 Rust heap bytes
after building the corpus. No switch or read retained additional bytes.
The reader workload was added after the first two measurements. It was
measured only with the final adapter. The controls use identical query
loops in scratch copies of the reference and adapted crates.

[inferred] Calling through the ABI per key and projecting up to 16
positions per query likely contribute to the reader regression. A
profile with the joined K producer and borrowed row tables would test
that hypothesis. The experiment establishes neither parity nor a
reason to adopt this implementation. Keep the pinned Rust in service.

## Preparation indexes with the published types

The adapter now projects cell words, safety variants, cluster keys,
runs, atomics and shape tickets into a per-job owner. K answers the
contiguity and pure-RTL proofs and both sides of each trimmed safety
query. Ordered break projection and the soft hyphen sum use the same
job. The host retains payloads and converts the answers back to the
existing Rust API. A job abandoned mid-append never publishes any rows.
The 56 table vectors check copied break ordering. Direct owner tests
cover reply mismatch and cancellation, invalid levels and cell offsets,
all four safety encodings and chunk boundaries. Staging a dense second
copy has a runtime cost. Once the caller can lend its original arrays
across groups, measure eliminating the projection before adoption.

The initial fixed-driver experiment failed to link mutated owner symbols.
Discarded its apparent 40 rejections. After normalizing the symbol hash
and checking the generated signatures, the sample rejected 38 mutations,
left one equivalent guard and timed out on the inclusive search. A second
full sample was interrupted during host tool stalls. The saved sample
remains unchanged. The extra missing-tail case in oracle/tail_test.rs
compiles and links the exact timed-out mutant separately. The unchanged
program must return false. The mutant must reach that Rust test and
report Trap. The combined check rejects 39 of 40. The original sample
and the retry validator have separate hashes in tail-retry.json.

## Prepared views with the shared tables

The hanging-space reader now passes a rebased contiguous cell window
to TePrepareView, which owns the style and source columns, the scalar
and place projection and the two level rows. It answers the level
comparison. For joining runs a K cursor requests one typed cluster key
at a time. An earlier draft copied every key. The failure-path mutation
of the append exposed its unnecessary allocation, so the final version
holds the interval and best key only. The 512 generated positions
cross all boundary cases of the test run. The direct tests replay the
discretionary rows of readers.bin through shared/discretionary. Multiple
hyphens currently require a projection per query because public Rust
mutation is observable. This is a potential regression on long runs
of discretionary characters. Keep that workload in the next timing pass.

## Scheduled work and captured item pages

The former outer poll decision now surrounds K-owned charge and resume
state in both style admission and prepare_steps. Each producer lends
the step count again after it runs. On cancellation a wrapper takes
the captured collector's full pages and final tail. A distinct owner
chooses the page type and checks acknowledgements on the next iterator
call. The typed Vecs remain with Rust. Enqueue does not walk the pages.
The case with 65,536 marks still drains one page per call plus the
terminal call. Tests cover every initial step count and charges from
zero through 512. A direct test rejects an acknowledged page whose
reported length differs, including the final tail. The unchanged
scheduling tests and trace exercise the real layout queue.

## Shared-owner comparison

The timed host is the original release example against the pin or the
same release example with this group's substitutions. It exercises
the host adapter and overlapping paragraph storage. It cannot measure
the final engine with a single shared owner. Across 21 alternating
pairs the median adapted time divided by Rust was 1.167 for the corpus,
2.652 for switching and 3.435 for readers. Raw triples, the repeated
Rust control and bootstrap intervals are in bench.json.

The separate heap_probe build tracks the original Rust allocation
counter and the three generated owners' C allocation requests. It
excludes allocator metadata, the counting header, stack and code. Rust
peaked at 2,478,495 additional requested bytes and the adapted corpus
at 2,514,071. The maximum sum of live C arena requests was 81,664 bytes.
This peak need not coincide with the peak of the whole program. The
reader pass reached 6,480 additional bytes over its adapted baseline.
Both variants retained 2,457,061 bytes for the corpus and no further
bytes after either reader or filter switching. A scheduled job can
also retain the page owner across drains. The synchronous corpus
does not measure that cost.

Keep the pin in production. In the integrated pass, measure the cost
of constructing per-query sessions and copying the ordered hyphen
rows separately from Rust-to-K calls. Reuse an immutable projection
only once mutations have a shared invalidation contract. Also measure
the transient duplication of cluster and safety keys during preparation
and the overhead of entering a binding on every charge. No performance
parity or language adoption is claimed.
