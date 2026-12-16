# Contract CLI render results

All four assigned files reached rung 2. The two K source ports already
present in the checkout cover 295 Rust lines. The group added input
replay for the two Rust integration files covering 660 lines. The
[ledger](coverage.csv) counts 955 physical lines. No rows are at rungs
0, 1, 3 or 4.

| Check | Observed result |
|---|---|
| Lean, three production modules | 152 sites certified, 177 retained runtime checks |
| Optimized native, forced checks under ASan/UBSan and Pilot | 400 of 400 on each |
| Wasm | 396 of 396 comparisons |
| Seeded generator | 1,000,000 trials per entry, including 683,479 malformed inputs |
| Supplementary sweeps | 65,025 document pairs, 19,600 path pairs, 1,112,064 Unicode scalars |
| Negative controls | 62 production edits, 11 fixture edits and 5 adapter bypasses rejected |
| kmutate | 114 of 120 refused, six [equivalent edits](../mutation-survivors.tsv), no timeouts |
| Stock and adapted Contract | Each passed 2,275, failed 116, ignored 2 and aborted 1 |
| Required render cases | All 33 passed twice, including five inline tests, ten direct cases and 18 included origin tests |
| Dependent exact-agent-mcp | 19 of 19 passed twice |

The [evidence](evidence.json) combines the passing `./check.sh --group`
run and the separate `oracle/adapter/suites.py` and `oracle/finish.py --suites`
stages of the full check. The repository check also passed, including 22
cap tests. The original tests and assertions were unchanged in both
suite runs. The full check retains a failing status.

## Blocker for rung 3

Both Cargo runs exited 101. The failure names matched across all six
targets. There were 107 failed assertions or panics in `it`, four in
`vnext`, two in `ported`, and one each in `compile_cost`,
`llp1248_wave1` and `pages`. In addition,
`stack_depth::deep_whens_fit_a_small_stack` aborted both processes.
Exact-name recovery completed 516 other tests on each side.
The 2,394 discovered Contract cases are all accounted for. No skipped
or aborted case counts as passing.

The logs include `fatal runtime error: stack overflow, aborting`,
`syntax-expected-declaration` in the Shop module, different plan bytes
in Frame, and `unrepresented style alternative for style.transition`.
The Notes compile exceeded the 33,762,858 instruction ceiling on stock
(34,067,924) and with the adapter (33,884,869). These failures extend
outside the render assignment. See the evidence for command exits and
all names. Full output is in the reference_suite and adapter_suite logs
under `$CARGO_TARGET_DIR/contract-check`.

## Ownership and cost

The existing K kernels own diff generation, excerpts and diagnostic
selection. The additional fixture code checks arguments, file effects,
overlay selection and report bytes. Rust still supplies formatting,
compilation, symbols and host operations. The [baseline](oracle/bench.csv)
has median times of 1.554 ms in Rust and 14.059 ms through K for 2,000
quoted lines. Measured Rust allocator requests fell from 9,998,000 to
426,000 bytes per batch. This excludes stack use. Keep shipping Rust.
