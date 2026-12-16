# game/android/surface-ffi in Laser K

This experimental port is partial. The table covers the public Rust surface. See [coverage.csv](coverage.csv) for the highest evidence rung of each file.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| RawJavaVm, android_window, jni_on_load | as_bridge steps on a borrowed job | Rust owns the clone, ManuallyDrop, AndroidWindow transfer and JNI registration |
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

The harness has 976 lines of Rust, Python and JavaScript, including 523 Rust lines. The adapter has 134 additional lines including its installation scripts. The committed vectors and contract probes occupy 299 lines. These counts exclude generated bindings. None count as ported code.

K writes the SDK key, clears the property buffer and parses the response. Rust calls the property service. Both sides encode the bridge sequence. The mock check alters one K output at a time and requires a corresponding change at a public method or the service boundary.

## Audit checks

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the rerun and limits. The full check verifies the installed Rust bodies against oracle/entries.json and compiles one bypass per entry. After changing an adapter, review each changed body before updating its SHA-256 digest. The behavioral comparisons run independently. Use `./check.sh replay` for the committed K vectors alone.
