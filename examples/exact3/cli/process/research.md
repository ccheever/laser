# Terminal rendering

The [paired comparison](oracle/render-timing.json) covers the Rust
render::envelope function and the same call through K. It includes
all adapter allocations and copying. Each row summarizes 15 triples,
each with 24 calls, alternating the order of two runs of the shipping
Rust function around one K run. Intervals bootstrap the median paired
percentage change. RSS is the maximum across fresh processes in bytes.

| Input | Rust µs | Adapter µs | Change % [95% interval] | Control % [95% interval] | Rust / adapter RSS |
|---|---:|---:|---|---|---|
| Terminal without findings | 80.79 | 55.08 | −31.22 [−39.88, −28.01] | −1.29 [−16.08, +31.01] | 7,094,272 / 7,012,352 |
| Nested diagnostics | 132.75 | 420.29 | +231.78 [+201.48, +346.02] | −2.26 [−13.90, +15.90] | 7,438,336 / 7,487,488 |

The first batch has two next commands, including an apostrophe,
non-ASCII text and an empty word. The second adds artifacts, an
internal error and its nested output failure. Both vary receipt
values and exit codes. A tool-wide timing still needs the integrated
process. The diagnostic path regresses. Keep Rust in place.

The adapter borrows the fields and lends byte buffers. The initial
diagnostic scratch is 32,768 u64 and 131,072 bytes. K materializes
typed diagnostic JSON and parses it into the provider's tree, and
loads the immutable catalog for each nonempty set of findings.
A profiling pass should separate repeated ingestion from allocation
and formatting. A persistent read-only catalog and a direct typed
tree loader could eliminate work without relaxing loan boundaries.
The input Value writer uses the same iterative stack as the record
writer. The contract admits the full u64 range, negative zero,
floats, objects and arrays. No new language extension was required.
The lane excludes reviewers. Independent review remains open.
