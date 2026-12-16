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

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/surface`. The committed file is the recorded run. The shared driver is in game/web/store/oracle. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

10 tests passed on each of optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 5 of 5 sites, leaving 0 residual checks. The driver rejected 4 directed Wasm edits.

The native adapter controls cover 2 entries in oracle/entries.txt. The generator instruments calls in the local adapter sources and checks the list against that manifest. Each control build contains isolated alternatives selected one at a time in fresh processes. Perturbing the K result must change the comparison. Replacing the perturbed output with the Rust answer must then pass output comparison and fail that sensitivity requirement. These counts exclude calls wholly owned by upstream dependencies.

The separate seed 1 sweeps rejected 36 of 36 mutations. See oracle/mutation-inputs.json for the pin, inputs and counts. Set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it. From this directory repeat the main sweep with `kmutate surface.lsrk --root . --run './check.sh mutant' --seed 1 --max 40`.

Scaffolding includes 13 local Rust adapter lines, 64 other harness and benchmark lines, 230 K test and vector lines, and 4 shell lines. The shared harness adds 447 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
