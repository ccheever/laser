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

Run from this directory with the pinned rustc and K_PIN and EXACT3_PIN exported. The shared driver in game/web/store/oracle uses offline locked Cargo. The default check writes evidence.json to `$CARGO_TARGET_DIR/tiny/surface/`. The file here is the recorded run. Use `./check.sh build` for the standalone K builds without a Rust tree. The bench command writes bench.txt beside the new evidence. Round zero warms up. Each later round compares two Rust timings with one K timing and checks the sum. RSS is a combined peak.

10 cases passed on optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 5 of 5 sites with 0 residual. The default check refused 4 directed Wasm edits. The separate seed 1 kmutate run refused 36 of 36 edits. See oracle/mutations.tsv for outcomes.

To repeat the separate campaign, set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it before running the command. The driver compares each temporary copy with the committed answers in Wasm.

`kmutate surface.lsrk --root . --run './check.sh mutant' --seed 1 --max 40`

Scaffolding comprises 13 local Rust adapter lines, 64 other local harness and benchmark lines, 230 generated K vector lines and 4 check script lines. The shared runner, Wasm replay and timing loop add 271 lines counted once under game/web/store. These and generated ABI bindings receive no implementation credit.
