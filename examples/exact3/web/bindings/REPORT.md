# Static web bindings lane

Experimental branch lane/web-g-bindings. Shipping Rust remains in place.
The last local integration refresh was 74a884c05. The assigned sources
use Exact3 fa6a2bcc, Laser 9d7587d8 and rustc 1.100.1.

| Highest rung | Files | Rust lines | State |
|---|---:|---:|---|
| 0 | 1 | 289 | root_height.rs needs historical publication hashes |
| 1 | 0 | 0 | |
| 2 | 9 | 3,344 | One complete source (129), five partial sources (3,027) and three replayed test files (188) |
| 3 | 0 | 0 | Full integration and controls running |

The differential stage has passed 935 tests in all three arms,
4,954 Wasm calls, 44 targeted mutations and 28 bypass faults. The
oracle produced 244 output and 3,205 query rows. The seeded generator
compared 15 entry points on one million inputs each. The linked web
library tests passed 455 cases and ignored 117. The integration suite
has failures. Pending work includes the dependent, restored Rust
controls, remaining mutation checks and the constant timing run.

The original binding-constants.rs evaluator is fully bypassed. Rust
still owns scoped derive invocation, routed membership traversal,
source-to-writer resolution, finite style effects and the scope and
callback carriers used by the row planner. See BLOCKERS.md and the
five consumers in repro. The full web join encounters a duplicate
records declaration. Including expressions in the smaller dependency
join fails Lean verification. The six-group build including derives,
windows and shapes passed and replayed 189 embed, 4 derive, 68 window
and 9 shape-to-key checks. DOM timing regressed and rollback remains
unresolved. Keep Rust.
