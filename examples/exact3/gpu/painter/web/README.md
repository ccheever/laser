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

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/painter`. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

24 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (24 vectors). Lean approved 143 of 208 sites, leaving 65 residual checks. The check rejected 6 directed Wasm edits.

The native sensitivity check verified 1 controls in oracle/entries.txt. Each generated control binary selects a single change per process. Perturbing the K result must change the comparison. The Rust substitute must restore agreement. This measures the listed local sites and excludes upstream implementation calls.

The separate seed 1 sweeps rejected 8 of 8 mutations. See AUDIT-RESPONSE.md for the verified inputs and test categories. The shared driver is in game/web/store/oracle. To repeat the main sweep, export TINY_DRIVER as the absolute path of that run.py. Use `kmutate painter.lsrk --root . --fast './check.sh mutant' --run './check.sh replay' --max 8 --seed 1 --jobs 1`.

Scaffolding includes 6 local Rust adapter lines, 83 other harness and benchmark lines, 97 K test and vector lines, and 4 shell lines. The shared harness adds 527 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
