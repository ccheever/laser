# Runtime case group report

All nine assigned files are Rust fixtures. Their 3,955 physical lines
reach rung 2 for replay. The table includes the two support files used
by the same 72 cases. There are no production Rust source rows in this
group.

| Highest rung | Files | Physical lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 9 | 3,955 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Results

- Ten native K libraries built with Lean. A clean build also passed
  without the Rust tree. Approved and residual sites are recorded for
  each join in evidence.json. Across native joins Lean approved
  10,922 sites and left 6,008 residual. Reused modules contribute
  to each build that imports them.
- All 72 original tests passed against the adapted libraries. The
  instrumented reference and adapted runs agreed on 666 observations.
  All 38 observed K bindings failed a focused check when skipped.
- Each of native O3, native ASan/UBSan and Pilot passed 804 tests.
  Wasm passed 802 exports. Two projection helpers are native-only.
- One million generated test-ID queries matched Rust. The fixed
  corpus includes 64 additional seeded snapshots.
- The mutation checks rejected 100 of 108 faults. The other eight have
  equivalence explanations in mutation-survivors.tsv.
- For one million scene lookups the seven-pair median was 3.464 ms
  in Rust and 3.931 ms in K. Each used 224 input bytes, 12 output
  bytes and no per-query heap allocation.

The repository check passed all 22 cases and its issue and LLP checks.
The CLI group check records compiler 3214567e, Exact3 fa6a2bcc and
rustc 1.100.1 in evidence.json.

## Why rung 3 remains open

The unmodified contract suite exits 101 in both configurations. Each
run reports 2,271 passes, 120 failures, two ignored tests and an
isolated stack overflow. The failed names agree. All 19 tests in
exact-agent-mcp pass in both runs. See evidence.json for failures,
sample output and the original command. Earlier integration failures
and fixes are in research.md.

The seven failing targets are compile_cost, it, llp1248_wave1, pages,
ported, preflight and vnext. The notes app measured 33,782,181
instructions stock and 36,639,488 adapted against a 33,762,858 ceiling.
The preflight tests require Bun, which is unavailable. No installation
or change to a test was made.

The CLI driver remains unpublished. K currently selects text compile
stages and performs the joined operations listed in README.md. Rust
still supplies expansion, semantic analysis, lowering, full session
execution and layout. The lead can reconnect the fixture replay to
cli_compile once the producer is available and repeat the suite after
the stock failures are resolved.

The committed report and evidence are under
`laser/examples/exact3/contract/cli/runtime_cases/` in the lane.
