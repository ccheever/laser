# Fields audit response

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
digit or reports failure. The archived TSV files and column replays
are in oracle/mutations. Under compiler 9d7587d8 the updated Markdown
file rejected all 40 new trials. The eight unchanged implementations
retain their original samples. I reran all 18 candidate positions
under both 9d7587d8 and 91ed8193. Only the two equivalents remain.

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
