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
