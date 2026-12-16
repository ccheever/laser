# game/android/surface-ffi in Laser K

This experimental port is partial. The table covers the public Rust surface. See [coverage.csv](coverage.csv) for the highest evidence rung of each file.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| RawJavaVm, android_window, jni_on_load | as_bridge with opaque VM and window handles | JNI owns VM, Vulkan consumes window reference |
| api_level | as_query and as_sdk | host lends NUL terminated property |
| AAudioOutputStream, open_aaudio_stream, MobileAudioStream.sample_rate_hz, request_start, request_pause, request_stop, is_disconnected, Drop | as_drive, as_notify, as_step, as_config, as_control, as_pull, as_wake, as_error | control thread owns stream until close joins callbacks, host executes NDK and atomic operations |

K advances the open job, whose AsStream record retains the pending operation, first error, original failure code and sample rate. The same job enters teardown when the driver drops a published stream. The driver retains the Arc, invokes the pull and wake closures, stores atomic values and calls the NDK. The mock NDK records host effects in a Linux process. It cannot certify Android lifetimes, ABI behavior or thread safety.

## Running

Load the pinned port environment and export RUST_TREE pointing at the Exact3 root. Run these commands from this directory. The harness writes build products under CARGO_TARGET_DIR and leaves the reference tree alone.

| Command | Purpose |
|---|---|
| `./check.sh` | Verify Lean, require exact reference vectors, run all three test builds, run wasm32 in Node, seed faults and run the adapter. Record evidence.json. |
| `./check.sh k-only` | Build and replay the committed vectors without a Rust tree. |
| `./check.sh harvest` | Refresh committed vectors from Rust and run the checks. |
| `./check.sh bench` | Print seven paired measurements and refresh baseline.json. |

The harness has 732 lines of Rust, Python and JavaScript, including 466 Rust lines. The adapter has 134 additional lines including its installation scripts. The committed vectors and contract probes occupy 299 lines. All of these counts exclude generated bindings. None count as ported code.

AsBridge in fields.lsrk owns the sequence of clone and transfer requests, and returns the exact signed registration result. The host supplies the borrowed raw VM, binds the product type and executes the platform calls. K prepares the complete property name and output buffer and interprets the returned bytes. The lib.rs claim covers this logic against mock platform symbols only. The AAudio module and real device integration remain partial.
