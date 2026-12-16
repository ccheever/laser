# gpu/painter/web in Laser K

The module owns a temporary driver per call. A turn releases held replies only on return. K checks poll and submission counts and the replay, pending and trim laws. The differential oracle supplies actual rendering and validation. The K driver specializes to stripes.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| painter_steps | painter_steps, gpw_drive, gpw_law | K owns turn accounting and progress limits. The painter owns the replay, resources and frame. |
| waits | gpw_setup | K supplies the row count only. Rust checks absence of inherent blocking methods at Wasm compile time. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

## Audit trail

Run from this directory with the pinned rustc and K_PIN and EXACT3_PIN exported. The shared driver in game/web/store/oracle uses offline locked Cargo. The default check writes evidence.json to `$CARGO_TARGET_DIR/tiny/painter/`. The file here is the recorded run. Use `./check.sh build` for the standalone K builds without a Rust tree. The bench command writes bench.txt beside the new evidence. Round zero warms up. Each later round compares two Rust timings with one K timing and checks the sum. RSS is a combined peak.

24 cases passed on optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 143 of 208 sites with 65 residual. The default check refused 6 directed Wasm edits. The separate seed 1 kmutate run refused 8 of 8 edits. See oracle/mutations.tsv for outcomes.

To repeat the separate campaign, set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it before running the command. The driver compares each temporary copy with the committed answers in Wasm.

`kmutate painter.lsrk --root . --run './check.sh mutant' --seed 1 --max 8`

Scaffolding comprises 6 local Rust adapter lines, 83 other local harness and benchmark lines, 97 generated K vector lines and 4 check script lines. The shared runner, Wasm replay and timing loop add 271 lines counted once under game/web/store. These and generated ABI bindings receive no implementation credit.
