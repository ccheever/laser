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

## Scheduling the edits

[observed] On 91ed8193 the two implementations agreed on 20 complete
schedules and 40 separate path cases. The oracle resolves real aliases,
checks the record and edit pointers, captures outcomes for application
and rehearsal and reads both files back. Only the absolute scratch
root is normalized. The 50 distinct order and path cases also passed
on native, sanitized native and Pilot. The expanded Wasm suite passed
5,299 calls. The [twelve faults](schedule-faults.json) each had a
separate copy of the controller and test. Every assertion had to fail.

[observed] The [integrated measurements](oracle/integrated.json)
again use 15 alternating triples and 10,000 paired resamples. Each
forest contains five records, twelve edits, a symlink and two missing
identities. Scheduling includes projection, traversal, and real path
resolution. Apply and dry run include scheduling, grouping, both file
decisions, replacements and missing paths. Fixtures, endpoint checks
and final envelope projections are outside the clock.

| Work | Rust / K ms | K change in % | Rust control in % | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|
| 48 schedules | 49.395 / 50.726 | +11.94 [+5.48, +14.67] | +12.46 [+8.62, +24.04] | 3,162,112 / 3,588,096 / 3,145,728 |
| 4 applications | 239.153 / 196.844 | +10.97 [−24.71, +39.69] | +5.50 [−26.14, +44.43] | 3,063,808 / 3,407,872 / 3,063,808 |
| 4 rehearsals | 174.530 / 198.500 | +6.36 [−9.28, +21.63] | −5.35 [−39.56, +27.52] | 3,063,808 / 3,440,640 / 3,047,424 |

[inferred] The scheduling regression coincided with a similar change
in the Rust control. Neither file comparison establishes parity.
Retain Rust. The typed forest currently requires a second JSON encoding
and K allocates four token words per possible input byte. Reuse the
validated input when the decoder lands. Measure time and memory again
before treating projection or storage as the dominant cost.

The three unchanged files from cli/op are in vendor/op. Its JSON
writer refers to a private function in its joined copy of base/text.
The local base_emit forwards to base_encode_scalar from the same
snapshot and translates its short-loan status to the original cursor.

[observed] The first mutation run shared a directory with the benchmark.
Copying a short-lived sibling failed before the sample finished. The
isolated run rejected 27 of 32. The five survivors were rejected after
testing the private emitter at every capacity for a four-byte scalar,
a missing or non-array fixes field, a missing applicability on an edit
with no files and a missing group header. Both completed sample tables
are in the oracle directory.

## Input controller

[observed] The [comparison](input-comparison.json) used 1,000,000
seeded inputs. The selector matched Rust on 187,546 complete arrays
or envelopes, 86,276 objects without an array of findings, 17,449
other values and 708,729 syntax errors. Every JSON error code occurred.
The comparison checked the decoded contents of selected ranges and the
start, line and column of syntax errors. The generator covers repeated
and escaped keys, truncation, malformed UTF-8, deep containers, control
bytes, invalid numbers and trailing data.

[observed] Eighty-four complete handler comparisons include the missing
file, all 41 syntax and shape examples, 20 decisions with both array
and envelope inputs, and exactly 16 MiB and one byte more. Result, text,
findings, commands, artifacts and both files agreed. Ninety additional
tests passed on all three K execution arms, including forty-one selectors,
thirty-nine messages and ten request traces. The Wasm suite made 11,214
calls. All [17 directed faults](input-faults.json) were rejected.
The first replay used a reserved parameter name. It compiled after
renaming that parameter to failure. Adding an invalid-number example
required refreshing the refusal table before the new case could pass.

[inferred] Computing the selector before decoding the records avoids
materializing unrelated parts of the envelope. It still scans selected
values twice and serializes the forest again before enumeration. A future
typed reader must match the Value visitor, including last-key wins,
field order and exact errors. Returning just the first offending token
would lose information. Keep the source file partial.

[observed] The reader rejected 23 of 24 automatic changes. The remaining
one sets the request length to its existing value at 65,536 bytes. The
selector rejected 23 of 24. A sibling array following findings exposed
the last change, which kept extending the selected range after its
closing bracket. The original and changed programs were both rerun.
See [raw samples](oracle/kmutate.tsv) and [retests](oracle/retested.tsv).

[observed] The [handler measurements](oracle/handler.json) cover
read, decode, scheduling, application and envelope construction through
the same run function as the CLI. A missing or malformed input takes
the refusal path. The clock excludes fixture creation and final state
assertions. This comparison still decodes selected fields with serde.
The control runs Rust a second time. Intervals resample the 15 paired
changes 10,000 times. Memory is the largest process RSS for each arm.

| Work | Rust / K ms | K change in % | Rust control in % | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|
| 2 reads at 16 MiB | 34.134 / 39.285 | +7.66 [−9.01, +21.84] | +7.84 [−30.61, +16.84] | 62,128,128 / 62,111,744 / 62,078,976 |
| 32 malformed inputs | 9.202 / 18.922 | +22.86 [−8.18, +141.41] | −31.41 [−51.57, +6.98] | 7,831,552 / 8,404,992 / 7,831,552 |
| 4 applications | 209.790 / 186.505 | −10.05 [−20.36, +17.72] | +12.17 [−29.46, +39.85] | 7,962,624 / 8,585,216 / 7,962,624 |

[inferred] All three intervals include regressions. Differences between
the two Rust runs alone span large changes. Keep Rust for each case.

## Fault isolation

[observed] All 69 directed faults were rejected with the shared
[driver](oracle/batch.py). Each seed changes one statement in a
separately named copy of its controller. One test calls each copy,
and the batch must reject every test with no fuel exhaustion. This
shares the cost of compiling the unchanged modules. Two initial
patterns also matched other statements after combining files. The
driver stopped before seeding either group. The replacement now
includes the previous field read for the command title and the
following operation assignment for standard input. Each pattern
matches once.

## Typed records

[observed] The [second generator](decode-comparison.json) compared
1,000,000 typed forests with the Rust Value visitor. All 499,996 valid
forests and 500,004 refusals agreed. This includes the full u64 range,
nested records, omitted optionals, escaped keys, unknown fields, all
three applicability values and mismatched action shapes. The first 96
cases and four argument lists also ran as K tests on all three arms.
All twelve directed changes were rejected. Wasm checked 11,668 calls.
All 84 handler comparisons passed after connecting the decoder. The
first Rust corpus build failed on a macro array index. Parenthesizing
the expression fixed it.

[observed] K now uses the unchanged diagnostic reader, sends checked
fields in declaration order and lends the original selected JSON to
the operation visitor. The adapter preserves the legacy Value path for
errors, duplicate keys and alternate valid serde encodings. These are
outside the typed generator. Keep the source partial. The [repeat
measurements](oracle/decoded-timing.json) use the preceding protocol.

| Work | Rust / K ms | K change in % | Rust control in % | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|
| 2 reads at 16 MiB | 48.247 / 44.112 | −11.46 [−38.48, +7.73] | −1.62 [−27.66, +6.18] | 62,193,664 / 62,226,432 / 62,177,280 |
| 32 malformed inputs | 12.163 / 18.170 | +41.41 [+12.45, +85.98] | +34.86 [−36.43, +49.92] | 7,897,088 / 8,355,840 / 7,929,856 |
| 4 applications | 134.160 / 127.110 | −4.18 [−28.03, +25.25] | −22.89 [−27.31, +15.63] | 7,962,624 / 8,585,216 / 7,995,392 |

[inferred] The malformed workload stops before decoding. Its regression
cannot be attributed to the new transfer. Application costs remain
unresolved and include extra scratch. A shared projection for traversal
and decoding would avoid a third scan, provided it preserves the exact
operation order. Keep Rust.

[observed] The first automatic decoder sample rejected 22 of 24.
Replacing the exit at the root with false caused a 600-second timeout.
It has no rejection credit. Omitting pool initialization survived
because even a short pool returned the expected failure on a valid
input. A malformed first byte with only 15 words tests the priority
of the capacity check. That case passed on the original program and
failed on the changed one. The final count is 23 rejected, one timeout.

## File names and identities

[observed] On 3214567e the [paired check](file_name-comparison.json)
matched 4,007 lists, 48 file decisions, 20 schedules, 40 path
examples and 84 handler examples. The controls leave filesystem
identity intact. Skipping the K read or replacing the answer with
a different spelling changed all 14 schedules that produced items.

[correctness] The first sweep missed a reversed shift for the high
length byte and an equality on an empty input suffix. A Wasm probe
now supplies an opaque path of 16,777,217 bytes plus a spelling
and checks both prefixes, every copied byte and a guard beyond
the destination. It executes 98 calls including short completions
and empty pairs. The rerun refused 39 of 40 shared changes and
all four client changes. The remaining equality was already
covered by the following short-header test.

[ergonomics] The two offsets are usable as direct input to
xcli_fix_rows. The adapter can preserve the same representation
across the model boundary. Repeated typed materialization still
costs a copy, so inspect that cost in the integrated optimization
pass. The item and outcome stores have their own seams.

The [paired timings](oracle/file_name-timing.json) use 15
triples, alternating the two Rust controls around the adapter.
The changes and 95% bootstrap intervals are calculated from paired
samples. Table times are batch medians. RSS is the largest process
measurement in bytes. A negative change means a faster batch.

| Task | Calls | Rust ms | Adapter ms | Change % [95% interval] | Rust control % [95% interval] | RSS Rust / adapter |
|---|---:|---:|---:|---|---|---|
| rows | 4,007 | 1.778 | 8.923 | +240.47 [+139.49, +652.43] | -1.79 [-42.46, +2.23] | 3,096,576 / 3,571,712 |
| envelope | 4,007 | 57.747 | 68.846 | +32.94 [+17.53, +83.15] | -8.51 [-29.27, +7.42] | 3,932,160 / 4,341,760 |
| schedule | 48 | 121.095 | 136.912 | +17.78 [-17.05, +54.26] | +13.58 [-2.16, +63.04] | 3,145,728 / 3,653,632 |
| apply | 4 | 393.315 | 395.103 | +3.26 [-56.39, +36.87] | -2.92 [-32.86, +26.11] | 3,080,192 / 3,407,872 |
| dry | 4 | 175.293 | 283.664 | +73.73 [+18.37, +209.91] | +11.21 [-2.30, +88.53] | 3,047,424 / 3,407,872 |
| handler | 4 | 623.311 | 411.801 | -19.29 [-50.20, +58.93] | -13.75 [-41.05, +41.38] | 7,979,008 / 8,683,520 |

Rows, envelope projection and rehearsal regressed. The schedule,
apply and complete handler comparisons remain unresolved. Retain
the shipping Rust implementation.

## Requested edits

[observed] The [comparison](asked-comparison.json) matched 4,007
lists, 48 decisions, 20 schedules, 40 path examples and 84 handler
examples. Skipping the open call and replacing its answer with an
empty list both changed all 14 nonempty schedules.

[correctness] The first shared test used offset 11 for a second
file starting at 12. Correcting the fixture let the tests reach
all three arms. Additions after the first sweep cover illegal
levels, closed and invalid states and exact loan capacities.
The second sweep refused 38 of 40 shared changes. At exactly four
order bytes there are no complete rows. At exactly four free bytes
a level fits but the length-prefixed identity cannot. The next
guard handles both cases. All three client changes were refused.
The Wasm replay made 428 calls including failed reservations.

[ergonomics] Keeping the ordinal table immutable lets K expose a
pending edit without lending a mutable reference to the diagnostic
forest. Resolving each link crosses the generated ABI. Measure
batching those reads with their consumers in the integrated pass.

The [paired timings](oracle/asked-timing.json) use 15
triples, alternating the two Rust controls around the adapter.
The changes and 95% bootstrap intervals are calculated from paired
samples. Table times are batch medians. RSS is the largest process
measurement in bytes. A negative change means a faster batch.

| Task | Calls | Rust ms | Adapter ms | Change % [95% interval] | Rust control % [95% interval] | RSS Rust / adapter |
|---|---:|---:|---:|---|---|---|
| schedule | 48 | 135.372 | 176.273 | +33.71 [+16.44, +81.71] | +0.26 [-19.70, +91.48] | 3,129,344 / 3,571,712 |
| apply | 4 | 181.144 | 194.666 | +2.92 [-10.67, +23.60] | -3.43 [-19.10, +29.77] | 3,063,808 / 3,473,408 |
| dry | 4 | 168.687 | 150.801 | -2.21 [-26.39, +24.49] | -1.66 [-34.01, +34.14] | 3,047,424 / 3,391,488 |
| handler | 4 | 197.573 | 162.930 | -6.45 [-14.39, +16.55] | -2.79 [-13.36, +7.98] | 7,913,472 / 8,650,752 |

Scheduling regressed. The other three intervals cross zero. The
unchanged Rust controls also varied substantially. Leave Rust in
place and repeat under lower load before deciding on adoption.

## Item list

[observed] The [comparison](item-comparison.json) matched 4,007
lists, 48 decisions, 20 schedules, 40 path examples and 84 input
examples. Skipping the item index and substituting an empty index
both changed the 14 nonempty results. All 20 schedules retained
their input records and final file contents under those controls.

[correctness] The first shared sweep missed a final zero-length
reason and an empty index filling the final four bytes after
the header. Added both cases. The boundary at used was already
refused by the following four-byte check. The client sweep caught
all four changes. The additional Wasm replay executes 115 calls.

[ergonomics] The generated Rust ABI borrows the 14-field projection
by reference. The initial by-value call failed with E0308. Passing
the reference preserves the source record. The index is four
bytes per edit on both targets. The Rust materialization still
copies fields that could stay borrowed across projections.

The [paired timings](oracle/item-timing.json) use 15
triples, alternating the two Rust controls around the adapter.
The changes and 95% bootstrap intervals are calculated from paired
samples. Table times are batch medians. RSS is the largest process
measurement in bytes. A negative change means a faster batch.

| Task | Calls | Rust ms | Adapter ms | Change % [95% interval] | Rust control % [95% interval] | RSS Rust / adapter |
|---|---:|---:|---:|---|---|---|
| rows | 4,007 | 2.609 | 13.764 | +374.51 [-18.86, +965.91] | -1.09 [-57.00, +79.60] | 3,047,424 / 3,702,784 |
| envelope | 4,007 | 94.272 | 86.385 | -7.01 [-39.74, +74.40] | +6.88 [-62.45, +18.26] | 3,899,392 / 4,243,456 |
| apply | 4 | 188.898 | 218.436 | +16.62 [-11.36, +22.05] | +9.10 [-23.73, +35.32] | 3,014,656 / 3,440,640 |
| dry | 4 | 169.127 | 142.628 | -9.47 [-29.74, +34.25] | +11.55 [-30.70, +22.15] | 3,096,576 / 3,424,256 |
| handler | 4 | 193.907 | 184.516 | -11.06 [-18.49, +11.99] | -17.83 [-24.29, +12.20] | 7,913,472 / 8,601,600 |

The intervals cross zero on every workload and the row median
is much slower. The Rust controls varied widely too. The comparison
remains unresolved. Keep Rust in production.

## One outcome per decided file

[observed] The [comparison](outcome-comparison.json) matched all
4,007 model inputs, 48 file decisions, 20 schedules, 40 paths and
84 input cases. Replacing or skipping the outcome lookup changed
all 48 decision results and 14 nonempty schedules. Neither control
changed the input or the resulting file bytes. An earlier control
reported rehearsal after a real write and tripped the oracle's
unchanged-file assertion. The final substitute is an empty Applied
payload. This preserves the ability to compare the side effects.

K stores six words per decided file and one copy of its payload.
Skipped non-machine edits keep their offsets into the group tail.
A short reserve commits neither the table nor its bytes. K checks
the source phase, tag and reason before writing. Rust retains
foreign allocations and materializes the typed values. The API
uses six explicit words because a shared payload sum cannot cross
the ABI. No additional language change is proposed in this trial.
The three reviewers remain unavailable under the lane brief.

The [paired timings](oracle/outcome-timing.json) use 15
triples, alternating the two Rust controls around the adapter.
The changes and 95% bootstrap intervals are calculated from paired
samples. Table times are batch medians. RSS is the largest process
measurement in bytes. A negative change means a faster batch.

| Task | Calls | Rust ms | Adapter ms | Change % [95% interval] | Rust control % [95% interval] | RSS Rust / adapter |
|---|---:|---:|---:|---|---|---|
| apply | 4 | 94.304 | 109.448 | -7.73 [-21.07, +92.28] | +31.27 [-32.14, +191.32] | 3,031,040 / 3,424,256 |
| dry | 4 | 188.764 | 204.779 | +18.24 [-7.36, +36.37] | +4.89 [-16.01, +62.11] | 3,031,040 / 3,473,408 |
| handler | 4 | 523.309 | 514.792 | -3.27 [-31.45, +36.35] | -4.50 [-35.53, +32.38] | 7,979,008 / 8,765,440 |

All three intervals cross zero. The control also varies substantially.
Keep shipping Rust. On the final item and outcome build 456 replays
passed on all three arms and Wasm made 12,457 calls. The first outcome
sweep missed a stale byte count on tag 2 and an empty skip detail.
The expanded checks rejected both changes, leaving one equivalent
comparison at the end of the suffix. Both client mutations failed.
See [the final log](../shared/fix_outcome-sweep.log).

## Failure detail and write receipt loans

[observed] The [measurement](written-comparison.json) covers all
4,007 lists and the full outcome comparison. Skipping and replacing
reason storage each changed the result on 3,362 lists, with unchanged
artifacts. The written controls changed the artifacts of 2,205 lists.
The control builds mutate only the adapter in scratch.

K checks space for three prefixed fields before the first write.
A revision needs one length and its bytes. Both paths leave the old
end intact when short. The byte count retains all 64 bits on both
targets. The initial sample missed the three high prefix bytes. A
direct check of the private writer now exercises all four with one
six-byte allocation. Testing a private function in its source file
requires naming that file as well as the importer on Update 7.

The [paired timings](oracle/written-timing.json) use 15
triples, alternating the two Rust controls around the adapter.
The changes and 95% bootstrap intervals are calculated from paired
samples. Table times are batch medians. RSS is the largest process
measurement in bytes. A negative change means a faster batch.

| Task | Calls | Rust ms | Adapter ms | Change % [95% interval] | Rust control % [95% interval] | RSS Rust / adapter |
|---|---:|---:|---:|---|---|---|
| rows | 4,007 | 3.861 | 9.984 | +273.47 [+86.91, +370.11] | -63.19 [-77.24, +2.76] | 3,080,192 / 3,719,168 |
| envelope | 4,007 | 73.567 | 87.138 | +18.38 [+4.53, +119.28] | +7.94 [-33.06, +112.40] | 3,981,312 / 4,259,840 |
| handler | 4 | 147.507 | 172.723 | +5.88 [-15.54, +21.89] | -1.39 [-30.26, +13.94] | 7,929,856 / 8,683,520 |

The row and envelope intervals show regressions. The integrated
handler interval includes both signs. The extra ABI calls and repeated
materialization are candidates for a separate profiling pass. Keep the
current language and shipping Rust. No independent review was available.

The final shared sweeps refused all 40 reason faults and all 15 written
faults. Both clients refused all four changes each. The private prefix
test is also executed by the shared driver.

## Typed rows, counts and result constructors

[observed] The [differential check](projection-comparison.json)
matched all 4,007 item lists and 84 handler inputs. The private
record arrays on Update 7 fit small tests. A real row may contain
thousands of items so it retains an interval in the immutable packet.
The same framing represents the ordered member list of a file decision.

The model adapter only constructs foreign values and resolves typed
borrows. Each projection starts with the same independent item
loan. K owns escaping and decoding. This adds a second walk of the
JSON and an event buffer initially twice the JSON length. The
client checks every token against events derived from the Rust
results, including short output. The 524-test build ran 13,081
Wasm calls before an extra one-byte-short check was added.

The [paired timings](oracle/projection-timing.json) use 15
triples, alternating the two Rust controls around the adapter.
The changes and 95% bootstrap intervals are calculated from paired
samples. Table times are batch medians. RSS is the largest process
measurement in bytes. A negative change means a faster batch.

| Task | Calls | Rust ms | Adapter ms | Change % [95% interval] | Rust control % [95% interval] | RSS Rust / adapter |
|---|---:|---:|---:|---|---|---|
| rows | 4,007 | 2.347 | 6.316 | +132.79 [-25.14, +236.42] | -15.78 [-81.91, +61.67] | 3,129,344 / 3,801,088 |
| envelope | 4,007 | 82.605 | 140.484 | +60.24 [+33.98, +192.36] | -16.58 [-45.72, +23.20] | 3,932,160 / 4,358,144 |
| handler | 4 | 185.801 | 179.905 | -0.10 [-23.27, +15.83] | -5.43 [-29.67, +26.81] | 7,946,240 / 8,601,600 |

The envelope regressed. Rows and the integrated handler remain
unresolved. Avoid the second walk by emitting tags alongside the
original projection in a separate optimization pass. No syntax or
language change is needed for that experiment. Keep Rust in place.
Astra, Fable and Neon remain unavailable under the lane instructions.

The row module refused 32 of 36 mutations. All four remaining changes
are equivalent on the public domain. The projection check initially
accepted a skipped capacity test after unquoting. A single byte of
text with room for only the tag and length now catches it. The second
sweep rejected 39 of 40 changes. Tag 13 cannot be emitted by base_pull.
See [the equivalence ledger](../mutation-survivors.tsv).

## Record ranges and file requests

The [controller comparison](controller-comparison.json) matched
4,007 model inputs, 48 decisions, 20 schedules, 40 paths and 84
handler cases. K passed 585 replays on each arm and 13,191 Wasm
calls. The shared sweep refused 39 of 40 changes. The remaining
zero-length range already fails the minimum length guard. No seed
was available for the three forwarding exports.

The two cursors occupy 16 and 12 bytes. Reusing the projection row
also avoids an intermediate Rust vector of group ordinals. Host
storage still backs the typed loan and the reader buffers. The
remaining Rust fallback handles noncanonical diagnostic inputs and
the exact failure strings. No language extension is needed for
either cursor. The lane brief excludes the design panel.

The [paired timings](oracle/controller-timing.json) use 15
triples, alternating the two Rust controls around the adapter.
The changes and 95% bootstrap intervals are calculated from paired
samples. Table times are batch medians. RSS is the largest process
measurement in bytes. A negative change means a faster batch.

| Task | Calls | Rust ms | Adapter ms | Change % [95% interval] | Rust control % [95% interval] | RSS Rust / adapter |
|---|---:|---:|---:|---|---|---|
| schedule | 48 | 104.425 | 116.904 | +11.95 [-1.93, +98.89] | -0.26 [-25.48, +64.69] | 3,112,960 / 3,620,864 |
| apply | 4 | 132.587 | 129.087 | +9.85 [-10.29, +41.30] | +14.17 [-22.81, +27.77] | 3,063,808 / 3,424,256 |
| dry | 4 | 96.871 | 137.435 | +18.63 [-3.77, +36.75] | -8.78 [-29.05, +50.42] | 3,047,424 / 3,506,176 |
| handler | 4 | 269.272 | 258.042 | -8.25 [-38.83, +40.81] | +20.83 [-30.91, +60.60] | 8,060,928 / 8,765,440 |

These measurements do not establish parity. Retain Rust.

## Record compatibility

The old exceptional path reparsed the selected array as a Rust Value
and retried deserialization one root at a time. K now reuses the
operation reader's four-word tape, replaces dead parent indices
with unquoted lengths and walks five-word schema frames. A sorted
scan over decoded names selects the final duplicate. This keeps the
fast path's existing storage layout. The slower path visits keys in
quadratic time in the number of distinct fields. The largest known
record has 13 fields and an unknown name stops the walk. A future
pass could reuse the first parse and avoid initializing a worst-case
tape of four u32 words per input byte. The compatibility path also
reserves two byte buffers of the input length, a 640-word stack and
a growable reply. The 16 MiB input limit still applies.

An initial monolithic walk failed Lean's cutpoint check. Moving the
two nested traversals into named functions made the same loop pass.
A loop span in the diagnostic would help distinguish which guard
needs attention. No language change was needed. Array lengths inside
tagged edit actions and exact-size error buffers each exposed an
incorrect assumption. The directed checks now cover both. The lane
brief excludes external reviews, so all three review seats stay open.

The timing run measured the version before the early short-buffer
check was removed. None of the measured rows exercised that check.
Invalid-record feeds [false], duplicate inserts an earlier non-string
id before the original id, and handler retains the ordinary multi-file
request. The reference runs the unchanged handler in both controls.
Host file effects and adapter allocations count in all three tasks.

The [paired timings](oracle/normalize-timing.json) use 15
triples, alternating the two Rust controls around the adapter.
The changes and 95% bootstrap intervals are calculated from paired
samples. Table times are batch medians. RSS is the largest process
measurement in bytes. A negative change means a faster batch.

| Task | Calls | Rust ms | Adapter ms | Change % [95% interval] | Rust control % [95% interval] | RSS Rust / adapter |
|---|---:|---:|---:|---|---|---|
| invalid-record | 32 | 9.977 | 11.572 | +70.29 [+13.51, +190.74] | +40.64 [-32.55, +178.63] | 7,798,784 / 8,241,152 |
| duplicate | 4 | 280.311 | 171.909 | -7.14 [-33.59, +28.15] | +14.09 [-20.94, +42.24] | 7,962,624 / 8,716,288 |
| handler | 4 | 217.439 | 215.280 | +9.97 [-7.16, +21.45] | -17.90 [-33.54, -6.96] | 7,962,624 / 8,667,136 |

Invalid-record regressed. Both other comparisons remain unresolved.
Keep Rust in place. Profile scratch allocation, parsing and file effects
separately before reconsidering adoption.

The full check matched 4,007 model lists, 48 decisions, 20 schedules,
40 paths, 18 file cases, six replacement tests and 84 handler inputs.
Both million-input generators passed. The 1,334-case compatibility
comparison covered typed success and the ordinal and message on refusal.
The full check passed 614 cases per arm and 13,346 Wasm calls and
refused all 87 directed changes. The expanded run added 57 of the
Rust cases to all three arms and checked every short reply size on
Wasm. The join built 168 sources for native and Wasm.

The initial shape sweep rejected 32 of 40 changes. The expanded
tests rejected 38. Two early returns are equivalent on full buffers.
The normalizer sweep rejected 36 of 40. Varying each scratch length
independently rejected three more. The fourth tests a nonexistent
schema code. See [the equivalences](../mutation-survivors.tsv).
