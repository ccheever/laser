# Fields audit response

## Third review at 549c1a092f

I reopened carried.rs at rung 2 while fixing the four issues that
affected it. The other source and replay rows retained their previous
rungs. The current measurements are in REPORT.md. Earlier responses
below describe older versions of the port and its inputs.

### A. Keyframe refusal order

I recorded the three node 7 cases before replacing the reader.
With the old scene_stop, effects replay failed keyframe_39,
keyframe_40 and keyframe_41 in all three arms. The offsets were 2,
NaN and −0.5, each paired with a bad easing. The canonical scene
encoder validates the offset and monotonic order before the stop
easing. I copied motion.lsrk unchanged. The decoder retains its
wire-error precedence.

The original keyframe_anim_row ran in the stock native Rust harness.
It returned the complete message below on all three cases.

```
node 7 keyframe animation wire encoding failed: invalid keyframe stop offset
```

The eleven new keyframe rows in oracle/vectors.tsv preserve raw f32
bits. They include both valid endpoints, a valid cubic curve, invalid
stop and animation curves, and errors at both levels. The K tests
construct the motion document from columns and check the exact return
code, flags and wire or diagnostic. The native overlay compares the
same outputs with the stock rows. Snapshot verification now includes
the other vendored directories as well as base.

### B. Host-dependent zero ties

The new range_max_positive_zero and grid_min_negative_zero tests
failed on the previous K functions. Each now accepts two bits in
unused tag positions, one per order of opposite signed zeros. K
selects the actual bound or spacing. oracle/adapter/zero.rs measures
the host's f64 maximum and f32 minimum on fixed zero operands. It
receives no property values. The first version of this probe reused
the same arguments with their order reversed and gave the wrong
answer for one order in each operation here. Independent calls with
opaque operands fixed the probe. Both signs are checked against the
original Rust functions.

The four mixed-zero rows encode the two answers in operand order
described in README.md. The local probe selects one before the
strict vector comparison. The K-only replay runs both choices for
each mixed pair, and the same-sign rows still have a single answer.
Both native and Wasm use the same source. The generator checks
the actual Rust bounds including signed zero, the sanitized f64,
the five projected form words and authored state. It checks all four
ordered zero pairs for the grid. NaNs alone compare by class.
Testing here used Linux x86-64. The arm64 results from the reviewer
are covered by replay. I did not run a separate macOS build.

### C. Ninth decimal in sanitize_range_value

The Rust range fixture now includes 0 to 1 with step 1e-10 and
value 0.123456789012. The original result has bits 0x3fbf9add3739635f.
N7 changes both factors of 1e9 to 1e8. That edit fails range_17.
The generated check now also supplies one fine-step value per round.

### D. SHA padding and the four-byte window prefix

The SHA vectors use the private Rust digest on lengths 55, 56, 57,
119, 120 and 121. Replay checks the single final loan and the
split after 64 bytes when available. With +71 in the paged block
count, N4 fails site_69 and site_72. A preflight found that the
short replacement string occurred in the shared digest too. I
stopped the first full check while it was waiting on the Cargo
lock and qualified the edit with the data length expression.
The test now changes only the paged reader.

The original window branch supplies answers for row, row/ and row/x.
The middle case holds a present empty suffix at offset four. N11
fails window_1. The three mutations N4, N7 and N11 are all required
negative checks in oracle/check.py. The quick tests use the same
committed inputs and need no Rust tree.

### E. Provider freshness

No fields path appeared in the stale-base ledger. I refreshed all
eight files from snapshot 007 and updated the directory, join list
and coverage note. They matched 006 byte for byte. The other 35
files match their canonical copies, including scene/motion.lsrk.
oracle/snapshots.py enforces the current snapshot and provider
inventory. The lead's staged checkout may omit some upstream files.
In that case the checker requires the committed digest and records
which upstream comparisons could not run.

### F. Verification scope

The update 7 checker reads Laser's version 2 report and requires
a complete entry for the requested file. A missing entry or a test
that did not run cannot count as a refused mutation. I repeated
the sweeps for controls, effects, projection and sites. The five
other implementations retained their update 6 samples because
their K, selected inputs and tests were unchanged. See the per-file
pins and the controls in REPORT.md.

The audit did not exercise a multi-gigabyte document. The capacity
probe and the limitation for an indivisible Markdown block remain
in BLOCKERS.md. No unlimited input claim or rung 3 claim is made.

---

## Review of 7ed7c602af on 15 December 2026

The reviewer reproduced the four rung 2 rows, found no differing test
input and rejected all 13 sampled mutations. Findings 2 and 3 concerned
inferred limits. I checked the limits separately and kept the four
confirmed coverage rows. See REPORT.md for the new measurements and
the remaining limits. The sections below the six responses describe
earlier versions of the adapter.

### 1. Private copy of the Markdown reader

I refreshed entry.lsrk and included stream.lsrk in the standalone
assembly. All 21 private Markdown files compare byte for byte with
their providers at b6a8643bd7. The fields path uses the pieces reader
(op 7). The new op 3 branch has its dependency in both joins.
The snapshot check matches base 006 on every file. The stale-base
ledger named no fields files.

### 2. Input lengths

The minimal repro in BLOCKERS.md verifies both sides of the u32
slice limit with the update 6 native binding. The following changes
reduce the places where that limit is visible.

* The XST reader passes SHA-256 state from page to page. K uses wide
  offsets for record framing, slot selection and lookup. Each path
  has a u32 length in the file. Header and suffix are separate loans.
  The frame test accepts 4,294,967,332 bytes and fails one byte short
  with a maximum-length path. It tests the length computation without
  constructing that record. The generated comparison sends the same
  inputs to Rust, the short reader and the paged reader.
* K sorts bounded runs and merges pages with stable ties. The adapter
  uses at most 1,048,576 rows per input loan. The generator also uses
  tiny pages and compares the full sequence with the Rust result.
* K classifies long literal and bold words and identifies independent
  paragraphs. The comparison covers the five large documents, five
  forced window cases and 39,304 triples of paragraph fragments.
  A full block that cannot be split still has to fit the upstream
  reader's u32 word storage. This part of finding 2 remains open.
  The comparison does not establish equivalence for arbitrarily
  large documents or failed allocations.

### 3. Last merge in the partition fallback

I removed the depth-based success return. The loop explicitly finishes
when the last row has consumed all runs. The former return followed the
merge for bit 31. A nonfinal row can only consume consecutive set bits
starting at bit zero. Reaching bit 31 with that bit set would require
index 0xffffffff, outside any u32-length slice. On the final row,
subtracting the last set bit leaves split zero. I found no input on
which the old guard cut a merge short.

test_ce_fields_binary_partition checks key and rank partitions for
each length from 1 to 33. The publication recheck denies the first
temporary row to exercise the fallback and catches both seeded edits
of its rank decision. No multi-billion-row run was allocated.

### 4. Adapter output use and Keyed

The navigation overlay now stores IDs and keys in flat columns.
The K functions in publication_helpers.lsrk search and edit them.
Rust maintains the external reference types at the slots selected
by K. The navigation probe checks insertion, replacement, bucket
counts, removal and external edits. The shared scene payload
maps are separate and remain Rust-owned.

The default and native checks perturb the actual K result after a
successful call for editor flags, removal order, Markdown output and
fault text. Each comparison must fail. A second control calls K and
returns the stock answer. Traces and equality then pass but the
required sensitivity to the perturbation disappears. See
discard_rejected in both JSON files. This covers the four named
outputs. A return trace alone still cannot establish output use
elsewhere. The worker, library and native checks each require every
observed binding name and reject removing each one separately.

### 5. Sorting time

K now detects ordered and strictly reversed inputs, then uses stable
byte passes for mixed data. Temporary allocation failure selects the
bounded-stack partition code. The 100,000-row mixed sample took
6.91 ms in K and 27.13 ms in Rust on this shared host. The generator
compares every pair, including tied unknown tables. See scaling in
evidence.json and the space costs in research.md.

### 6. Evidence

I ran the complete check on compiler 335a4d45 and reran the affected
groups after adding tests. The full engine command still fails for
the stock fixture and the four separate oracle tests still need Lake.
See REPORT.md for the successes, failures and negative controls.
The three-arm and Wasm replays require the deliberately seeded faults
to fail tests. The nine fresh kmutate sweeps and their retests are
under oracle/mutations. The first pass rejected 346 of 360 changes.
The 14 survivors produced 15 column replays. Ten failed, including
the first comparison with 128 on Markdown line 70 and the alphabet
guard on line 71. The second comparison with 128 on line 70 is
redundant given that alphabet guard. The five equivalent positions
are documented in mutation-survivors.tsv along with the older sides
example. The recheck now matches each exception by column as well
as by file and line.

I checked the nine implementation files for the update 4 forms.
There is no match-arm break, negation of an unsigned variable or
direct byte-literal length read. The Markdown error test reads
MD_ERR before calling md_flatten and has a test that checks the
unchanged arena cursor on that path. The pinned compiler accepted
the field accesses and call results on both targets.

---

## Second review at 3b5476346

### A. Markdown workspace overflow

I reopened carried.rs and recorded the large inputs in 6b3125a50.
Running the first recipe with the previous binding and adapter produced
the following result before the fix.

```
Markdown 6710861 bytes, Rust returned 6710861
called `Result::unwrap()` on an `Err` value: OverflowTrap
```

The previous 640 bytes per input byte plus 16,384 bytes exceeded the
binding's u32 element count. The new reader accepts u32 words and
reports its minimum in words. The adapter grows scratch separately
from output. K copies a single alphanumeric ASCII word directly.
Other inputs take the full piece path.

The regular check compiles oracle/adapter/markdown.rs into the
reference driver and the engine overlay. It compares the entire
output of the driver with the pinned markdown_text body for the
reviewer's 6,710,860, 6,710,861 and 6,710,880 byte inputs, a longer
11,184,811 byte input and a structured document of 6,710,861 bytes.
All five matched. The last uses emphasis delimiters, forcing the
full reader. See oracle/markdown_limits.rs. The ABI still requires
each slice to fit a u32 count and enough host memory for the loan.
The structured reader's minimum and additional piece storage are
described in README.md.

### B. Rust evidence for the 29 entries

The stock engine now runs an extra native test in scratch. It uses
the original boot helper, real column and paint inputs and the private
functions in the pinned source before installing the adapter. All 42
rows are in oracle/vectors.tsv. The check reads the fixture output
from Cargo and rejects any stale answer. The standalone replay and
the lead replay both use the same rows.

| Group | Rust answers and K checks |
|---|---|
| Carried, ten entries | Usage keys, keyboard hints, separator, pointer, refresh, control and dialog results. The command tests check both the byte-pool and interned-ID entries against the observed modal actions. |
| Effects, seven entries | Full shadow wires through both entry points, press flags and float bits, scroll edges, translation and the motion document through the keyframe encoder. |
| Projection, five entries | Numbered slot, property lookup, site declaration, journal length and retained strings in requested order. The journal is empty in this fixture. |
| Sides, two entries | The existing seven Rust traces now also drive the single-row visit and record comparison used by the adapter. |
| Publication, five entries | Each Rust keyed transition checks the patch and membership. The stock plan supplies site facts and a section miss. The absent binding case also checks the control handle. |

The per-entry tests use the compact K representations. The row checks
for an empty journal, a section miss and an absent control are limited
examples. The K suite also exercises positive branches and invalid
loans. Runtime return lists in the evidence are separate from vectors.

### C. Shared map ownership

The original overlay used Rust membership answers and extended whole
maps. Keyed now borrows lower bounds, including nonmatching successors,
and calls ce_keyed_holds before selecting prior state. K computes the
patch for the forward and reverse indexes. For removal the adapter
lends the candidate and uses ce_remove_table_key or ce_remove_rows.
For empty destinations K requests a whole-table transfer. For populated
destinations ce_merge_sides takes one candidate and one incoming row at
a time. Diff uses ce_fields_record_equal and ce_fields_side_visit on
the actual generated schema. The Rust overlay still owns the public
BTreeMap and BTreeSet storage, supplies ranges and bucket sizes and
applies the returned edits. Other projection groups access and mutate
those same maps. The compact K stores are tested at rung 2.

My initial overlay rebuilt empty destinations and changed row addresses.
The original structural_rows_move_whole_tables_into_empty_destinations
test failed with “rebuilt the text table”. Restoring the K transfer
decision preserves the original map allocation. The original test
passed after that change. The K tests exercise skip, transfer and
merge, including an empty incoming table.

### D. Bypassing K

The audit observed 17 worker, 25 default library and 37 native
library returns. The check requires those names plus the new map
calls and native probe entries. It removes each required name from
a successful trace and verifies rejection. On 91ed8193 that covered
all 20 worker, 29 default library and 47 native library names. The live
negative runs bypass every binding or supply stock answers to four
comparisons. The extra native adapter test also checks its printed
rows against the stock answers. See oracle/adapter/probes.py and
oracle/native.py. Return traces detect a missing call. They cannot
prove that the caller uses every returned word.

### E. Integration status

The full check retains each command's own exit, counts and diagnostic.
A stock fixture failure still fails the command. The remaining targets
run separately after a Cargo failure. See REPORT.md and BLOCKERS.md
for the results on this machine.

### F. Accepted mutations

The seeded checks include M3 at 1e16 and its adjacent floats, M10 at
seven, eight and nine visible layers, and M11 at adjacent f32 values
on either side of the press threshold. M13 preserves the result because
the writer advances in groups of three from offset one. Its entry is
in mutation-survivors.tsv.

The Markdown reader, native words, schema common, scene types and
reorder payload were refreshed from the integration checkout at
49a000de2. The new ASCII dependency comes from base snapshot 006.
The check compares all vendored base files with the latest snapshot.

## First review at aa1a78cb3

The audit ran at aa1a78cb3. I marked the three affected source rows
partial before repairing them. The video test remained replayed. The
new vectors were committed in 8afea4982 before the fixes. With the old
implementations the three K arms failed the following tests.

| Finding | Reproduction | Change and regression check |
|---|---|---|
| 1. Markdown | md_6, md_7, md_8, md_9, md_13, md_21 | Replaced the private reader with the upstream Markdown files. Removed the separate Unicode override. All six cases from the audit and fourteen additional inputs now have original Rust answers in vectors.tsv. The longest URL needs more than the old 32 KiB replay buffer. The K replay uses 64 KiB. Production retries with larger storage. |
| 2. Grid spacing | points_0 and points_1 | Choose the column gap on equality. The extracted Rust gap closure is run with actual Points values. The replay compares the f32 word for both operand orders and for equal signs. |
| 3. Range maximum | range_9, range_10 and negative_zero_bound | Choose the lower bound on equality. The replay checks the f64 words on text and typed inputs and the f32 word in the resulting form control. Both zero signs remain significant. |
| 4. Gap ordinal | ordinal_0 and projection_bounds | Use a wrapping increment of the parsed u64. The original key branch is compiled with release overflow behavior. The maximum now yields a gap of zero. The debug adapter raises the addition overflow for that sentinel. The cases include the preceding value, a value crossing 32 bits, an explicit plus and a parse overflow. |
| 5. Glass limit | The audit's 1000 substitution passed the previous replay. | Added explicit and automatic spacing inputs at 1001, 9999, 10000 and above. The full check substitutes the audit's lower clamp and requires a failed assertion. |
| 6. Scaling | Reversed offsets and removal keys at six doubling sizes | In-place heap sorting detects duplicate XST keys and enables binary search. Stable binary partitions order removals by schema rank and key with 32 counts and no per-row scratch. The generated comparison inspects every index and sorted pair. See evidence.json for both elapsed times in nanoseconds. |
| 7. Skipping K | Stock Rust answers passed equality checks. | The generated binding reports successful returns in Cargo test output. The library gate requires calls for video and SHA-256, for the additional fault, sort, editor and Markdown comparisons and, under native flags, for material. One negative run returns early from every binding. A second supplies stock answers for all four additional comparisons. Equality passes in that control but the required calls are missing. |

## Reproduction

Run `./check.sh` with the variables in README.md. Use
`./check.sh quick markdown`, `effects`, `controls`, `projection`,
`publication` or `sites` for the focused K cases. All required
answers are in the checkout. Only the Rust differential and integration
steps read RUST_TREE. The regular and missing-tree builds produced
identical source, archive and Wasm SHA-256 values. Every vendored
base file is checked against snapshot 006. The refreshed upstream dependencies
identified by the reviewer are documented in research.md.

The generator runs one million seeded rounds. Each round compares
the keyboard record, window key, Debug float, Markdown text, XST
result and error, date and time bounds, range bounds, progress,
video source scheme, native payload, navigation, policy and image words,
settings shortcut and direct bytecode literal. The driver also checks
every scalar for whitespace, all 256 XST kind bytes, deep delimiters
and a large multiline document. The executable exits at the first
difference. The fixed cases are independently replayed in Wasm.

## Mutation replay

The first review’s nine-file sweep sampled 360 changes. The initial run rejected
344. The remaining 16 changes gave 18 trials when replayed at every
matching column. The added tests reject all six publication mutations,
all three site mutations and all five projection mutations.

* Publication checks exact and short diagnostics, reason validation,
  removal of stale key data, and short binding storage.
* Site checks a descending pair, a truncated lookup row and the two
  independent upper limits on the file index.
* Projection checks an absent session despite valid slots, a decimal
  point without output space, short text storage and invalid pool spans.

The two remaining changes are equivalent for the reasons in
mutation-survivors.tsv. The first keyboard loop cannot start a step
at the end of the chord. Rendering a node ID always emits at least one
digit or reports failure. The earlier samples are available in the branch history. Under compiler 9d7587d8 the updated Markdown
file rejected all 40 new trials. That run retained the original samples from the other eight files. I reran all 18 candidate positions
under both 9d7587d8 and 91ed8193. Only those two equivalents remained in the earlier sweep.

## Ownership and scope

K owns decoding, formatting, comparisons, edit choices and ordering.
The adapter borrows session and schema data, supplies storage and applies
returned edits. The existing plan and projection owners provide the clip
and classification results. No serde derive, host service or Rust sorting
implementation was added to a ported body. The original sort in the
test-only control supplies a reference answer.

The installation check inspects adapter bodies for delegation, including
bodies compiled out of a particular product. Only the returned symbol
lists are runtime observations. The extra test runs alongside the
unchanged unit tests and is counted separately. No new run promotes
this group to rung 3 while the stock contract and Lake failures persist.
See REPORT.md for the run totals and BLOCKERS.md for the failures.
