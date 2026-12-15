# exact-game-physics-hulls in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| AddedHulls, ConvexHull3D::prism, PRISM_SIDES | hu_prism, HU_SIDES | K publishes ordered vertices and faces to the physics seal operation |
| ConvexHull3D::from_points | hu_build | K owns sorted input, normalized points, masks, outlines, used ordinals and work counts. Physics owns the final sealed object and its destructor |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The test overlay uses exact-game-cairn.
Run `./check.sh bench` for six alternating optimized pairs measuring cube hull
with matching checksums and process peak RSS. Compare medians descriptively.
See coverage.csv for implementation status. A trap discards unpublished work.

The caller lends 4,354 words and four work counters. K writes a recipe or a
refusal. The adapter transfers successful recipes to the real 3D dependency
for sealing and passes the result to hu_sealed. The caller drops all scratch
and any refused result. world_sources.rs tests unrelated 2D dependencies
and makes zero hull calls. The work unit and Cairn exercise this library.

## Reproduction

Scaffolding has 554 harness lines (check.sh, Python, JS, Rust
observers, benchmark and K test helpers) and 80 Rust adapter lines.
The vector transcript, vendor code, generated bindings and data files are
excluded from both counts. None of the scaffolding counts as ported code.

The joined implementation follows `modules` and uses reachable declarations
from unchanged vendor sources. Set RUST_TREE to the reference checkout and
use its pinned rustc. Supply LASER_COMMIT when the compiler has no adjacent
Git checkout or KPORT pin file. `./check.sh` verifies and builds native and
Wasm, compares fresh stock and adapter vectors, runs laser test and Node,
rejects the edits in oracle/mutations.tsv, then tests an isolated Cargo
overlay. The committed transcript is checked, never overwritten by default.

To repeat the independent scan for each file in `modules`, use
`kmutate FILE.lsrk --root . --run './check.sh replay'` in that environment.
Replay builds the K tests and committed transcript for Node without Cargo.
See oracle/km.tsv for scan results and research.md for follow-up tests.
