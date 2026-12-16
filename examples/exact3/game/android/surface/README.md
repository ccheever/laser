# game/android/surface in Laser K

The application library has an immutable registry. The JVM and Android own all foreign handles. The caller retains game instances and stream lifetimes.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| InTree, Library::GAMES | gas_game, gas_name | K owns order, UTF-8 names, factory tags and absent optional fields. Drift and Grey Box provide hosted_from_args. |
| Library::window, Library::api_level | android_window, api_level | Android adapter over the surface FFI. |
| Library::open_audio | open_aaudio_stream | AAudio adapter wraps success as Some and propagates refusal. |
| JNI_OnLoad | jni_on_load | JVM adapter supplies the live VM. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

The shared driver lives in game/web/store/oracle. Generated evidence is under `$CARGO_TARGET_DIR/tiny/surface`. The oracle counts the registry and callback identity only. No platform method is simulated.

## Audit trail

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/surface`. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

10 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (10 vectors). Lean approved 5 of 5 sites, leaving 0 residual checks. The check rejected 4 directed Wasm edits.

The native sensitivity check verified 2 controls in oracle/entries.txt. Each generated control binary selects a single change per process. Perturbing the K result must change the comparison. The Rust substitute must restore agreement. This measures the listed local sites and excludes upstream implementation calls.

The separate seed 1 sweeps rejected 36 of 36 mutations. See AUDIT-RESPONSE.md for the verified inputs and test categories. The shared driver is in game/web/store/oracle. To repeat the main sweep, export TINY_DRIVER as the absolute path of that run.py. Use `kmutate surface.lsrk --root . --fast './check.sh mutant' --run './check.sh replay' --max 40 --seed 1 --jobs 1`.

Scaffolding includes 13 local Rust adapter lines, 64 other harness and benchmark lines, 230 K test and vector lines, and 4 shell lines. The shared harness adds 527 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
