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
rerun](oracle/bench-before-shared.csv) had median times of 194,708 ns for equivalent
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

[observed] Both release builds report 2,431 of 4,223 CheckIr sites
approved by Lean and 1,792 residual. All 161 tests passed on native O3,
native ASan/UBSan and Pilot without fuel exhaustion. The 122 Rust
vectors comprise 119 also replayed in Node against Wasm and three
fixture comparisons on the three K arms. The extra cases cover the
hello plan and costs, its complete map after normalizing the checkout
prefix and the Forma starter app. The latter compares all 15 keyed
omissions, ordered style IDs, counts, digests, ranges and refusal text.

[observed] All 22 directed mutations were detected. The separate
[sample](oracle/mutations.tsv) covered 128 faults in 23 files, using
seed 1. The five edited implementations were resampled on 3214567e.
The other 108 samples retain their original 335a4d45 results.
124 were refused. Three equivalent guards differ at unreachable zero
lengths and one differs only for a row without room for a path. See [the reasons](mutation-survivors.tsv).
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
Base 007 supplies SHA-256, UTF-8, whitespace, JSON escaping and digits.

## Author assessment

[observed] On 335a4d45 a loop bound of sites.len divided by seven
failed the Lean cutpoint check in cli_loc_encode. The same expression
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
owns all thirteen results. For every one of the 39 adapter bindings a
second execution skipped that binding before its native call. All
39 negative runs failed with an observed skip and no success marker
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
35,580,336. Matching failures do not exclude a regression. This
observation is a reason to measure the integrated path under controlled
load. Keep shipping Rust and leave rung 3 open.

## Repository check before the shared interface pass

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


[observed] Update 7 replaced the compiler during verification. I
retired the unfinished old runs and tested with 3214567e. The test
driver checks the complete entry, every selected test name, exit
status, report version and invalidations. All 22 directed mutations
failed with at least one failed test. The home-window and source
table samples first exposed two untested boundaries. A present empty
window can start at the end of storage. An empty source table needs
one output cell for the absent design. After adding those cases,
both files rejected all four samples apiece. The
[projection](oracle/projections-before-boundary.tsv) and
[lease](oracle/leases-before-boundary.tsv) reports preserve the
original survivors.

[observed] Compared with unmodified Rust, both graph views and both
local declaration settings agreed across 182 plans, 364 outputs in
each category. A failed move and a successful move preserved a
second map on its original generation. Three capture modes gave six
successful builds and four maps across disk and supplied text. Three
invalid supplied sources agreed on the diagnostic. The measured bake
case rejected a dropped diagnostic and a changed ID independently
of skipping the K binding.

[inferred] Shared records removed local decisions about publication
order, snapshot retention and the matching source. A typed leaf
lookup limits reconstruction to eight development rows, but each call
still creates a temporary arena. The source and extent loans still
copy columns across the ABI. Repeated selection and style passes
should share an immutable generation before profiling integrated
performance. No syntax change is proposed. The remaining producer
requirements and local conversions are in [NOTES.md](NOTES.md).
The graph producer already adds manifests, so graph agreement alone
does not establish K ownership of manifest collection.

[observed] In the [latest digest batches](oracle/bench.csv) the
median of nine paired K to equivalent Rust time ratios was 1.467.
The second and eighth ratios were 1.444 and 1.479. Duplicate Rust
gave a median of 1.001 and limits of 0.991 and 1.001. Per 256 calls
the medians in nanoseconds were 286,084 K, 195,292 optimized Rust and
412,125 shipping Rust. Each K and optimized Rust digest requested
64 measured bytes in one allocation. Shipping Rust requested 368 in
35 allocations. No integrated peak memory or speed parity claim.
Keep shipping Rust.

## Cost audit

[observed] On Update 7 the [fixed vectors](oracle/costs.lsrk) and
[isolated guard tests](oracle/cost_guards.lsrk) exercise the two
parent regressions, pair identity and presence, repeated hash growth,
a full comparison on collision, sort ties and invalid charges.
See [the audit response](AUDIT-RESPONSE.md) for the failure controls.
The code and node reports use separate rules for parent traversal.
Representing the option as an extra word made this distinction visible
without reserving any parent ID. The cost is four additional input
bytes per instance. A short output test needed its own fixed array
because taking a prefix of a writable slice produced a read-only view.
A distinct array keeps the borrow obvious. No language change proposed.

[observed] The [17 alternating pairs](oracle/cost-scale.csv) use the
same shipping method for equivalent and shipping Rust on a projected
Sites carrier. Each side pays for the output. The adapted path also
pays to pack slices, allocate the result loan and materialize owned
Rust strings. Input construction and the equality check occur outside
the timer. Ratios summarize the individual K/Rust pairs. The fifth and
thirteenth ordered ratios form a descriptive interval (about 95%
median coverage for independent pairs). The shared host and adjacent
pairs limit independence.

| Workload | Rows | Rust median ms | K median ms | Median ratio | Interval |
|---|---:|---:|---:|---:|---:|
| Names | 1,000 | 0.0494 | 0.1130 | 2.254 | 2.026–2.504 |
| Names | 4,000 | 0.1707 | 0.4556 | 2.408 | 2.374–2.872 |
| Names | 16,000 | 0.8133 | 2.5638 | 2.892 | 2.837–3.287 |
| Spans | 1,000 | 0.0207 | 0.0097 | 0.466 | 0.461–0.491 |
| Spans | 4,000 | 0.0850 | 0.0428 | 0.505 | 0.493–0.522 |
| Spans | 16,000 | 0.3482 | 0.2453 | 0.696 | 0.677–0.721 |

[observed] At 16,000 rows the [five fresh processes per side](evidence.json)
had median peak RSS of 5,849,088 bytes Rust and 6,078,464 adapted for
names, 3,506,176 and 3,784,704 for spans. These include startup, input
and output. They are not incremental allocation measurements.
The earlier 608 ms audit observation used another host and input
construction. It cannot establish a paired speedup against these runs.

[inferred] Expected constant-time insertion and merging remove the
observed quadratic trend. Chosen hash collisions can still produce long
probes. A caller that already has dense interned name IDs could remove
copying and duplicate hashing. Test this with the integrated producer
before proposing a language change. There is no new paired noise control
for these workloads or timing for a whole compiled application. Names
lose to Rust and both peak memory comparisons favor Rust. Retain the
reference. The lane prohibits independent reviews and remote commands.
The Astra, Fable and Neon seats remain open.

## Omitted design definitions

[observed] The previous Rust adapter supplied lowering data and grouped
format rows. [The caller](oracle/adapter/omitted.rs) now
loans output tails to [K](queries/definitions.lsrk). It receives two
counts and commits exactly those prefixes. A negative return discards
both tails. Assignment of token and dial IDs and adjustment of byte
windows belong to the K query. One-word-short destinations for each
of four columns and both offset limits have [vectors](oracle/definitions.lsrk).

[observed] [The comparison](oracle/forma.rs) checked 500,000 accepted
and 500,000 refused Forma sources. It compared row order, names,
values, flags, coordinates, source IDs and rebased windows for accepted
designs and the printed diagnostic for each refusal. This family varies
line endings, conditional and duplicate rows, dial kinds, missing
values, headers and malformed declarations. Coverage of the entire
grammar and producer ownership remain open.

[inferred] Provisioning both column sets for all rows costs up to
16 u32 cells of scratch per input row before truncation. The split
simplifies the lifetime of pending writes but retains excess capacity.
Separate K-owned stores could help when calls share the same source
generation. Keep the ABI unchanged until the lowering lease is
available and integration cost can be measured.

[observed] [The projection baseline](oracle/definition-bench.csv)
uses 18 triples with the starting order rotated. Each measurement
performs 256 calls on the same 256 eight-word rows, half tokens, one
quarter parameters and one quarter dials. Both paths build and drop
all four output columns. Median totals were 463,750 ns for the
previous Rust split and 196,229 ns through K. The median paired ratio
was 0.467 with fifth and fourteenth ordered values 0.422 and 0.567.
Duplicate Rust gave 0.971 and 0.803 to 1.103. The returned vectors
reserved 6,144 bytes for Rust and 16,384 through K, excluding headers,
the allocator and inputs. The extra space trades fewer allocations
for higher reserved capacity. Shipping Rust queries the syntax tree
directly, so it has no standalone projection timing. The integrated
comparison is open. Keep Rust.

[observed] The first repository check on the updated branch passed
the budget scan but timed out in the caps regression tests. The issue
and reference checks then had no time left. It reported four failures
in 60.02 seconds. No timeout was counted as a test success.

[observed] Two more runs passed the seven budget checks, 22 caps
tests and issue formatting. Both exceeded the 60-second combined
limit in the reference check (60.01 s, two failures each). Running
`python3 ref-check` separately checked 337 documents, 2,371 references
and 66,359 files with zero errors and zero unchecked references.
The clean source archive at 2ab25c5fbf built without a Rust tree.
It passed all 169 tests on the three arms.

[observed] After staging the projection benchmark, the final combined
run passed all seven budget categories and exhausted the 60-second
limit during caps tests (60.04 s, four failures). The standalone
commands passed all 22 caps tests, issue formatting and reference
validation with the same counts as above. The combined gate is red.

[observed] Cargo returned 101 on both trees. The notes instruction
test used 34,962,732 stock and 34,247,761 adapted against 33,762,858
allowed. The [named result comparison](evidence.json) matched all
116 failures and the isolated stack overflow. The zsh wrapper for
the first differential and integration attempted to assign the
read-only variable `status` after each command. The final differential
was rerun with an ordinary variable. The integration log reached
the last successful assertion and I reran those assertions on the
recorded outputs. All 40 installed entries rejected a skip and a
post-call stock substitution. The latter uses a second process and
a trace of the wrapper returning to its caller. The facade hashes
guard against later changes outside that wrapper.
