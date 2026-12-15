# Fields audit response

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
base file is checked against snapshot 006. The other unchanged upstream
dependencies identified by the reviewer are documented in research.md.

The generator runs one million seeded rounds. Each round compares
the keyboard record, window key, Debug float, Markdown text, XST
result and error, date and time bounds, range bounds, progress,
video source scheme, native payload, navigation, policy and image words,
settings shortcut and direct bytecode literal. The driver also checks
every scalar for whitespace, all 256 XST kind bytes, deep delimiters
and a large multiline document. The executable exits at the first
difference. The fixed cases are independently replayed in Wasm.

## Mutation replay

The new nine-file sweep sampled 360 changes. The initial run rejected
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
are in oracle/mutations. The final projection assertions were rerun
in isolation on all three arms and Wasm after the default suite had
already run that group.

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
