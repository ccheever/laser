# Contract CLI render results

All four assigned files reached rung 2. The two K source ports already
present in the checkout cover 295 Rust lines. The group added input
replay for the two Rust integration files covering 660 lines. The
[ledger](coverage.csv) counts 955 physical lines. No rows are at rungs
0, 1, 3 or 4. The follow-up on compiler `3214567e49a7` found no
unfinished rows. No bodies changed language or gained a rung. The
[coverage note](coverage.csv) now identifies both host calls by name.

| Check | Observed result |
|---|---|
| Lean, three production modules | 152 sites certified, 177 retained runtime checks |
| Optimized native, forced checks under ASan/UBSan and Pilot | 400 of 400 on each |
| Wasm | 396 of 396 comparisons |
| Seeded generator | 1,000,000 trials per entry, including 683,479 malformed inputs |
| Supplementary sweeps | 65,025 document pairs, 19,600 path pairs, 1,112,064 Unicode scalars |
| Targeted edits | 62 production and 11 fixture edits rejected |
| Adapter controls | All five entries rejected a default return, a skipped call returning Rust's answer and a discarded K result |
| Vendor and cache | 20 base files matched snapshot 007. All three samples retained their original compiler pin |
| kmutate | 114 of 120 refused, six [equivalent edits](../mutation-survivors.tsv), no timeouts |
| Stock and adapted Contract | Each passed 2,275, failed 116, ignored 2 and aborted 1 |
| Required render cases | All 33 passed twice, including five inline tests, ten direct cases and 18 included origin tests |
| Dependent exact-agent-mcp | 19 of 19 passed twice |

The first full check exited 1 after both suites returned nonzero.
The revised gate caught two different growth test failures despite equal
totals of 117. With two workers, stock alone failed the clock advice test
at 7.2× against a 6.0× limit. The adapter alone failed the compile growth
test at 4.7× against 4.6×. The full command exited 1. See the
[study](research.md) for both names. The [evidence](evidence.json)
combines that run's group checks with the separate single-worker rerun
of both entire integration suites. That comparison passed with no unique
failures or missing tests. The earlier mismatch is preserved under
`previous_integration`.
The gate compares each test by target, name and status. It also requires
complete inventories, all required cases and the dependent suite.
Three regression tests cover changed outcomes, incomplete runs and
build errors. The repository check passed, including 22 cap tests.
The Rust test sources and assertions were unchanged.

## Blocker for rung 3

Both Cargo runs exited 101. The failure names matched across all six
targets. There were 107 failed assertions or panics in `it`, four in
`vnext`, two in `ported`, and one each in `compile_cost`,
`llp1248_wave1` and `pages`. In addition,
`stack_depth::deep_whens_fit_a_small_stack` aborted both processes.
Exact-name recovery completed 515 other tests on each side.
The 2,394 discovered Contract cases are all accounted for. No skipped
or aborted case counts as passing.

The logs include `fatal runtime error: stack overflow, aborting`,
`syntax-expected-declaration` in the Shop module, different plan bytes
in Frame, and `unrepresented style alternative for style.transition`.
The Notes compile exceeded the 33,762,858 instruction ceiling on stock
(34,535,731) and with the adapter (33,994,297). These failures extend
outside the render assignment. See the evidence for command exits and
all names. Full output is in the reference_suite and adapter_suite logs
under `$CARGO_TARGET_DIR/contract-check`.

## Ownership and cost

The existing K kernels own diff generation, excerpts and diagnostic
selection under the frozen v1 interface. Its u32 slice lengths require
each field, packed key buffer, scratch area and result to fit one loan.
The [lead notes](NOTES.md) request a segmented protocol for larger data.
The additional fixture code checks arguments, file effects,
overlay selection and report bytes. Rust still supplies formatting,
compilation, symbols and host operations. The [baseline](oracle/bench.csv)
has median times of 1.554 ms in Rust and 14.059 ms through K for 2,000
quoted lines. Measured Rust allocator requests fell from 9,998,000 to
426,000 bytes per batch. This excludes stack use. Keep shipping Rust.
