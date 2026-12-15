# Applying diagnostic edits

**Type** Research

**Status** Draft

Compare the original projection functions with K over identical inputs,
including the model test's generated lists before and after each shuffle.
Compare order, first path spelling, record identity, data, diagnostics
and every count. The grouping key includes the full outcome. Check
empty input, alias paths, conflicting reasons, byte lengths above 32
bits and stale revisions. A short loan cannot publish any row.

For file replacement, trace requests and compare the original and final
bytes, permissions, file identity and every cleanup path. Include the
race between preparing a copy and checking the input again. A dry run
must exercise the copy and sync operations. It cannot rename. A refusal
on one file must not cancel independent work on a later file.

Measure the grouping step and the integrated file path separately.
Report time distributions, matched control runs and peak resident
memory. Retain Rust on regressions and unresolved comparisons. The lane
brief leaves the three design review seats open.

## Row projections

[observed] We used the two thousand lists and both orderings of the
original model test. The harness appends its driver to the unmodified
test file to reuse its private generator. Two extra cases exercise the
component comparison, inconsistent revisions and counts, escaping,
and different reasons on one path. The native comparison checked all
4,002 complete projections and refused a byte less in each case. The
38 stored vectors passed on all three arms. Wasm checked 684 calls
including zero, short and exact capacities and a missing work word.

[inferred] Returning the member indices instead of copying the records
makes the pointer identity test meaningful. The linear scan for the
earliest matching row has quadratic worst case cost, as in the Rust
source. The adapter also packs the loan anew for each separate query.
Compare this cost before choosing whether to keep a single prepared
loan across all the projections of one invocation.

## Findings and remedies

[observed] Five more lists cover command order, duplicate arguments
with equal and different applicability, different titles and edit
payloads, all revisions equal to the stale detail, a later unequal
revision and paths with different components. K now decides all
seven projections. The harness compared all 4,007 lists through the
raw call and through the typed adapter. It compared every command,
message, applicability, range source, fix source and item index and
the result bytes, alongside the rows, counts, text and artifacts.

[observed] The suite rejected all 18 directed faults. The automatic
sample of 48 rejected 42 at first. Testing a null reference against
an empty string, an invalid outcome tag, short JSON fragments and
partial matches of a diagnostic id rejected the other six. The
[initial table](oracle/kmutate.tsv) and [second run](oracle/retested.tsv)
keep both results.

[observed] The [first timing](oracle/initial.json) uses 15 alternating
triples and 10,000 paired bootstrap resamples. Each child recreates
the same 4,007 inputs. The clock covers the named projections and
destruction of their results. The generator and the outer envelope
are excluded. The two Rust columns represent runs of the source code
with optimizations and no cross-crate LTO. The adapter includes packing,
K computation and rebuilding the typed values. A table entry gives
the independent median times and paired changes with 95% intervals.

| Projection | Rust / K ms | K change in % | Rust control in % | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|
| rows | 1.627 / 10.838 | +216.17 [+59.49, +959.89] | +30.66 [−37.61, +128.81] | 3,112,960 / 3,686,400 / 3,080,192 |
| result, text, findings, next and artifacts | 55.464 / 64.143 | +15.28 [+1.47, +58.85] | −36.81 [−39.46, −8.09] | 3,915,776 / 4,161,536 / 3,981,312 |

[inferred] Both intervals show regressions. The control also moved
substantially. Each separate projection rebuilds a complete item loan
and matches the rows again. One owner could retain that loan and its
index until publication. Keep Rust. Measure a single pass and the
integrated file path before assessing adoption.

## Atomic replacement

[observed] Eighteen real directory cases compared the final bytes,
mode, failure variant and text, pre-existing siblings and the sibling
passed to the finish action. Only the process id in that name was
normalized. Both builds passed the six original tests on macOS.
Twelve injected traces include interrupted, short and zero writes,
copy, sync and finish failure, best-effort ownership and a second
failure while cleaning up. APFS refused a malformed filename before
either implementation could run. A Wasm probe covers the lossy name
conversion on those bytes.

[observed] A change to stop after 999 collisions initially passed
the trace because it checked only the final error. The replay now checks
the exact attempt count. Four of 32 automatic samples survived the
first run. New probes for short and exact output and cleared operands
rejected three of them. The remaining change immediately reaches
the same permission request. See [the guard](mutation-survivors.tsv).

[observed] The [paired measurements](oracle/replace.json) use 15
alternating triples of optimized binaries. Each process times 16 calls
on 14-byte inputs with alternating modes 0400 and 0640. Time includes
exclusive creation, copy, sync and revision checking. Setup and checks
of contents, permissions and directory entries are outside the clock.
The changes use the median of paired ratios, which can differ in sign
from the ratio of the two medians. Intervals use 10,000 resamples.

| Finish | Rust / K ms per 16 | K change in % | Rust control in % | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|
| rename | 1090.647 / 1051.707 | +15.31 [−27.46, +27.02] | −3.54 [−28.52, +47.62] | 2,932,736 / 2,916,352 / 2,932,736 |
| rehearse | 912.129 / 893.344 | +2.91 [−15.71, +27.52] | +3.80 [−20.31, +57.71] | 2,932,736 / 2,916,352 / 2,949,120 |

[inferred] The intervals admit substantial slowdowns. Both comparisons
remain unresolved. Measure the integrated file path separately and keep
shipping Rust. Request and completion work with ordinary loans. A
tagged request carrying its operands would remove the manual word
layout. Keep the existing ABI until a typed version can express both
progress and refusal without increasing the per-write cost.

## File controller

[observed] Forty-eight outcomes matched the original private decide
function and its directory effects. These include a directory, dangling
link, FIFO, socket, hard links, an absent file, inconsistent revisions,
invalid and overlapping ranges, repeated insertions, alias spellings,
duplicate edits, empty and invalid UTF-8 contents, and padding boundaries
for the revision digest. The tests use the actual host entries. Replayed
traces also check the request before each effect, including the choice
between replacing and rehearsing. The Wasm checks inject devices,
non-Unix link behavior, a maximum link count, short loans, missing
reads, an I/O failure and a stale revision at finish.

[inferred] The input retains byte positions wider than the slice index.
The planner must format even an impossible end of 18446744073709551615
without truncating it to the platform index size. A reused diagnostic
owner avoids implementing this check a second time. Host allocation
still grows all four scratch loans together. Measure the cost on large
files and separate their growth before adopting a default capacity.

[observed] The [directed comparison](decision-faults.json) rejected
twelve changes. The initial sample rejected 21 of 24. The expanded
replay also checks every truncated prefix of a replacement's two
64-bit offsets and the first unwritten node when there is no space
for replacement text. It rejected two more. At line 26 the subsequent
append checks the same sticky error and returns zero before allocating
a node. The initial sample and rerun are both in the oracle directory.
