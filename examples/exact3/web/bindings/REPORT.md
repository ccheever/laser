# Static web bindings lane

Experimental branch lane/web-g-bindings. Shipping Rust remains in place.
The last local integration refresh was 513a16a27. The assigned sources
use Exact3 fa6a2bcc, Laser 91ed8193 and rustc 1.100.1.

| Highest rung | Files | Rust lines | State |
|---|---:|---:|---|
| 0 | 1 | 289 | root_height.rs needs historical publication hashes |
| 1 | 0 | 0 | |
| 2 | 9 | 3,344 | One complete source (129), five partial sources (3,027) and three replayed test files (188) |
| 3 | 0 | 0 | Web and dependent suites failed |

The original binding-constants.rs evaluator is bypassed in the
linked scratch package. The full [check](evidence.json) exited 1.

| Unmodified suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-static-web | 1,038 | 46 | 250 |
| exact-web-routes-check | 85 | 6 | 21 |

The 455 web library passes and 117 ignored are included. All 52
failures repeated at the same panic locations on restored Rust.
All 11 printed web assertion value comparisons matched. The recorded
outputs are [web](oracle/exact-static-web.txt), [routes](oracle/exact-web-routes-check.txt),
[stock web](oracle/stock-exact-static-web.txt) and
[stock routes](oracle/stock-exact-web-routes-check.txt).

One additional result differs. The full 2,701-case mechanism matrix
passed this time. The separate owned-delayed-state plus design-mode
diagnostic passed 9/10 on K and 10/10 on stock Rust. The linked run
reported BadColor for TextColor at binding 21, also observed in the
older matrix at f4506bff7. Each test executable then passed another
100 publications in ten fresh processes. [Repeat results](matrix-repeats.json)
do not establish a cause or resolve the mismatch.

## Checks

Both targets passed release Lean verification with 3,415 approved
and 2,149 residual sites apiece. The differential compared 244 byte
outputs, 3,205 query rows and 15 readers at one million inputs each.
All 939 tests passed under native O3, ASan/UBSan and Pilot, alongside
4,954 Wasm calls, 44 detected mutations and 28 detected bypasses.

The mutation sample across 13 files seeded 520 edits. The follow-up
run separated ambiguous positions. Of 43 candidate edits, 33 failed
and ten preserve observable results as recorded in mutation-survivors.tsv.
The Update 5 boundary run passed 15 tests across three arms and 4,967
Wasm calls. The seven-group build passed with 8,800 approved and
4,643 residual sites per target and replayed 189 embed, 4 derive,
68 window and 9 shape-to-key checks. The focused frame-provider join
matched both answers for 296 guard and visit cases.

The repository gate hit its 60-second timeout. All four individual
commands passed with seven budget categories, 22 budget tests, the
issue format check and 2,089 references in 310 LLP documents.

## Dependencies and blockers

The five [consumers](repro) reproduce absent provider calls. The
shares in [BLOCKERS.md](BLOCKERS.md) count affected Rust ranges,
including mixed K and Rust bodies. They are upper bounds.

| File | Affected lines | Missing operation |
|---|---:|---|
| bindings.rs | 758/1,494 (50.7%) | Scoped validating derive invocation |
| binding-members.rs | 212/329 (64.4%) | Construct the enclosing arm scope before frame lookup |
| binding-stops.rs | 243/361 (67.3%) | Symbol edges from overlaid CompileSession sources |
| binding-styles.rs | 257/306 (84.0%) | Finite expression alternatives with ordered census effects |
| binding_elide.rs | 122/537 (22.7%) | Individual lexical values with spans for shape inputs |

All four active root-height cases passed in the current linked
suite. The remaining ignored case needs EXACT_ROOT_HEIGHT_MAIN.
The full web join fails on duplicate NumWidth declarations and the
expressions subset on duplicate NumDecimal declarations. Omitting
windows exposes a Lean cutpoint failure in web_expressions_copy.

The paired K/Rust median elapsed ratios on this host were 0.767
[0.196, 4.476] for rollback, 1.426 [1.199, 3.568] for the DOM template
and 1.819 [0.870, 4.873] for constant evaluation. DOM regressed.
Rollback and constants remain unresolved. [Research](research.md)
includes the timing, memory and uncertainty details. Integrated parity
has not been measured. Retain Rust.
