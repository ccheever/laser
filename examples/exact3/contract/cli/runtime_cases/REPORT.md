# Runtime case group audit

The lane owns nine Rust fixture files, 3,955 physical lines and 72
tests. Both shared support files are exercised by the same tests.
There are no production source rows in this group.

| Highest rung | Files | Physical lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 9 | 3,955 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Seven audit steps

1. The fetched integration branch was current. Update 7, the lane pin and the executable agree on 3214567e. Rust is 1.100.1. The historical CLI invariant findings concern shared route copies outside this join.
2. The check passed from git archive 9f5069ed32. All 68,885 archived files and symlinks were unchanged. macOS arm64 was available. Linux x86-64 was unavailable.
3. With RUST_TREE and LANE_ROOT unset, a fresh target built eleven K libraries with Lean.
4. K owns the tree walk and stack in addition to the existing operations. The controls rejected 39 skipped bindings and 11 substitutions of the original Rust answer.
5. Nine unique test rows are replayed at rung 2. All 72 contributed raw sources. The three K arms each passed 1,008 tests. Wasm passed 1,006 exports.
6. The native generators matched Rust on one million byte keys and one million forests. The traversal also passed a chain and a root list of 100,000 nodes each.
7. The two changed implementations rejected 80 of 80 fresh mutations. The unchanged scene and driver receipts bring the total to 140 of 148. See mutation-survivors.tsv for eight equivalent changes.

## Evidence

The group check records both pins, the native toolchain, commands,
Lean counts, test names and stock suite failures. Native joins had
10,942 approved and 6,016 residual sites. Wasm joins had 7,713
approved and 3,918 residual sites. Shared modules contribute to each
join that imports them.

Seven alternating pairs of one million scene lookups had medians of
2.932 ms for optimized Rust and 3.655 ms for K. Each read 224 input
bytes and wrote 12 output bytes without a heap allocation. The benchmark
covers this query alone.

The repository check passed all 22 tests and its issue and LLP checks.
The 72 assigned tests passed and both harvests agreed on every
one of 666 ordered observations. The two dispatch controls changed 63
observations apiece before a retry masked the difference. Nine other
controls failed the underlying tests when the K result changed.

## Rung 3 blockers

The notes app exceeded its compile budget of 33,762,858 instructions.
Stock used 33,911,596 and the adapted build used 36,411,069. Both
failed the unchanged compile_cost assertion.

The CLI and dependent suite command exited 101 both times. Stock and
adapted contract runs each had 2,271 passes, 120 failures with identical
names, two ignored tests and the same small-stack abort. In each run,
516 results came from the exact-filter recovery of unreported cases.
All 19 exact-agent-mcp tests passed in each configuration.

The failing targets are compile_cost, it, llp1248_wave1, pages, ported,
preflight and vnext. Preflight needs Bun, which is absent. Other errors
include changed wire images and unsupported style alternatives. The
small-stack abort is stack_depth::deep_whens_fit_a_small_stack.

The driver group has no implementation yet. Rust supplies
expansion, semantic analysis, lowering, layout and session execution.
See BLOCKERS.md for the precise limits and NOTES.md for the lead's
evidence collector.

The committed files are under
`laser/examples/exact3/contract/cli/runtime_cases/` in the lane.
