# Independent audit response

The baseline was the ten tree rows at aa1a78cb3. The fixed production
sources build without the Rust tree. The check uses the supplied tool
paths, a scratch Cargo workspace and artifacts advertised by Cargo. It
ran from a git archive with fresh caches on macOS arm64, K 2f0700f0 and
rustc 1.100.1. The reviewer's Linux results predate these changes.
See [evidence.json](evidence.json) for the run and [coverage.csv](coverage.csv)
for credit by original Rust file.

## 1. M7 source isolation

Before the fix, the reviewer's mutation returned slot zero for key
(1, 2, 5, 1) and query (1, 2, 5, 0). The new test failed under that
mutation on all three builds. The lookup now compares the four ordered
coordinates with a binary search. Occurrence stays outside the key.
The source_isolation test checks smaller, equal and larger source IDs
and a nonzero occurrence. The document probe asserts both name results
on the stock and adapted APIs. The default mutation gate changes the
final equality to greater than or equal again. The lookup_order tests
also vary the other coordinates and both directions of the search.

## 2. Full-width usize values

Before changing the schema I reproduced the refusal of payload
[4294967296] for program [180, 0, 1] on all three builds. The K schema
now distinguishes usize from u32. The former uses kind 8 and a full
u64 cell. Optional ResourceDecl.identity and RouteDecl.parent still use
a u32 handle to row 180. Stmt.Call stores authored and curried directly.
The K builder and rebase operation preserve those cells, including
usize::MAX. The adapter removed its u32 conversion and the test that
expected a panic. The new checks include actual Rust RouteDecl vectors,
a native adapter round trip, the wide_index and wide_counts tests and
a u32 overflow rejection on row 199. The shared type file is unchanged.

## 3. Growth and map lookup

The K radix sort orders only the left source loan. The right loan keeps
Rust iteration order so the first conflict is stable. The scan is linear
for ordered loans and switches to binary search on the first decrease.
The source_order test covers empty loans, disjoint runs, backward jumps,
multiple conflicts and u32::MAX. The source_conflict_order probe checks
a real pair of hash maps and unchanged state after refusal.

| Disjoint IDs per side | Ordered median, ns | Reversed left and shuffled right, ns |
| ---: | ---: | ---: |
| 2,000 | 2,041 | 38,334 |
| 10,000 | 9,958 | 249,583 |
| 30,000 | 29,792 | 850,292 |

Ordered medians use 11 calls per size. The single unordered measurement
includes sorting. Timings describe this shared host. They exclude Rust
map packing. The K lookups for span keys, prop defaults and route pages
now use binary search over ordered keys. The Rust adapter still needs
linear time to materialize a fresh map projection and to walk to a
selected ordinal. The K interface allows repeated queries on one loan.

## 4. Runtime coverage and assertion quality

Seven rows (610 Rust lines) have integrated evidence. The other three
(2,186 lines) have differential evidence. All ten implementations are
complete. No test file is assigned to tree.

The 579 original passing tests consist of 167 syntax, one validation,
285 analysis/types/lowering and 126 driver tests. Their calls cover 57
of 68 exports, up from 36 of 66 before the audit. The seven probes
cover all 68 separately. Of 68 bypasses, 59 caused test failures and
nine were caught by the missing-call gate.

The original syntax and validation runs remain separate from the new
analysis, type, lowering and compiler tests. The driver uses unmodified
integration targets, six modules in the passing driver target, a separate
miswiring module and one stand-alone contextual vocabulary test copied
verbatim. The reduced manifest omits the engine test runner and TypeScript
feature. K controls early termination and requests a new iterator for the
edit pass. The packed K selector remains available for direct loans.

The same five behavior probes run against stock and adapted syntax.
They assert expression ranges, source isolation and remapping, node
spans, conditional attributes, persistence, match bindings, nested
effects, nonempty metadata and map hits and misses. Two ABI tests check
packed selection and index width. Each export has its own early-return
fault. The check requires an assertion failure or a missing return
marker and requires proof that the fault site ran. Only successful
calls from original passing suites qualify for integrated credit.

The original Rust spelling API now calls cs_suggestion_step for each
loan and the original edit API calls cs_one_spelling_edit. The additional
cs_suggestion entry accepts prepacked buffers for native callers. The
integrated suite reaches both original methods. Supplemental-only entry
points for ast.rs, ast/controls.rs and ast/vnext.rs are named in
coverage.csv. Those files stay at differential rung 2.

The separate driver comparison matched 28 passes and three failures on
both runs. The hello plan digest starts with 5e1cbc29 where the fixture
expects 394a5da3. A routing test expects refusal and receives an Ok plan.
The vocabulary fixture lacks -exact-lift-shape and -exact-lift-background.
The comparison checks every outcome in the three targets and hashes the
panic messages after removing process-specific thread IDs. Any other
failure or changed message fails the check. None of those targets
contributes to the integrated call list.

## 5. Generated differential

The default check links the unmodified syntax library before any capture
or overlay. The seeded generator in oracle/fuzz.rs compares one million
cases at each of 27 entries, including all nine cited by the reviewer.
It exercises every byte, control characters, empty strings, spelling
boundaries, nested expressions, name lookup, declaration ordering,
diagnostic text, rejected transfers and 553,560 invalid UTF-8 loans.
A comparison mismatch prints the entry, iteration, generator state and
operands. Counts are measured at the comparison sites.

## Mutation follow-up

Every implementation file went through kmutate. The schema ROM yielded
no eligible operators. For the remaining nine files, the final samples
refused 354 of 360 mutations. The six equivalent changes are listed in
[mutation-survivors.tsv](mutation-survivors.tsv). I added tests for the
other survivors and repeated those samples. One earlier mutation stalled
a binary-search loop. The searches now halve a u32 interval for at most
32 steps. No repeat sample timed out. The default gate separately
requires all 59 retained mutations to fail relevant tests.
