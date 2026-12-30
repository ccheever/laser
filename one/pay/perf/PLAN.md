# Frozen runtime pilot

The incumbent was copied at `1afd6f87a0488a0246097288595000ec3242b6ff`
before edits. Its manual `plain_end` body is unchanged. A public `probe`
edge returns the length for `start > len`, then calls that body. The
[corrected baseline](baseline-corrected.json) and all its
[raw pairs](baseline-corrected-pairs.jsonl) use the corrected `size_t` ABI
and an independently built duplicate. The initial defective-ABI and copied
control runs were discarded. Repetitions were increased using initial pilot
variance before candidate comparisons. This introduction's links and status
were repaired after measurement; the original document SHA-256 remains in
[prepared.json](prepared.json). The frozen rules below are unchanged.

The frozen estimand is the median of 41 paired per-block time-per-call
ratios, with three unrecorded warm-up blocks. A fixed-seed shuffle interleaves
all arms in each block in one process. Timers use thread CPU time. Every arm
uses the same repetitions and corpus; successful decoding, failure class,
input immutability and document cleanup are correctness prerequisites.
The scanner has an independent Python first-match oracle. Full-reader
semantic validation and proof/call-path qualification are separate inputs;
timing does not qualify them.

Bootstrap 10,000 paired blocks with seed 370001; use linear empirical
2.5/97.5 percentiles of the resampled medians. The duplicate incumbent sets
each workload's minimum worthwhile margin to `max(3%, quantile95(abs(copy /
incumbent - 1)))`. A win requires the candidate/manual upper 95% ratio below
`1 - margin` on every primary. Ratios crossing one establish no parity.
An inspected tie requires equivalent emitted work, layouts, allocations and
surrounding costs. Checked16 is the sole adoption contender; checked32 is
exploratory, and a declared or detected fallback is excluded. Unknown selected
body or failed correctness validation blocks timing. Ordinary Rust readers
supply product context, not proof-matched adoption evidence.

| Primary | Cases or bytes | Fixed repetitions per arm/block |
| --- | ---: | ---: |
| scan short | 228 cases, lengths 0,7,15,16,17,31,32,33 | 40,000 |
| scan long absent | 8 cases, lengths 256,4096 | 40,000 |
| scan boundaries | 432 cases, lengths 15,16,17,31,32,33,64 | 25,000 |
| parse/end posts | 1,052,114 bytes | 16 |
| parse/end prose | 1,049,869 bytes | 16 |
| parse/end small | 202 bytes | 80,000 |

Scanner starts are 0,1,7,15 when legal. Cases include no match, first/last
match, quote/backslash/zero/31, matches on either side of 16/32-byte boundaries
and earlier matches before a nonzero start. More than one matching byte makes
a last-match error visible. Bytes before the start are deliberately ignored.
The JSON corpora come from the existing fixed-seed generator, with exact hashes
recorded. Full parse includes `json_end` every iteration. Informational invalid
control, invalid escape and truncated-string workloads have 13,14,4098 bytes
and 500,000,500,000,50,000 repetitions. They must retain failure classification,
although numerical Rust/Laser reason codes differ.

The JSON task allows texts up to 256 MB and asks that a 1 MB document parse
within 100 ms; it does not define a byte convention for MB. Its existing
fixture generator targets `1 << 20`, then overshoots to finish each document.
The exact sizes above are near-MiB workloads, not an exact 1 MB threshold test.
No maximum-size test follows from them.

Arms: frozen incumbent and duplicate, generated manual, scalar, checked16,
qualified checked32 if supported, ordinary optimized Rust scalar and explicit
ARM64 NEON scanner. Full-reader context includes original and tuned Rust.
Laser uses the ordinary build path, no `--whole`, with the same output flags
for baseline and candidates. Rust uses edition 2024, opt-level 3, one codegen
unit, fat LTO and panic abort. Preserve compiler versions, source/artifact
hashes, actual compiled-body checks and diagnostics. No source rewrite occurs
after measuring a variant without identifying a new run.

Report dynamic allocations and peak/live retained heap on separately
instrumented builds; never time the counter instrumentation. Also report five
whole-process memory runs, their baseline/delta limits, library bytes and
retained scanner/caller symbol intervals. The scanner allocates nothing by
construction; confirm scoped measurements rather than assigning all process
memory to it. Keep arbitrary untrusted-pointer behavior outside the shared
valid-slice ABI domain.
