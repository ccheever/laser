# Core layout response to the independent audit

## Findings from the second audit

The independent review of 72ca79aa7 verified the five complete source
rows and found no new wrong answer. These are the remaining findings
and their regression checks.

* **G1, deepest path.** Insert zero, then each of 32 one-bit keys in
  each half of a slot and generation pair. The replay counts 64
  branches, checks every leaf, both misses and deletion. All 36 tests in
  the enlarged reservation slice passed. Shortening the
  descent to 64 iterations (F8) failed one. The reference map also
  checks the 65 keys in the generated run. For F11, 92,681 times
  92,682 fits in u64. The check replays the checked multiplication
  separately (89 passes), including both sides of the last triangular threshold
  and the last two u32 lengths. The equivalence is in the ledger.
* **G2, discarded answer.** Each instrumented binding gets separate
  runs with a skipped call and a changed successful answer. Changing
  ASCII bytes in the labels must change operation 21 output while
  keeping the recorder successful. This changed 36 rows. A scratch
  adapter that called K with empty inputs and rebuilt the original
  Rust labels failed that assertion. The recorded effects on other
  entries range from changed rows to rejection of an invalid result.
  These probes establish a dependency on each tested answer. They do
  not prove that every bit or every path is used.
* **G3, stock failures.** The check runs all four packages on the
  original tree and the substituted tree on the same machine. It
  compares command, exit, totals, target count and failing names.
  A matching failure still prevents rung 3. The earlier Linux host
  has no retroactive control run.
* **G4, base.** All four vendored base directories are checked
  against snapshot 006 by the repository refresh tool. The check
  records the matching versions and refuses a stale or edited copy.
* **G5, large values.** The adapter passes at most 4,097 input bytes
  per copy and 4,096 per comparison. K retains u64 offsets, line keys,
  counts and collapsed widths. Grid fixtures resume a logical string
  crossing 2^32, checking the final length, repeated empty lines,
  compaction and output bytes. Small and windowed paths both run on
  the generated corpus. The undo cursor, drain and settlement now use
  64-bit lengths. Push and pop cross the old 2^26-chunk limit. These
  are state-boundary tests without a multi-gigabyte allocation.
  Actual allocation failure is still reported. The first window sweep
  missed a full loan, a non-grid final call, exactly 128 entries and
  the poll shape guard. The four targeted faults now fail.

The full Update 4 run matched 883 native records, passed 924 cases
on all replay targets and rejected all 250 targeted mutations. On
18 implementation files the separate kmutate sweep sampled 652 changes,
rejected 629 and matched the ledger on 23 equivalents. The same-host
stock comparison matched the four packages on all 45 test targets
in aggregate. The five original failures still prevent rung 3. The
additional work on the partial modal row is described in REPORT.md.

## First audit and earlier fixes

The audit of 57ddbe47c found wrong answers in font evaluation and
empty grid copying. It also exposed six missed mutations, a quadratic
update path, failure handling gaps and an unreliable compiler receipt.
The review applies to the earlier commit.
The experimental port stays at rung 2 or below.

## Reproduction and scope

Commit e244a4a7e lowered the eight affected source rows while fixes
were pending. Commit 176fd6a6e added the inputs before the production
changes in 2ea809902. The first native replay on macOS arm64 reported
746 passes and seven failures. The six opposite-zero failures here
include ViewportF64. Empty grid copy was the seventh. The original
Linux audit reported five font discrepancies and one copy discrepancy.

The evidence distinguishes answers recorded here from the alternate
target's tie cases. This lane has run the new code on arm64 only.
The generated K join needs no Rust workspace. All implementation and
vendor sources are committed. The Rust tree supplies the comparison,
private accessors and unchanged integration tests. Use the environment
and commands in [README.md](README.md).

## 1. Signed zero in viewport and container bases

`cl_basis` now resolves equal zeros explicitly. On arm64 the smaller
zero is negative and the larger zero is positive. The x86-64 rule from
the audit selects the second zero. The adapter passes that target
choice in bit 16 above the u16 root. Both rules use one K program.
The target choice carries no evaluated value. One NaN dimension
still selects the other dimension.

Operation 8 covers both orders of opposite zeros, equal signs, both
axes, Viewport, ViewportF64 and Container, with an enclosing reciprocal.
`oracle/compare.py` and the K replay ignore sign and payload only for
NaN results in typed floating fields. Every other output, including
each zero sign, is exact. Of 755 committed rows, this Rust run produced
743. The other 12 exercise the x86-64 tie rule on K. A native x86-64
run checks that set directly against Rust.

## 2. Empty grid copy

Operation 9 calls the pinned private `TextCopy::advance` with an empty
string and a grid histogram. K immediately compacts at end of input.
The trace is `[1, 0, 0, 0]`. The test checks step count, bytes, pair
count and collapsed length. The early exit in the public poll can no
longer mask a wrong result from the direct copy function.

## 3. Previously accepted mutations

Each named fault is now in [oracle/mutations.txt](oracle/mutations.txt).
The native mutation runner requires a failing replay case for each
edit. Compilation errors alone do not count.

| Fault | Distinguishing input or check |
|---|---|
| M2, signed-zero pick | Invert Min and Max of opposite signed zero Px operands |
| M9, histogram search | Triangular edges 1, 3 and 6 and a two-word short loan for a one-byte value |
| M11, font cap | 33,554,430 points, below the 33,554,432 clamp |
| M12, select saturation | Widest 2,147,481,086 with zero minimum and neighboring clamp cases |
| M13, huge cell | Point payload 1e20 above the signed conversion range |
| M14, absent option | Absent row with a nonzero reservation length and zero title length |

The per-file sweep uses up to 40 faults in each of the 18 implementation
files. It builds the copied source with its relevant committed vectors
and private guards. It checks source lines, attempted counts, results
and the multiplicity of survivors against
[mutation-survivors.tsv](mutation-survivors.tsv). The first expanded
run found that an invalid font child hid the effect of removing a tag
check. The final fixture supplies a valid child, checks tag 26, then
rejects tag 28 and a unary operand above 65535. Both changes to the
disjunction are also targeted independently. The receipt gives measured
counts for both mutation runs.

## 4. Reservation cost and ownership

The live adapter uses `cl_res_find`, `cl_res_change` and `cl_res_index`.
K compares text only at the matching leaf, decides whether to save the
turn, edits a compressed binary radix tree, recycles nodes and returns
the hold index. At most 64 branch choices cover a slot and generation.
Insertion needs at most one branch and one leaf. The adapter supplies
geometrically growing buffers, retains Rc handles and applies the first
snapshot request. Reading clones an existing handle. Storage follows
the high-water mark. The first changed turn can still copy the map once.
Rust retains diagnostic formatting under the partial state row.

The separate packed interchange functions still read and copy linear
buffers. No live update calls them. Operations 22 and 25 replay the
same Rust state transitions in both formats. Tests cover generation
reuse, short loans, corrupted paths, snapshots and rollback. One million
index operations, starting with 65,536 ordered inserts, matched BTreeMap.
See [research.md](research.md) for 17 paired samples at each of 128,
2,048 and 8,192 inserts per turn, memory and the smaller paths that
regressed.

## 5. Refusals, offsets, spans and provenance

| Finding | Change and verification |
|---|---|
| Histogram state traps | `test_cl_bad_hist_state` replays both corrupt cursors. The copy checks compacted versus distinct counts and available pairs before subtraction or indexing. It returns 3. `test_cl_partial_state` also covers inconsistent partial copies. |
| Grid length and allocation | The previous u32 limit is superseded by G5. The probe checks a refused usize::MAX allocation. Histogram allocation and typed pair growth use try_reserve_exact. Poll clears unpublished work on failure. |
| Keyboard depth overflow | Compare the i64 offset with both interval endpoints before subtracting. `test_cl_extreme_offset` checks both extremes. The direct out-of-domain case now returns the bounded geometric result instead of trapping. |
| Narrowed undo positions | Removal tags 2 and 4 use words 3 and 6 for the high and low halves. Operation 23 transports positions above 2^32 through both pop and retirement. Typed Rust conversion and metadata holds remain in the adapter. |
| Unmerged active spans | The K row sweep coalesces adjacent equal-expiry spans and drops covered spans. Tagged tail links reuse the same scratch loan. The group guard inspects merged links, different expiries and expiration at equality. The Rust differential includes 4,096 generated groups. |
| Compiler identity | The receipt takes K_PIN from the environment, hashes the executable and records rustc --version. It never infers the executable from compiler notes. Both targets run with Update 4 and a single 1 MiB Wasm stack option for replay. |

## Runtime and generated checks

The control recorder uses the original Rust bodies. A second recorder
uses the real substitutions, matches the native rows and checks a fixed
list of adapter bindings. The check injects an early error before each
native call in isolation. The trace must show that skip, omit the
completed call and fail. The combined set covers the live adapter entries and
the standalone track resolver. The Cargo integration uses uninstrumented
bindings. The adapter has no serde decoder or parser derive.

The generator compares ten text and reservation functions on a million
inputs each. It reports the seed, case and input on a mismatch. It
also exercises byte tags, UTF-8 refusals, empty text, line breaks,
controls and scalar boundaries around a 4,096-byte split. Malformed
strings are checked using Rust UTF-8 validation where the typed Rust
API accepts only str. Direct cursor checks use Rust byte slices.
The end-to-end edit and reservation traces use the pinned methods.

## Remaining limits

[coverage.csv](coverage.csv) assigns every Rust file once. The five
complete source rows cover the named algorithms with typed loans.
Twelve source rows still leave driver work in Rust. Thirty-two test
files lack complete K input replay. The current dependency join checks
11 typed calls. Supplying the live job, solver and session state is
still unfinished. The synchronous core driver call remains absent.
The unchanged Cargo failures and stock comparison are recorded in
[REPORT.md](REPORT.md) and [BLOCKERS.md](BLOCKERS.md). The check
preserves the nonzero exit. There is no rung 3 or adoption claim.
