# Scene study

## State and work

The lead's ordered join supplies unit, base snapshot 002, core pages and
budget, the graph payload ABI and the lists space codec. The root constructor
writes 37 words and preserves a definite zero. On the interim path K first
validates the live key and all 37 words, then charges one unit and requests
the producer. It computes a child run per parent, fills runs in reverse,
and checks full fragment identity before reuse. Provisional candidates are
ineligible. Subtraction saturates before narrowing to the layout unit.

Unmatched visits use the core page directory keyed by scene key. A local
maximum heap orders visits by immutable fragment ID. Removing a pending
match leaves a stale priority that still costs a visit. K collects the
contiguous operations in logical chunks. It requests dense and sparse
retirement through la_pages_retire and the bridge drains plain payloads
through la_pages_release. The caller supplies raw storage and carries out
arena holds and releases. K decides when and how many.

Canonicalization uses a stack, per-ID map and five open-addressed tables.
The local content table hashes the full payload with FNV-1a on words,
then compares length and every word on collision. It rewrites active
references to postorder IDs before insertion. Other local helpers are the
scene-key lookup and patch index. These use the full composite key and
store row positions. The shared scalar map alone cannot represent this
identity. These helpers and the heap cover the collection operations used
here. There is no additional external math or hashing dependency.

K measures the output in u64, emits little-endian fields and backpatches
line lengths. The bridge calls twice for an exact Rust output vector.
Raw words preserve glyph float bits including NaNs and signed zero.

## Costs and limitations

The adapter materializes a graph projection before starting a diff, lends
space proportional to the edge count and indexes rows by fragment ID.
Sparse IDs increase storage. Even a constant-time shared chunk skip incurs
the projection cost at setup. A patched child lookup copies the overrides
into a transient index. This experimental boundary needs tighter loans
before drawing conclusions about throughput or memory on full layouts.
The projection assumes the arena's valid fragment DAG and normalized
inactive words. K slice indices are u32. A failed loan is unpublished.

[Eight pairs](oracle/samples.csv) on 200,000 mixed root offers produced
checksum 644239991507968 for both programs. Each read back both bases
and the revision. The first runner alternated. The median wall time
including ABI marshalling was about 6.07 ms for K and 4.39 ms for Rust.
Peak process RSS was 1,536 KiB for both. One Rust sample exceeded 9 ms.
This is an early shared-machine baseline for the constructor. It measures
neither diff throughput nor allocations in the arena.

## Failures found during development

* A stock tree encoded to 193 bytes instead of 233. Five fixed arrays
  needed their eight-byte slice counts. Break token replay also needed
  the length in the flattened test data. Both errors were corrected.
* Lean reported `scene.function 252 failed Lean cutpoint check` during
  receipt application. Splitting edit and compaction into distinct passes
  gave the checker a stable count. Void calls needed an explicit binding.
* The first 4,097-child replay spent over two minutes constructing and
  traversing sparse arrays before I stopped it. Lossless arithmetic runs
  reduce generated test data. Equal immutable edges at identical ordinal,
  offset and parent key use one visit. A trial virtual-memory limit also
  prevented the sanitizer from starting and gave 0/188. The gate runs
  without that limit.
* The Rust test harness initially required unwinding against the stock
  abort library. Observation now uses an ordinary release binary. The
  adapter initializes inactive StaticPositionRect fields explicitly after
  E0277 reported that Default was unavailable.
* At dc92ac9b the import probe could share an integer record but could
  not import a function taking a node key. Wasm required standalone input.
  At 2f0700f0 the same three files passed all three arms and built a
  912-byte release Wasm module. The lead's frozen shared declarations
  remain private, and PLAN.md still requires a single ordered join.

## Differential method

The stock observation binary runs the fixture bodies with observation
points inserted into copies. It links the original crate. The independent
integration run checks every external test file against the original before
running Cargo. It also retains the receipt module's private Rust tests.
Each group claim applies only to the assigned paths.

The 240 frozen vectors comprise 75 canonical snapshots, 106 receipt traces,
7 line encodings, 46 consecutive space interning calls, 1 publication
and 5 root offers. The space sequence runs as one test to preserve IDs.
The independent Wasm runner checks all 188 snapshot, receipt and line
vectors with raw words, ordered output bytes, remaining credits and
out-of-bounds sentinels. The three-arm tests also cover private state.
Fixture inputs include zero and one credit, repeated polls, unchanged
subtrees, a 4,097-child graph, and seeded sizes straddling collection and
visit boundaries. Coverage of arbitrary sparse graphs, adversarial hash
collisions and allocation failure remains finite.

The combined manifest at e1c90be60 failed separately with
`ValueError: base_compare defined in tree/vendor/base/002/text.lsrk and text/vendor/base/text.lsrk`.
The lead removed the duplicate from tree. The unchanged combined command
passed on both targets at 57ddbe47c, with one base provider. After the
next merge at b93d788da and the compiler update to 2f0700f0, all 106
sources resolved 2,449 distinct symbols. Lean approved 6,668 of 11,637
sites per target. The 737,822-byte Wasm module had 1,642 exports and
zero imports.

## Supplemental fault scans

The kmutate runs on compiler 378c10b8 used seed 1 and 40 sites per production file. The focused
runner retains each selected test and its transitive callees. It reads
the committed Rust answers and requires agreement on all three builds.
The first scans found weak checks of content collisions, repeated children,
invalid parents, compacted removals, saturated work queues and short
storage loans. The byte scan also missed an absent parent and optional
out-of-flow and space data. The expanded set includes a stock snapshot
with definite offers, both fixedness flags, signed percentage bases,
a BFC offset and a fragmentainer. The pre-existing vectors were checked
byte for byte before extending the set.

One receipt fault changed `and` to `or` in the patch-table probe. It
timed out at 60 seconds. A full table without the requested key would
also loop on invalid backing. The owner now detects a complete revolution
and refuses the request. The private test passes an occupied one-slot
table. The production caller still supplies zeroed storage.

| Implementation | Initial refusals out of 40 on the final source | Additional refusals on retest | Equivalent |
|---|---:|---:|---:|
| Canonical tables | 25 | 14 | 1 |
| Byte codecs | 33 | 7 | 0 |
| Interim | 25 | 11 | 4 |
| Walk and apply | 35 | 5 | 0 |
| Receipt | 30 | 7 | 3 |
| Total | 148 | 44 | 8 |

These are 200 sampled sites, including the revised receipt file. The
first receipt probe before bounding the loop is excluded. Its output
was `40 seeded, 25 refused, 1 timed out, 14 SURVIVED`. For the table,
receipt was rescanned in full after extending the focused tests.
For walk, interim and canonical tables the accepted edits were replayed
against their new tests, including both candidate locations where the
same operator occurs twice. The seven byte edits now run as seeded
mutations of the ordinary replay. The 66 ordinary seeds overlap the
supplemental sample. Do not add these counts together.

The eight equivalent changes applied to that earlier source. The
current ledger tracks the rerun after the compiler and source changes. A mutation that
only disables an optimization can preserve values and charges but
increase runtime. The sample does not establish fault completeness.

## Archive checks before the aa1a78cb3 merge

After bounding the patch probe, the native64 and wasm32 builds with
RUST_TREE unset each passed Lean with 2,181 of 4,099 checks approved.
A SHA-256 manifest of all 26,602 files in the clean archive was unchanged
after the build. The separate combined gate joined 106 sources defining
2,454 symbols. Lean approved 6,720 of 11,721 sites per target. The
739,984-byte Wasm module had 1,646 exports and no imports.

## Independent caller and refusal cases

The audit compiles a release caller beside the crate-private APIs, once
against the stock sources and once against the Cargo overlay. The first
trial used the wrong edition and rustc reported
`expected identifier, found reserved keyword gen`. The workspace declares
edition 2021. Using it and selecting the inherent cancel method explicitly
allowed the same source to run on both sides.

This exposed a transfer error. After a successful poll and keep, stock
Rust takes the tail. K retained the count and returned the same operation
again. The adapted caller failed `job.kept().ops.is_empty()`. The second
take now has zero operations. A separate K test verifies the count, tail,
completion flag and result length on both takes.

The caller supplies invalid and released IDs, an absent patch table and
then a live patch, a stale receipt containing an invalid edit, three edits
of absent keys, unsupported spaces with an invalid base and invalid
publication rows. A malformed root takes precedence over child errors.
Children are checked from last to first. The stock and adapted processes
exit through identical panic hooks. The comparison normalizes whitespace
and requires a successful K call on the rejection path. Twenty panic
payloads match. Correctly rejected spaces and stale receipts return their
ordinary Rust errors in both programs.

The monitored bindings cover 28 scene exports, with four commands on the
job entry, for 31 early returns tested. In the probe, 22 caused a caller
failure and three changed output. Six skips were detected only by the
missing dispatch. They involve drops, trait cancel, stale shaping, an
empty directory and retirement. The trace establishes that those calls
ran. The separate K state tests exercise their effects. The monitor
cannot by itself establish equality on other arguments.

There is no parser or serde conversion in the seven assigned files. The
line codec serializes supplied float bits, so payloads are byte data.
It computes no floating-point arithmetic result. Oversized counts in
packed input are checked against the remaining words before conversion.
The public Rust sizes and ordinals on the wire remain u64. The ABI still
limits individual loans to u32 elements. These tests use small buffers
with impossible counts and do not allocate multi-gigabyte inputs.

## Patch insertion and collection boundaries

A preliminary run on the new pin replaced `if j==start` with `if false`
in the occupied single-slot probe and spun in both native builds. I
stopped the two native mutants by PID and interrupted the obsolete walk
sample with SIGTERM. Neither counts toward the new sample. The revised
probe makes at most one revolution using a loop bounded by table capacity.
A partial input triple or output slot now fails before any write.

The revised receipt sweep initially reported `40 seeded, 36 refused, 0
timed out, 4 SURVIVED`. The new caller compares a root with a reparented
visit in both directions. A cold traversal with 128 children crosses the
chunk boundary on the last operation and must resume without reinitializing.
The unchanged 16-test receipt selection passed, and both matching parent
operators and the two initialization edits were rejected on replay.
The fourth edit bypasses the equal-parent shortcut and falls back to the
same charged visit. The focused runner retains every selected test that
can reach the changed function. It runs the whole selection for unchanged
copies and when it cannot identify any affected test.

## Compiler update 3 mutation results

The sweep used seed 1 and 40 sites per production file. The last two
files were also run separately so their initial results were available
while the sequential driver was still working. Each count below uses
one sample per file. Replays ran the unchanged selection before applying
each surviving edit in scratch. For ambiguous operators the replay tried
each matching location.

| File | Initial rejections | Additional rejections on replay | Equivalent |
|---|---:|---:|---:|
| receipt.lsrk | 36 | 3 | 1 |
| walk.lsrk | 35 | 5 | 0 |
| interim.lsrk | 36 | 1 | 3 |
| canonical_bytes.lsrk | 37 | 3 | 0 |
| canonical.lsrk | 39 | 1 | 0 |
| Total | 183 | 13 | 4 |

There were no timeouts in these samples. The walk tests now distinguish
an absent insert target from an absent update target, reject a removed
key before updating it and check exact capacity. A vacant ID must fail
before the index changes. The interim test asks for work after the last
installation. An empty break-token payload can start in the last two
header words. The byte checks verify minimum header lengths, untouched
output after a short tree header and the absence and presence of a static
position rectangle. [Four edits](mutation-survivors.tsv) preserve the
result. They change a shortcut or one side of a pair of strict overflow
comparisons. The results describe the sampled faults only.

## Merged providers

At 8bececa37 the shared mark reserve helper changed the joined source.
The standalone scene library built in a new archive with RUST_TREE unset
for native64 and wasm32. SHA-256 manifests agreed for 30,218 files before
and after. Lean approved 2,182 of 4,100 sites on each target with 1,918
residual checks. The combined build joined 107 sources defining 2,485
symbols. Lean approved 6,828 of 11,859 sites per target. The 754,318-byte
Wasm module had 1,671 exports and no imports. All 61 layout API paths
occurred once across the group ledgers, including these seven.

The full gate used a fresh Cargo target and `git archive` of 3eaeef543.
The same 30,218-file comparison passed. The runner wrote its evidence in
scratch. The joined digest, all five source files, adapter and oracle
matched the working copy before the report was committed. On Linux
x86-64, rustc 1.100.1 and compiler 2f0700f0, all 195 vector tests and
27 private tests passed native optimization, ASan/UBSan and Pilot. The
standalone Wasm runner matched all 188 inputs. All 66 seeded faults were
rejected on each K test build. The Cargo overlay passed 112 exact-layout
and 67 exact-layout-flex tests with no ignored or failed tests. The
[evidence](evidence.json) includes the host, compiler, Rust version,
digests, rejection payloads and skipped calls. The Apple host branch
has not been run on this machine.

The first sequential driver started before the new regression tests
and ledger were complete. Its final `assert not accepted - documented`
failed on earlier survivors. A fresh `SCENE_MUTATION_JOBS=4 ./check.sh mutate`
in the archive of 3eaeef543 passed with the same joined source digest as
the full gate. All five unchanged copies passed. The driver rejected 39
receipt, 40 walk, 37 interim, 40 byte and 40 canonical mutations in one
run. There were no timeouts. The four remaining edits matched the ledger
exactly, including the duplicate comparison on line 77. All 30,218 file
hashes remained unchanged after this run as well.

## Audit repair on compilers 91ed8193 to 3214567e

Two audits (AUDIT.md, AUDIT-2.md) refuted `receipt.rs` and lowered
`interim.rs` to rung 2. [The response](AUDIT-RESPONSE.md) maps each finding
to its change and check. This section records the evidence gathered for
the repair, on Linux x86-64, rustc 1.100.1 and Exact3 fa6a2bcc. The
compiler changed during the work: the reproductions and the first rerun
used 91ed8193, the sweep's first stage 335a4d45 (Update 6, by the tool
timestamps), and the final confirmation and the final check 3214567e
(Update 7). The final check follows the merge of origin/port/exact3 at
03cc74283.

Inputs. The stock harvest now writes 509 vectors (it was 355 before this
round and 240 at the last merge). The 154 new ones are fresh walks,
absolute boxes, apply_receipt (including stale bases and the scene a
panic leaves) and Geometry::from, harvested in a second pass so that
earlier indices are unchanged. Each of the 152 diff vectors with at most
2,000 rows also runs through the elastic protocol from empty loans. That
replay caught a wrong resume offset (3 of 152 failed), a swapped
direct-flag word (8), a request naming the wrong loan (118) and a
disabled reservation (152) when they were seeded by hand. It did not
catch a request one word short per operation, because doubling hides it.
test_la_scene_request_sizes now requires each request from an empty loan
to be exact.

The 2,000-round generated differential in audit.rs compares stock Rust
and the adapted crate line by line: 1,301,973 cold operations, 1,903
applied receipts and 97 apply panics, with no diff panic.

Mutation sweep. Every kmutate fault of the five files was tried
(`SCENE_MUTATION_MAX` above the count, seed 1) against the quick subsets
in oracle/fault.py. Each surviving fault was then seeded again into a copy
running every vector and test (oracle/confirm.py). The confirmation was
repeated as tests were added; the last run used commit 60feddac3, and a
row survives if any fault with its key survives.

| File | Faults | Refused | Timed out | Survived subset | Keys | Keys surviving all tests |
|---|---:|---:|---:|---:|---:|---:|
| canonical.lsrk | 365 | 321 | 4 | 40 | 36 | 7 |
| canonical_bytes.lsrk | 794 | 692 | 0 | 102 | 97 | 6 |
| interim.lsrk | 367 | 316 | 0 | 51 | 48 | 8 |
| walk.lsrk | 330 | 284 | 2 | 44 | 44 | 4 |
| receipt.lsrk | 1,104 | 894 | 2 | 208 | 187 | 49 |
| Total | 2,960 | 2,507 | 8 | 445 | 412 | 74 |

A timeout counts as a refusal: the mutant did not finish within 600
seconds. Of the 74 keys, 69 are equivalent with a reason in
[the ledger](mutation-survivors.tsv). The other 5 change the u32 overflow
guard of la_scene_page_words, which only a rows loan of more than 8.37
million rows reaches. No K test array can hold that, and the adapter
asserts that the bound is nonzero.

The faults that were killed by the tests added in this round point at
real gaps in the earlier tests:

* Receipt. The shortcut in la_receipt_diff_job_step could read the wrong
  frame, the wrong row word or the wrong edge and skip a child it should
  compare. test_la_scene_shortcut runs crafted diffs twice, with no patch
  table and with a table that names no fragment, which turns the
  shortcut off, and requires the same operations and charges. It covers
  a reused child moved to a new offset, decoy directory words, the new
  root's edges first, a second frame over a cursor index that names a
  row, repeated keys, and a child ID equal to a packed offset. The heap
  is now checked with interleaved pushes and pops against counts, and
  the job words, patch table layout, page bound and every loan edge are
  checked exactly.
* Canonical bytes. Each size guard is checked at its boundary, at offset
  zero and inside a tree, and a short loan must not receive part of the
  patched line-list length.
* Walk and apply. A dirty stack loan, a 14-word geometry loan and a
  Replace that must keep the record's ordinal. The K was right in each
  case; no earlier test would have noticed a Replace loop one word
  longer, which copies the wire op's blank ordinal.
* Canonical. A one-word data loan.

Several equivalences rest on invariants of the callers, not on K alone:
patch tables come only from la_scene_patch_table, an absent option word is
zero, interim rows are installed in reverse, and a paired diff frame has
equal parent keys. The ledger names the invariant on each row.

Weak points. The sweep's first stage used the tests of the time, so a
fault refused then was not rerun later; adding tests cannot revive it.
The quick subsets are a selection. The elastic replay runs K only; its
comparison with stock Rust is through the vectors' bytes and costs, and
through audit.rs for the adapter. macOS arm64 was not run.

The rerun used three confirmation jobs. While it ran, nine hand-seeded
mutants were tested at the same time, so seven heavy processes ran at
once for a few minutes, above the lane's limit of four.

## Third audit repair (2026-12-16, compiler 3214567e)

[The response](AUDIT-RESPONSE.md) maps each finding to its change. This
section records the costs and the evidence on Linux x86-64, rustc 1.100.1
and Exact3 fa6a2bcc, after merging origin/port/exact3 at 31a620780c.

Projection. A diff, a walk and canonicalization used to copy every live
arena fragment into K's loans, 26 or 7 words per ID up to the highest
live ID. With 8.4 million other leaves of node index 255 next to a
two-node tree, the adapted crate refused the diff after 7.7 s at 3.8 GB.
Stock answered in 4.6 s at 2.1 GB, most of it building the arena (the
`ids` mode of audit.rs, `/usr/bin/time`, loaded host). Now the adapter
lends only the fragments the call reaches. The same run takes 2.7–2.8 s
at 2.1 GB for both builds, with canonical bytes and both walks added. The
projection costs a hash set and a sort over the reached IDs. That is
O(t log t) for a tree of t fragments, where Rust does O(t) work for the
diff itself. The renumbering keeps arena order, so K's priority by ID,
and with it the order of operations, is unchanged.

Elastic pages. The page directory's meta and pool were sized up front by
a bound of 2·capacity+1 pool words per row: 513 words for a node index of
128 or more. They now grow on request like the other loans, with K
reserving the most one visit can need: two page records and 1,024 pool
words above the top. A cold diff lends neither. A warm diff grows them
from empty by doubling, as Rust's Pages grows.

Operations in parts. The window cap is a state word, so tests can force
the drain at a few operations; the adapter passes u32::MAX. The adapter
appends each drained block to a spill vector, and the receipt decodes
the spill and then the window. The extra copy is 22 words per operation,
paid only past the cap.

Pending visits. A free list in the pending slots bounds the loan by the
live waiting visits, as Rust's map bounds its entries. Before, a DAG
reached through many paths took a slot per unmatched visit.

Remaining limits. Rows, heap, stack and consumed nodes are single
slices; see AUDIT-RESPONSE.md and BLOCKERS.md.

Checks added: the `ids` mode; two unwind cases with an Insert before the
failing edit (X5); a guard on each of the 23 adapter entries that fails
the audit on a call without K, a per-entry trial withholding K's
answers, and the compiled F2 control; `test_la_scene_drain`,
`test_la_scene_slot_reuse`, `test_la_scene_unwind_insert` and the exact
page-reserve requests in `test_la_scene_request_sizes`; nine more seeds
(84). The sweep and the seeded-fault results are below.
