# Contract CLI render results

All four assigned files remain at rung 2. The [ledger](coverage.csv)
covers 295 source lines in two complete files and 660 test lines in two
replayed files. No lines are at rungs 0, 1, 3 or 4. The [audit response](AUDIT-RESPONSE.md)
describes both changes and their regression checks.

## Verification

The [evidence](evidence.json) records compiler `3214567e49a7`, Exact3
`fa6a2bcc0b30` and Rust 1.100.1. Each native arm ran the same 585 tests.
These comprise 87 excerpt, 18 diagnostic, 83 diff, 179 segmented, 190
formatter and 28 editor checks. The primary Wasm replay has 184 cases
and omits four native-only protocol checks.

| Check | Observed result |
|---|---|
| Lean verification of four production modules | 478 sites certified, 547 retained runtime checks |
| Optimized native, forced checks under ASan/UBSan and Pilot | 585 of 585 on each |
| Wasm | 581 of 581 comparisons |
| Generated inputs | 1,000,000 trials per entry on both adapter paths, 683,479 malformed inputs in the ordinary sweep |
| Additional comparisons | 13 at the production page boundary, 65,025 document pairs, 19,600 path pairs, 1,112,064 Unicode scalars |
| Seeded faults | 63 production and 11 fixture edits rejected, including three failures for the audit's m8 |
| Adapter controls | Five default returns refused. All five entries refused a skipped call and a discarded result on each path |
| Vendor | 20 base files matched snapshot 007 by content |
| kmutate | 153 of 160 refused, seven equivalent edits, no timeouts |

The long quotation at column 201 returns 206 bytes, including both
ellipses. With m8 the answer was 209 bytes. The mutation passed 84 of
87 excerpt checks. Six prior equivalences are in the [lead ledger](../mutation-survivors.tsv).
The [group ledger](mutation-survivors.tsv) covers the remaining sampled
edit and the independent reviewer's equivalent CR edit. The excerpt and
wide sweeps used the fast refusal stage with two workers. Cap and diff
retained their original results. All four replay input hashes matched.

## Integration and rung 3 blocker

The complete `./check.sh` run exited 0. Each Cargo run exited 101.
The two inventories and all statuses matched, with no failures unique
to the adapted build. The stock failures still block rung 3.

| Suite | Stock | Group adapter |
|---|---:|---:|
| Contract passed | 2,275 | 2,275 |
| Contract failed | 116 | 116 |
| Contract ignored | 2 | 2 |
| Contract aborted | 1 | 1 |
| Required render cases passed | 33 of 33 | 33 of 33 |
| Dependent exact-agent-mcp passed | 19 of 19 | 19 of 19 |

Both runs reported `fatal runtime error: stack overflow, aborting` on
`stack_depth::deep_whens_fit_a_small_stack`. Exact-name recovery finished
515 other tests on each side. All 2,394 cases are accounted for. The
116 failures comprise 107 in `it`, four in `vnext`, two in `ported` and
one each in `compile_cost`, `llp1248_wave1` and `pages`. Both runs reported
`syntax-expected-declaration` in Shop, different plan bytes in Frame and
`unrepresented style alternative for style.transition`. The Notes compile
exceeded the 33,762,858 instruction ceiling with 34,022,170 on stock
and 34,352,943 with the adapter. Full logs are under
`$CARGO_TARGET_DIR/contract-check` in the two suite logs and their
recovery batches. The evidence preserves each failed name and exit.

The comparison checks the status of each test by target and name. It
requires the entire inventory, all 33 render cases and the dependent
suite. Three regression tests cover changed outcomes, incomplete runs
and build errors. Rust test sources and assertions were unchanged.
The 33 required cases comprise five inline tests, ten direct cases and
18 included origin tests. The repository check passed all 22 cap tests,
issue checks and reference checks.

The [study](research.md) records the earlier unsuccessful comparisons.
The initial check exited 1 on the Cargo statuses. A later two-worker run
exited 1 with different growth failures despite equal failure totals.
Stock exceeded 6.0× at 7.2× and the adapter exceeded 4.6× at 4.7×.
Commit `f0ee9eb447` retains that delta. This full run used one worker per
test binary on both sides and preserved the original thresholds.

## Ownership and cost

K consumes text and diagnostic fields in parts, addresses diff scratch
in u64 cells and streams diff output. The group adapter selects these
calls above a 1 MiB window or when the original ABI cannot supply the
requested storage. K tests cross the 32-bit boundary using continuation
states. No multi-gigabyte allocation was tested. Two-sided diffs retain
line indexes and change records in host memory. Pure insertions and
deletions need no index. The shared v1 binding still limits each loan to
u32. The [lead handoff](NOTES.md) explains how to use the group adapter
in the separate aggregate installer.

Rust supplies formatting, compilation, symbols and host operations.
The earlier [baseline](oracle/bench.csv) measured medians of 1.554 ms
in Rust and 14.059 ms through K per 2,000 ordinary quotations. Measured
Rust allocator requests fell from 9,998,000 to 426,000 bytes per batch.
This excludes stack use and the new segmented path. Keep shipping Rust.
