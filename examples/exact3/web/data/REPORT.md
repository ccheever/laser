# Web data

The nine assigned rows cover 4,861 lines. Five production files
(2,371 lines) are partial and two test files (848 lines) are replayed.
These seven rows (3,219 lines) reach rung 1. Two test files (1,642 lines) remain
uncredited at rung 0. No whole file reaches rung 2, 3 or 4. Narrower
differentials are recorded in evidence.json. The port is experimental.

Compiler 335a4d45 and Rust 1.100.1 are in use. The native64 and
wasm32 builds passed Lean with 2,546 approved and 1,364 residual sites
per target. The latest replay passed 209 cases on all four targets.
Twenty-five native comparisons matched a million generated cases each.
All 432 list-limit diagnostics matched, all 58 early returns before K
were detected and four dedicated Count faults were rejected. K now
owns the selected source registry and storage of wire answers.

The 14-file sample rejected 110 of 112 mutations, with two equivalent
comparisons explained in mutation-survivors.tsv and no open survivors.
All 12 original publication tests passed with recorded calls to K.
The three private Rust harness tests captured 11 plan, 92 ESM and
27 argument cases. Count supplied 46 more. The full replay adds
33 private cases. The omission probes are separate negative controls.

The clean build without RUST_TREE passed all 209 cases. All five K
dependency examples passed on three arms. Across seven pairs on
30,000 calls with a 512-byte ASCII string, median times were 10.14 ms
Rust and 41.50 ms K. Both processes peaked at 29,024 KiB RSS.
The repository gate timed out at 60 seconds. All seven cap categories,
22 cap tests, the issue check and reference check passed separately.
The latter covered 328 documents and 2,169 references.


## Integration

The suite finished all 86 integration targets, the library and the
doc test. The full check failed. Cargo reported 1,032 passed, 52 failed
and 250 ignored across those non-overlapping runs. The breakdown follows.

| Run | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Web library | 451 | 4 | 117 |
| Web doc test | 1 | 0 | 0 |
| Authored data | 12 | 2 | 1 |
| Other 85 integration targets | 568 | 46 | 132 |

The dependent exact-web-bake passed seven tests. The separate, overlapping
app-data filter passed 13, failed one and ignored seven. Three Caltrain
home tests passed. Three browser exports, four Rust evaluator fixtures
and one authored-data export passed when separately enabled. The exports
produce documents without running a browser. The 12 publication tests
overlap the app-data filter and export fixtures.

All four library failures report missing esbuild. The stock app-data
filter reproduced the same missing executable. The stock authored-data
test reproduced the same snapshot output and unresolved rolldown/parseAst.
The fixture expects a different provenance digest. The other test failures
include offline socket restrictions, browser and JavaScript execution,
source and mode assertions, diagnostics, tracked inputs, publication
snapshots and byte limits. There is no matching stock run for the wider
failures. The 73-mechanism test passed all single and pair publications.
See evidence.json and oracle/failures for commands, counts and output.
Both npm timeouts are in gate-335a.txt and gate-335a-retry.txt there.
Individual checks are in oracle/gate-parts.txt.

## Blockers

The dependency-affected spans below include partially implemented
operations. They do not measure ported lines. BLOCKERS.md gives the
line ranges and the five executable examples under repro/.

| Rust source | Needed to finish | Affected lines |
| --- | --- | ---: |
| app_data.rs | Settled plan, argument lowering and builder transaction with page-key rebuilding | 162/402 (40%) |
| app_data_types.rs | Publication declarations, TypeScript checker and diagnostic projection | 43/72 (60%) |
| app_data_rust.rs | Transfer between the evaluator codec and live plan, including Refusal compatibility | 19/153 (12%) |
| app_data_rust_plan.rs | Contract bake scheduling, resource input spans and live answer callback | 80/414 (19%) |
| app_data_esm.rs | TypeScript parser and lexical binding graph, import resolution and bundling | 535/1,330 (40%) |

The app_data_tests live-replies case and the authored_data dataset
formatter and manifest cases bypass the data entries. Both test files
stay at rung 0. No change to the common records is requested.
