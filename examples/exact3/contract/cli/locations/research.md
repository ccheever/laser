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

[observed] The [repeat on 335a4d45](oracle/bench.csv) returned medians
of 219792 ns for equivalent Rust, 279750 ns for K and 401625 ns for
shipping Rust. The paired K/Rust median was 1.433. Its second and
eighth order statistics were 0.164 and 1.509. The duplicate Rust
control spanned 0.104 to 1.001 on that rule. Scheduling noise dominates
some batches. Both runs remain visible. Memory requests per digest
were unchanged. Integrated speed and peak memory remain unmeasured.
Keep the faster optimized Rust baseline as the target.

## Correctness and ownership

[observed] Compiler 335a4d45 with Rust 1.100.1. Native and Wasm each
report 1,223 of 2,005 CheckIr sites approved and 782 residual. The 133
tests passed on native O3, forced checks with ASan and UBSan, and Pilot
without fuel exhaustion. Of 120 linked Rust vectors, 119 also ran in
Node against Wasm. The extra hello vector uses a real mapped plan,
site, expression and cost with byte comparisons for three tables.
The remaining 13 tests cover local state, malformed loans, aliases,
short capacities, walks and ordering. All 13 directed mutations failed
at least one test.

[observed] The independent samples from kmutate were taken as each
implementation landed. This was a sample across compiler revisions.
Of 84 faults in 12 files, 83 were refused. The remaining comparison
accepts zero in a test for a failed integer conversion. Snapshot 006
base_digits returns a positive length or -1, so zero is unreachable.
See mutation-survivors.tsv and oracle/mutations.tsv. Earlier survivors
led to explicit cases for name collisions, surface arguments, count
boundaries, caller cycles, lexical parents, a missing write, CRLF and
empty first lines. This sample does not exhaust the possible faults.

[observed] The portable-input census produced 182 plans, including four
collections, and 16 refusals across 198 files. For each plan the original
Rust library and the mixed implementation agreed on plan bytes, map
JSON, declarations, development, verification and selection tables,
style rows, counts and keys, caller ranges and both cost reports.
Refusal IDs matched. Compiling a refused file can exit before K runs.
Both libraries read the same scratch paths. This comparison tests the
native integration only. No all-arm or Wasm claim for this corpus.

[observed] K owns temporary sorted offsets, digest blocks, component
counters, the code span set, iterative token cursors and each written
prefix. A published index borrows immutable bytes. The Rust adapter
materializes the host result types and projects existing CLI leases.
The full map is still a Rust owner. The driver, graph, relocation,
unpublished diagnostics and the remaining document projections are
listed in NOTES.md. The contract/cli vendor tree already includes
contract-lower, Plan and Forma. This group calls no private stand-in
for those producers. The local XST codec and origin, caller and token
queries implement the CLI's own logic. Snapshot 006 provides SHA-256,
UTF-8, whitespace, JSON escaping and decimal output. No new external
dependency or compiler modification was needed.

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
All six portable cases reach the adapter. The other files include
compiler diagnostics and refusal paths which need no K map. Their
passing status alone cannot establish replay through K.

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
reference minimum was 34,678,120 and the final adapted minimum was
35,950,228. Matching failures do not exclude a regression. This
observation is a reason to measure the integrated path under controlled
load. Keep shipping Rust and leave rung 3 open.

## Repository check

[observed] The aggregate npm run check exceeded its deadline.

    caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    4 check(s) failed in 60.12s.

The four checks then ran separately. Budgets passed across seven
categories, caps tests passed 22 of 22, issue format passed, and
ref-check passed with 328 documents, 2,171 references and zero errors
or unchecked references in 49,143 files.
