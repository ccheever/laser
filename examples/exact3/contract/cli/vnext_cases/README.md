# vNext syntax and edit cases

Source the lane environment and run `./check.sh` here. The
[observer](../corpus_cases/README.md) runs each original test in
a separate process. The four failing tests fail in the stock
Cargo run as well. Three separate probes exercise seven media and
app calls, twelve app inputs and one chrome input after early exits.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| it/llp1259.rs | 6 | 20 | 0 |
| it/llp1261.rs | 3 | 10 | 0 |
| vnext/llp1223_001.rs | 5 | 37 | 2 |
| vnext/llp1223_002.rs | 4 | 53 | 0 |
| vnext/llp1223_003.rs | 5 | 49 | 1 |
| vnext/main.rs | 7 | 291 | 1 |
| Total | 30 | 460 | 4 |

Both targets scan 480 inputs and round trip 62 encoded plans.
The 199 additional checks cover 160 result records, six warnings,
ten JSON documents, eight queries, seven formatter results, two
original repair ranges and six file rewrites. A rewrite is replayed
as one replacement between the longest common prefix and remaining
common suffix. K applies the range and compares all output bytes.
Rust selects the original edits and runs the compiler, CST builder,
formatter, preview commands and test assertions. Temporary preview
roots are normalized before hashing.

The negative checks independently change tokenization, plan encoding,
repair byte comparison, JSON acceptance and UTF-8 length validation.
