# Grid port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] The stock grid suite at fa6a2bcc passed 64 tests with one ignored
in debug. The first differential slice harvests bracket names and raw words
from the pinned fixtures. All 127 identifiers matched, including reserved words,
an empty string, non-ASCII and seeded punctuation. Lean approved 12/12 sites.
The seed accepting a missing initial character failed the replay.

[inferred] For the named lines section measure a complete repeat-template
parse, negative occurrence lookup, named span resolution and destruction on
each iteration. Compare matched optimized Rust (the shipping implementation)
and K including adapter copies. Alternate dispatch order over 15 paired
samples after warmup. Record the median paired change and ranks 4 and 12,
a Rust repeat control, output equality and peak process RSS. A noisy tie
cannot establish adoption. Keep the solver in Rust.

[inferred] Also measure the dependent named edit with the same ordering
and interval. Use the block fixture's 8 and 64 item trees, build each tree,
solve, hit the cache, resolve the end line, write and solve again. Check
canonical results and include owner destruction. Only named lines cross
the K boundary. This comparison cannot isolate the cost of a future K solver.

## Implementation and evidence

[observed] The earlier [placement experiment](../../../../llp/0040-exact3-port.research.md#grid-placement)
kept tokenization, maps and repeat expansion in Rust. The new owner uses a
growing hash index with byte comparisons on collisions, a byte arena and
doubly linked occurrences per name. Appending a new maximum and discarding
the same line both inspect one tail. Merging may walk back through several
nodes, so adversarial interleavings can be quadratic. Area validation builds
bounds and counts once per axis and checks each rectangle. Cloning and
merging use a checked transient snapshot because separate native owners
cannot lend each other their arenas. Debug sorts an index in K.

[observed] The original directory and graph examples demonstrate single-owner
arenas and prepublication failure. No code from those examples is linked.
The parser adapts the signed overflow and token rules of the earlier grid
trial. Integer parsing and UTF-8 validation come from base snapshot 002.
The vendored files are byte-identical. The join selects their needed
declarations to avoid pulling case conversion data into a grid parser.
Base's map uses keys in a single borrowed byte slice. The grid owner must
hold keys across calls, append implicit suffixes and retain ordered line lists.
It therefore implements a local arena index and byte append operations.
No layout/api function stand-in is needed for names.

[observed] The K-only build joined the vendored API core, layout units and grid helpers
without duplicate declarations. Lean approved 422 sites with 203 residual.
The imported GdLine declaration in names/edge.lsrk and
oracle/imports.lsrk replaces two local declarations. A signed-minimum
round trip and unsigned maximum span test exercise the same scalar
function through a native import. The owner still needs a single source
for record calls, arena loans and method definitions. See the
[schema trial](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).
The opaque table and its constructors stay private.

[observed] The harness runs five unit test bodies and two repeated-line
cases with a recording proxy calling the pinned library. It uses Rust's
actual repeat counts. The named-line calls and responses are recorded in
[the vectors](oracle/vectors.tsv). Of 594 operations, 376 are lookups,
127 identifiers, 53 template attempts, 20 area matrices, seven extent
queries, five merges, three clones, two defaults and one explicit count
edit. The 39 case labels carry no answer. The replay compares complete
size strings, typed edge pairs and untouched output sentinels on rejection.
The 4,000 distinct areas and 500 rectangles are included. The 40 replay
groups and two refusal cases passed under all three builds. The [seed
list](oracle/mutations.tsv) produced 14 semantic failures. An earlier
backwards-search mutant survived a repeated-line example that had no
second relevant occurrence. Cases with two candidates below line four
now distinguish head from tail.

[observed] The [native stress pass](oracle/stress.json) matched 6,000
seeded templates, 9,800 ordered raw edge pairs with varying counts and
unknown policy, and 8,000 directional spans. The separate native checks
compare 21 additional results and exercise 64 create/refuse/drop/retry
sequences. They include short destinations, bad UTF-8, malformed snapshots,
two independent slots and restart invalidation. Actual allocator exhaustion
and multithreaded use are unmeasured. The generated Session requires mutable
access even for reads. The adapter's RefCell and native session do not
preserve the original map's Send and Sync auto traits. This is a limitation
for adoption beyond the checked synchronous consumers.

## Verification and friction

[observed] The final native owner build approved 255 of 426 sites with Lean.
The remaining 171 retain runtime obligations. The counts cover joined
portable IR. They cannot prove hash contents, native allocation behavior,
Rust marshalling or the exact output of the solver. Both the reference and
forced-check native arms are required. Hoisting field loop bounds and
extracting the repeat-mark expansion removed Lean cutpoint failures.
Binding a computed index before editing an arena record field also made
the write accepted. A native replay of the large area case is much cheaper
than the three-arm check. Pilot copies arguments, so keep the expensive
fixture in the full replay and use smaller discriminating fixtures for
mutations.

[observed] The first bounded-key test produced 40 passes and one failure.
With `arena_new(2)` Pilot refuses a third byte while both native builds
use inline storage. The [reproducer](oracle/arena-limit.lsrk) remains a
known compiler failure. K now checks logical key bytes explicitly and
also tests real growth past a 1,024 byte budget. The Wasm build of the
table fails with unknown type name LaserArena. The [smaller case](oracle/wasm-arena.lsrk)
shows the missing runtime even for one byte. Wasm executes all 127
identifier vectors. No host collection replaces the K owner on Wasm.
Both issues are reported in the lane's BLOCKERS.md and correspond to
workarounds 06 and 09.

## Results on this shared host

[observed] The shipping optimized Rust API performed the same public work
and supplied the reference. The K arm includes the generated session,
allocation, marshalling, queries and destruction. Rust uses its shipping
BTreeMap and K uses its own index. There is no tuned Rust hash-table arm.
The repeated-template workload consumes every returned byte and both edges.
The dependent edit alternates the two fixture sizes and checks the cached
tree before hashing the edited canonical bytes. Both arms link the Rust
solver for that comparison.

| Workload and raw pairs | Median paired K change, ranks 4 and 12 | Rust repeat control, same ranks | Median peak RSS bytes, Rust / K |
|---|---|---|---|
| [Section before adding block to the binary](oracle/section-first.csv) | −21.41% [−26.75, +10.42] | −0.60% [−14.68, +17.41] | 2,818,048 / 2,605,056 |
| [Repeat template](oracle/repeat-template.csv) | −15.85% [−35.27, +4.32] | −0.77% [−21.89, +34.33] | 3,080,192 / 2,736,128 |
| [Block edit](oracle/block.csv) | −1.75% [−30.17, +12.89] | −1.36% [−30.97, +104.54] | 5,111,808 / 5,079,040 |

[observed] Each series has 15 pairs with equal checksums. The ranges
are order statistics of paired ratios. The three process high-water
samples per arm include runtime and executable costs. Live heap counts remain unmeasured. The [repeat](oracle/repeat-template.json) and
[block](oracle/block.json) summaries retain the samples. The control
alone varied by over 100% on the integrated workload.

[inferred] Keep shipping Rust. The results do not establish parity.
A future integrated pass should measure merge-heavy inputs, chart
allocation by operation, and compare to a matched optimized Rust index.
No new language change is proposed. The known compiler issues already
have shared reproductions. The lane brief excludes outside agents and
reviewers. Astra, Fable and Neon seats remain open.

## Native record imports at dc92ac9b

All 30 grid exchange records qualify. The consumer in oracle/groups.py
constructs each once with distinct field values and checks all 198 reads.
The three modes passed, including signed fields. names/edge.lsrk and its
caller each import GdLine directly. Neither needs a copy or a join for this
scalar call. The schema hash guards the original layouts. Layout API records
include private nested values and booleans. Returning a shared value or
taking one across a call fails LSR0203. The owner and --target still require
one file. The lead recorded the four small failures and the nested example
in the lane's BLOCKERS.md. The combined check builds a native archive from
the production join, rejects duplicate declarations and runs group scripts
in GROUPS.tsv order. A successful join alone cannot catch a missing call
compiled as zero. Keep the executable tests for nonzero branches.
