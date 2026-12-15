# Contract source locations

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Exact3
**Author:** Codex
**Date:** 2026-12-15

## Plan digest

[observed] The workload and timing rule are in README.md. In
[the initial samples](oracle/bench-first.csv), the hello plan was 257 bytes.
Median times per 256 calls were 194250 ns for equivalent Rust, 282208 ns
for K and 402041 ns for shipping Rust. The paired K/Rust median was 1.469.
The second and eighth of nine ordered ratios were 1.448 and 1.568
(an approximate distribution-free 96% median interval for independent
pairs). Duplicate Rust measured 0.998 to 1.020 by the same rule. Each
K and equivalent Rust call used one 64-byte result allocation. Shipping
used 35 allocations totalling 368 bytes. The meter sees Rust allocations,
including the adapter, and excludes stack and runtime internals. The
digest kernel uses fixed arrays. No integrated parity conclusion follows.

[inferred] Keep shipping Rust. The paired result warrants profiling SHA
block loading and the ABI separately on a quiet machine. Avoid repeated
hex formatting in the comparator. No syntax change is needed for this
loop. The existing base digest and a checked destination suffice.

[observed] The lane forbids independent reviews. Astra 6.3, Fable and
Neon seats remain open. No external review or adoption decision.

[observed] The [earlier repeat on 335a4d45](oracle/bench-before-records.csv) returned medians
of 219792 ns for equivalent Rust, 279750 ns for K and 401625 ns for
shipping Rust. The paired K/Rust median was 1.433. Its second and
eighth order statistics were 0.164 and 1.509. The duplicate Rust
control spanned 0.104 to 1.001 on that rule. Scheduling noise dominates
some batches. Both runs remain visible. Memory requests per digest
were unchanged. Integrated speed and peak memory remain unmeasured.
Keep the faster optimized Rust baseline as the target.

[observed] Update 6. The [batch during tests](oracle/bench-during-tests.csv)
had a control interval of 0.314 to 1.017. The [same optimized driver
rerun](oracle/bench.csv) had median times of 194,708 ns for equivalent
Rust, 281,250 ns for K and 403,500 ns for shipping Rust per 256 calls.
The median paired K/Rust ratio was 1.445, with second and eighth
ratios 1.424 and 1.762. Control was 1.006 with the same interval
rule giving 0.999 to 1.391. The allocation meter still recorded one
64-byte allocation for each equivalent Rust and K call, and 35
allocations totalling 368 bytes for shipping Rust. The control spread
and the optimized comparator both argue against adoption.

## Correctness and ownership

[observed] The before-edit check on 335a4d45 completed with 133
passing K tests, 119 Wasm vectors, 13 directed refusals and 83 of
84 sampled faults refused. Both suites had the Contract failures
below. The baseline is separate from the [new evidence](evidence.json).
The final integrations reused this pinned stock run, then rebuilt
the adapted suite from its own isolated tree. All Cargo calls used
the locked offline workspace and rustc 1.100.1.

[observed] Both release builds report 2,223 of 3,893 CheckIr sites
approved by Lean and 1,670 residual. All 154 tests passed on native O3,
native ASan/UBSan and Pilot without fuel exhaustion. The 122 Rust
vectors comprise 119 also replayed in Node against Wasm and three
fixture comparisons on the three K arms. The extra cases cover the
hello plan and costs, its complete map after normalizing the checkout
prefix and the Forma starter app. The latter compares all 15 keyed
omissions, ordered style IDs, counts, digests, ranges and refusal text.

[observed] All 17 directed mutations were detected. The separate
[sample](oracle/mutations.tsv) covered 112 faults in 19 files, using
seed 1 on the same compiler. Each edited implementation was resampled.
109 were refused and the three remaining comparisons are equivalent
at unreachable zero lengths. See [the reasons](mutation-survivors.tsv).
The sample exposed gaps in span interning, binding membership,
ambiguous aliases, diagnostic dispatch, path checks, lookup order and
short buffers. The sample is finite and cannot prove branch completeness.

[observed] The release [generator](oracle/generated.rs) ran one million
iterations with seed 69bb7c4195d8ef03 against unmodified Rust. The XST
reader accepted 577,887 tables, rejected 390,863 corrupt tables and
reported 31,250 plan mismatches. A separate one-field variation of a
valid envelope admitted 443,237 generated paths. Each iteration also
compared plan and revision hashes and labels, plus cost attribution for
the original hello map with a generated binding span. The code span
generator includes zero, the pool boundary and maximum u32 length.
There are no float parameters in this interface. This is a native
comparison. The decoder and generator are separate from the test-only
ABI skip instrumentation.

[observed] The portable-input census matched 182 compiled plans
including four collections and 16 refusal IDs across 198 files.
Comparisons include map JSON, declarations, development, verification
and selection tables, authored style locations, lookups, truncated
tables, counts, keys, caller ranges and both cost reports. Another 177
builds with omission capture matched their selection bytes. A separate
conditional theme checks selected links on both sides of the tuple.
All measurements use the two libraries in the same path namespace.
A refused compilation may exit before the mapping entry points.

### Port boundaries after Update 6

[observed] Source map and bake work now shares the caller walk. K
chooses the measured node, stops at a missing parent or call site and
writes the instantiation note. The map writer interns rendered steps,
ordered walks and binding parts in K arenas. The first occurrence wins
an index. A repeated instance may share a copy only with the same
parent copy. Immutable XST bytes and sorted row offsets replace the
scratch Rust BTreeMap. The reference-returning API still needs stable
Rust strings and locations until the table is dropped.

[observed] Selection members use a K arena with decimal key ordering
and last-value replacement. K checks signed gaps, emits ranges,
orders source digests and writes arm bytes, program arrays and the
complete JSON document. The adapter reads observed Plan and checked
Forma tuples. No serde value or formatter constructs either document.
The K omission batch consumes all requests, drops already emitted rows
and publishes range and refusal members into the same document.

[observed] The [Forma dependency](vendor/forma/core/grammar.lsrk)
and four siblings are exact copies from the CLI lead's vendor tree.
The grammar supplies token, parameter and dial rows directly to K for
styles and omissions. A malformed design's diagnostic projection uses
JSON string escaping. Control characters in an unobserved diagnostic
could differ from Rust Debug escaping. The checker and vocabulary for
conditional tuples, the validated Plan and graph and the source
capture driver remain outside this group. See [the join notes](NOTES.md).
Base 006 supplies SHA-256, UTF-8, whitespace, JSON escaping and digits.

## Author assessment

[observed] A loop bound of sites.len divided by seven still
fails the Lean cutpoint check in cli_loc_encode. The same expression
works in isolation. Binding the count ahead of the loop succeeds. Two
other failures disappeared after extracting cli_loc_seen and
cli_loc_node_costs. See the lane BLOCKERS.md for reproduction. An
empty shared slice can still lock its backing during a later write.
An independent one-word owner for the empty input made the disjoint
loans explicit. Preserve that ownership check.

[inferred] Keep K syntax unchanged for these cases. Reporting the failing
loop and its source range would make cutpoint diagnosis faster. Public
record imports work for the JSON and numeric modules. The private cost
and cursor types have no cross-group consumer. Group joining still gives
the lead one ABI with no duplicate private type. No new language change
or sub-RFC proposed.

[inferred] The revision index shifts sorted offsets and the cost set
scans distinct code spans. Both have quadratic worst cases. The adapter
also repeatedly materializes plan columns and scans lines. Profile the
complete path before evaluating a stable sort with duplicate collapse,
a span hash set or a retained line index. Require the same malformed
input checks, cleanup, call order and duplicate handling in every
comparison. These experiments establish no adoption threshold.

## Integrated checks

[observed] The pinned library and final mixed build each passed six
portable map cases, 29 source map cases and 13 source location cases.
A trace marker follows successful native status at each binding.
Each isolated source-map and portable-map case observed its required
entry. Twelve of the thirteen compiler cases happened to use digest
or path helpers and one bypassed all location code. The driver still
owns all thirteen results. For every one of the 29 adapter bindings a
second execution skipped that binding before its native call. All
29 negative runs failed with an observed skip and no success marker
for the skipped entry.

Each Contract run passed 2,275 tests, failed 116, ignored two, and
aborted on stack_depth::deep_whens_fit_a_small_stack. The harness
recovered 516 previously unreported outcomes by listing the same test
binary, running the remaining stack tests individually and selecting
the other unreported cases by exact name. The selected thread still
overflowed. Both exact-agent-mcp runs passed 19 tests. The sets of
failing and aborted names agree. The failing targets were compile_cost,
it, llp1248_wave1, pages, ported and vnext. Cargo returned 101 for
each run. See the recorded output and comparison in evidence.json.

[observed] The notes app instruction ceiling was 33,762,858. The
reference minimum was 34,923,374 and the final adapted minimum was
35,547,840. Matching failures do not exclude a regression. This
observation is a reason to measure the integrated path under controlled
load. Keep shipping Rust and leave rung 3 open.

## Repository check

[observed] The aggregate npm run check exceeded its deadline.

    caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    4 check(s) failed in 60.05s.

Budgets passed in seven categories. The individual reruns passed
22 of 22 caps tests, issue formatting and the LLP reference check.
The aggregate deadline is independent of the failing Rust gate.

[observed] On the staged retry, budgets, 22 caps tests and issue
formatting passed within the gate. The last step printed

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.01s.

Running python3 ref-check on its own then passed across 328 LLP
documents and 2,171 references in 49,178 files, with zero errors
and zero unchecked references.

## Shared interface pass

[observed] The first sample on the shared XST reader changed the
insertion loop from `lo<hi` to `lo<=hi`. At equality the mutant
can leave both bounds unchanged. The original implementation always
halves a nonempty interval. The new counted loop allows at most 32
steps for u32 offsets. The generated check exercises descending
inputs of eight through fifteen rows, all intervening missing keys
and full decoded shared records for generated valid envelopes.

[observed] The first attempt recorded one timeout in four sampled
faults, in [the unbounded version](oracle/table-before-bound.tsv).
On the bounded reader the four samples finished. The guard for 37
bytes was equivalent for a row with no possible valid path. Its
reason is in mutation-survivors.tsv.

[observed] The initial provider adapter encoded one home window per
entry in Sources.homes. The actual source API accepts a missing
trailing home. The unmodified corpus-wide test stopped with

    map::portable_tests::portable_every_compiling_input_constructs_a_matching_table
    panicked at contract/cli/src/map.rs:1389:39
    called `Result::unwrap()` on an `Err` value: TryFromIntError(NegOverflow)

The source table rejected the wrong number of windows. Emit one
window per path using Sources::home(id), with an absent handle and
empty window for a miss. All six original portable tests passed on
the corrected build, including the failing case.
