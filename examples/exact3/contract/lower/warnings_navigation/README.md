# Navigation warnings

This group implements the synchronous visitors called by the diagnostics
group in [the lowering plan](../PLAN.md). All Rust visibility in these
nine files is restricted to the parent module.

| Rust item | K counterpart | K state |
|---|---|---|
| tabs::single_tab | cl_warnings_single_tab | tab count, controls and uncertainty |
| tabs::search_tab | cl_warnings_search_tab | ordered search positions |
| navigation_back::unnamed | cl_warnings_navigation_back | literal ID candidates, test IDs and repairs |
| nested_header::WRAPPERS | CL_WN_WRAPPERS | layout vocabulary |
| nested_header::no_bar | cl_wn_no_bar | effective visibility |
| nested_header::nested_header | cl_warnings_nested_header | first-child path |
| header_bar::NOT_THE_BAR | CL_WN_NOT_THE_BAR | shared consequence text |
| header_bar::OR_NO_BAR | CL_WN_OR_NO_BAR | shared opt-out text |
| header_bar::route_header | cl_warnings_header_bar | branch continuations, placed items and ordered omissions |
| title::title_twice | cl_warnings_title_twice | normalized heading, scopes and preceding headings |
| routeless_header::check | cl_warnings_routeless_header | route context, class rows and branch heading counts |
| launch::launch_identity | cl_warnings_launch_identity | fixed point over clocks, initial zeroes and launch values |
| launch::keep_gated_by_pending | cl_warnings_keep_gated_by_pending | kept resources and first warning per name and line |
| screens::idents | cl_warnings_idents | read occurrences in walk order |
| screens::screen_by_state | cl_warnings_screens | actions, transitive reads, choices and suppression |
| root_replace::router | cl_warnings_root_replace | launch reachability, pushed bindings and activation roots |

The producer lends checked syntax and analysis rows for one generation.
K allocates visit state, selects diagnostic spans and writes UTF-8 and
nine-word diagnostic rows into disjoint output loans. The caller publishes
only the returned prefix and releases the storage. A short loan requires a
fresh retry. A trap discards unpublished output. The parent owns scheduling,
ranking and the global cap. No visitor suspends or holds a loan after return.

See coverage.csv for actual progress. Run ./check.sh with RUST_TREE pointing
at the pinned checkout and compiler and scratch variables from PORTING.md.

## Harness

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, RUSTUP_TOOLCHAIN, K_PIN and EXACT3_PIN
set as in the port environment. Cargo uses the pinned lockfile offline.
The driver reads the Laser commit from its version output, checks K_PIN
and uses Cargo's JSON artifact paths. It writes evidence.json and stage
logs under `$CARGO_TARGET_DIR/wn`. Run `unset RUST_TREE` followed by
`./check.sh build` for just the K library. The standalone build and
the replays need the enclosing Laser checkout and no Exact3 source.
Run `./check.sh bench` for four paired timing and peak RSS samples.
`./check.sh k` replays the committed vectors without building Rust.
`./check.sh record` writes freshly harvested vectors into the scratch
directory for comparison. `./check.sh mutate` and `./check.sh integrate`
exercise the two remaining gates separately. Integration installs into
a scratch copy. Leave the original Exact3 checkout unchanged.
`./check.sh focused` regenerates the small corpus and the three large
derive chains in scratch. The full check times and compares those chains
separately. `./check.sh mutate` validates receipts and runs the sweep
when inputs changed. The receipt includes the compiler pin, the joined
and vendored K, the vector files, tests and probe scripts. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the audit results and controls.

There are two tab-separated corpora. Each line carries the operation,
little endian input words, string pool, expected output words and output
bytes. All four slices use hexadecimal. Empty fields denote empty slices.
`oracle/stock.tsv` covers the crate's own tests and
`oracle/vectors.tsv` supplies positive diagnostics, boundaries, individual
operations and generated cases. The suites overlap on six records. The
standalone `./check.sh stock` runs the stock corpus through K and Wasm.

The native export, argument order, row layout, refusal codes and loan
lifetime are described in [NOTES.md](NOTES.md). See [research.md](research.md)
for what the tests measure. The ABI is a projection of producer-owned
syntax, tags, lexical scopes and route lookups. The Rust bridge encodes
those inputs and restores the selected spans. It also translates ID ranges
to the static strings the Rust error type requires. It does not rank,
suppress or construct warnings. In the joined job the parent still owns
scheduling and ranking. Each of the eleven entries has a bypass test and an
additional control that runs the bridge and restores the original
Rust answer. The latter is compiled only for tests.

The test and adapter sources are scaffolding. The 746 lines in
`oracle/adapter/` include the borrowed tree projection, installation
and forwarding. The other harness sources including check.sh take 1,524
lines. Neither count includes generated bindings, vector data, the
implementation, or copied K dependencies.

The dependent checks run the complete exact-core-eval suite, the
complete contract library and multi_window_1212 targets, plus the
navigation cases of the contract integration binary. The evaluator
requests plans without collecting warnings. The CLI library and both
integration targets must produce K traces. Navigation must reach every
operation. See evidence.json for exact selectors. Additional exploratory
CLI runs and the separate binary timing failure are in research.md.
