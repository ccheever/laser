# Static web bindings lane

Experimental branch lane/web-g-bindings. Shipping Rust remains in place.
The last local integration refresh was 513a16a27. The assigned sources
use Exact3 fa6a2bcc, Laser 91ed8193 and rustc 1.100.1.

| Highest rung | Files | Rust lines | State |
|---|---:|---:|---|
| 0 | 1 | 289 | root_height.rs needs historical publication hashes |
| 1 | 0 | 0 | |
| 2 | 9 | 3,344 | One complete source (129), five partial sources (3,027) and three replayed test files (188) |
| 3 | 0 | 0 | Full integration and controls running |

The original binding-constants.rs evaluator is fully bypassed in
the linked scratch crate. A fresh Update 5 run is in progress.
The prior Update 4 gate at f4506bff7 reported 1,037 passed, 47 failed
and 250 ignored in web, plus 85 passed, 6 failed and 21 ignored in
exact-web-routes-check. The restored Rust control repeated 52 failures
at identical panic locations. The additional linked matrix failure
involved owned-delayed-state+design-mode. An isolated publication
succeeded five times on each binary. The next run adds the pair and
its immediate predecessor to a separate diagnostic target.

The mutation sample across 13 files seeded 520 edits. The follow-up
run separated ambiguous positions. Of 43 candidate edits, 33 failed
and ten preserve observable results as recorded in mutation-survivors.tsv.
The Update 5 boundary run passed 15 tests across three arms and 4,967
Wasm calls. The seven-group build passed with 8,800 approved and
4,643 residual sites per target and replayed 189 embed, 4 derive,
68 window and 9 shape-to-key checks.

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

All four active root-height cases passed in the previous linked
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
