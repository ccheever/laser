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

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/painter`. The committed file is the recorded run. The shared driver is in game/web/store/oracle. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

24 tests passed on each of optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 143 of 208 sites, leaving 65 residual checks. The driver rejected 6 directed Wasm edits.

The native adapter controls cover 1 entries in oracle/entries.txt. The generator instruments calls in the local adapter sources and checks the list against that manifest. Each control build contains isolated alternatives selected one at a time in fresh processes. Perturbing the K result must change the comparison. Replacing the perturbed output with the Rust answer must then pass output comparison and fail that sensitivity requirement. These counts exclude calls wholly owned by upstream dependencies.

The separate seed 1 sweeps rejected 8 of 8 mutations. See oracle/mutation-inputs.json for the pin, inputs and counts. Set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it. From this directory repeat the main sweep with `kmutate painter.lsrk --root . --run './check.sh mutant' --seed 1 --max 8`.

Scaffolding includes 6 local Rust adapter lines, 83 other harness and benchmark lines, 97 K test and vector lines, and 4 shell lines. The shared harness adds 447 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
