# Navigation projection

The first navigation build used a grouped edit argument for the two
order buffers. The compiler reported `[LSR0105] argument order of
ah_nav_covered: expected MutSlice[u32], found Slice[u32]`. Give each
buffer its own edit qualifier. The first K replay used the reserved
identifier out and failed with LSR0002. Naming it output_size fixed it.

The adapter substitutes the seven entries_delta functions and keeps
the Rust row layout. Its first hostless run passed 65 tests with one
ignored. The recorders then forwarded the tests' direct calls to the
unchanged Rust functions and added a boundary generator. That pass
had 66 successes. The 502 calls cover 143 encoded frames with the
Back predicate, 140 decoder inputs, 132 occlusion decisions, 80
incoming transitions and seven snapshot extractions. All matched in
three-arm replay. Raw float payloads survive the wire, including NaNs
and negative zero. As in Rust, the placeholder flag is recomputed from
the visit. Trailing bytes, unknown bits and padding are accepted.

## Selection and membership boundaries

The initial mechanical wire sample refused 63 of 64 edits. A Rust
slice of whole EntryDeltaRow values could not expose omission of the
five-word loan check. Additional K cases exercise truncated rows,
all five independent scratch capacities and failure before publishing.

The first projection sample refused 55 of 64. Two uncovered cases
involved the selection of a positive-width sibling in the same outlet
when the newly visible entry has zero width. The cfg-specific selection
rules need both native and portable traces. The scene validator admits
columns 0 through 3 and presentations 0 through 4, so a separate K loan
checks 255 and 256 directly at the conversion boundary. These tests are
kept separate from the Rust answers.

## Repeated visits

Snapshot::covered_entry_roots first inserts entries by visit into a
Rust map. An earlier row with the same visit disappears, even when it
names a different node. Keeping both rows in the K scene loan could
expose an extra incoming root. The correction borrows the unchanged
scene/presented_stack.lsrk index, using the existing partition and
effect arrays before the scene walk. For each original row the order
loan records the index of the last matching visit plus one. Only that
occurrence enters the coverage walk. Both before and after the pop,
these arrays can be reused when no further duplicate checks need them.

In the first version, passing sliced work arrays to a lookup in the
coverage loop failed the Lean cutpoint check. Splitting out the lookup
alone also failed. A forward scan for later equal keys passed but added
a quadratic walk. Filling the last-occurrence table first built for
both targets. The two Rust cases reverse the two rows with the same
visit. The input order remains observable in their output flags.

## Differential expansion

The expanded corpus has 566 calls. It adds a second selection of the
secondary-tab root test, native and portable range boundaries, repeated
visits, non-finite widths and a second visible rectangle for the same
column. The recorder observed 144 encodes, 143 decodes, 132 occlusion
comparisons, 100 incoming transitions and 47 extractions. The caller
retains a typed row, while K owns selection, conversion, reordering,
membership and publication. Three-arm replay passed the full corpus.
Direct Wasm execution compared all 566 outputs, including raw float
bits, output sizes and adjacent bytes.

The initial four-row timing run used a generated ABI. For nine pairs of
100,000 calls after a warm-up, the medians were 6.706 ms Rust and
3.718 ms K. The checksum was 300000 in every pair. K reuses a 160-byte
output array. Rust produces an owned vector on every decode. This
difference in ownership matters and the isolated result gives no
whole-session performance guarantee. See [samples](oracle/bench.tsv).

## Selection and column mask regression cases

After adding the visit index, another 64-edit projection sample
refused 59 edits. One case used 256 as an invalid presentation. Its
bit shifted exactly into the selection flag, so the wrong result was
indistinguishable from the expected one. The conversion test now uses
512 for presentation and 256 for column. In the Rust corpus, discarded
and placeholder siblings with positive widths cannot hide another row.
Only column numbers below eight participate in the hidden mask. Three
additional cases distinguish unselected, zero node and outgoing node
from an eligible incoming row. Each of the five individual edits now
fails the navigation replay.

The two configurations add twenty incoming calls to the 566 above.
All 586 calls also matched when run directly on the joined Wasm graph.
Native capture passed 67 tests with one JVM case ignored. The alternate
secondary-tab root and portable selection runs each passed one test.
The JVM and structural checks in predictive_back and the tab_bar
session tests remain outside complete per-file replay. The incoming
and tab_back files each have one test. Their direct calls are recorded
and the latter runs with the feature both off and on.

Both archived mechanical samples now refuse 64 edits out of 64.
These are samples. They do not exhaust the possible edits. The
navigation-only graph has 337 Lean approvals among 610 sites for
both targets. The other 273 checks remain live at runtime. The
joined graph, including both field and navigation code, has 507
approvals and 345 residual sites on each target.

## Owned output timing plan

Repeat the four-row trial on the indexed graph. Keep nine rounds of
100,000 calls after a warm-up. Measure the Rust decoder twice as a
noise control, the K decoder on reused storage and the adapter returning
an owned vector with the same type as Rust. Reverse the order on odd
rounds. Report the median of each series and the range of paired ratios.
Count allocator bytes for each path. The adapter against the first Rust
series is the ownership-matched comparison. The raw K series isolates
the cost of providing storage to K. No shipping decision follows from
a short run on a shared host.

## Whole stacks

The native stress harness also generates stacks of one to sixteen rows.
Visit keys, node IDs, order and outlet may repeat. Rows include pending
roots, disjoint and hidden columns, guard bits, stale incoming flags,
placeholders and modal groups. A subset of the visits retires together.
The reference is the pinned predictive_back_enabled and mark_back_incoming.
The test compares both the predicate and all five words of every row
after publication. In 100,000 trials, 89,780 stacks enabled the Back
predicate and 13,912 produced at least one incoming row. Both answers
matched on every trial. This additional check runs on native only.

## Owned output results

[The nine rounds](oracle/bench-owned.tsv) gave medians of 3.604 ms
for Rust, 6.139 ms for the adapter, 1.918 ms for direct K and 3.642 ms
for the Rust control. The paired adapter to Rust ratios ranged from
1.56 to 1.77 with median 1.71. The repeat to Rust ratios ranged from
0.91 to 1.58. Each loop gave checksum 300000. Rust allocated 160 bytes
per call. The adapter allocated 320 for the five-word scratch and
returned vector together. Direct K reused 160 bytes and registered
zero Rust allocator bytes. The counter sees only the Rust allocator.
Timing includes its instrumentation. The adapter was slower in every
pair. The direct result illustrates the cost of the different output
contracts. The noise control varied substantially and these samples
cannot establish whole-app performance.
