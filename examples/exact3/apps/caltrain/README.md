# Caltrain host

| Rust surface | K counterpart and owner |
|---|---|
| SOURCE, compile, build | CAL_SOURCE, cal_source and cal_step select the app contract and order path compilation, snapshot enumeration and baking. The compiler and snapshot provider own plans and diagnostics. |
| MonospacePlatform, StyledPlatform::measure | cal_measure borrows UTF-8 and the first run size, counts scalar columns and publishes three metric words. |
| host_inputs | cal_input supplies the viewport, font and Web column. The host owns the boxed platform. |
| drain_calls, RefSource::query | cal_step orders take, answer, delivery and run. It counts calls, accepts cancellation and borrows the engine, capabilities and data provider for one drain. |
| present | cal_step selects acknowledgment of the pending revision. The engine owns the queue, the caller receives the revision. |
| boot_at, boot | cal_step selects construction, open, drain and present. The caller receives the engine only on success. |

The benchmark compares measuring a mixed Unicode paragraph through the platform trait.

## Running and scope

The platform borrows UTF-8, the adapter coalesces runs and K validates each scalar before publishing metrics. Rust performs the requested compiler, snapshot, engine and scene calls. The integrated test uses the unchanged K data port with its 276-line Rust adapter. The second test run omits the reference app. The build-time extraction of SOURCE is solely for its Rust const declaration.

Use the pinned Exact3 checkout as `RUST_TREE`. Supply `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` from the lane environment.

- `./check.sh` rebuilds the oracle, compares frozen vectors, runs Native, ASan/UBSan, Pilot, Wasm, mutations and the Rust adapter tests, then writes [evidence](evidence.json).
- `./check.sh k` builds the native and Wasm libraries with Lean without requiring the Rust checkout. [Source order](oracle/order) lists the joined inputs.
- `./check.sh bench` prints paired samples. [Research](research.md) records the comparison and its limits.

[Coverage](coverage.csv) stops at rung 2. No other crate at the pin depends on this app. The upstream tests run unchanged through the adapter. They cannot supply the missing downstream suite.

Local scaffolding has 159 Rust harness and benchmark lines, 202 Rust adapter lines, 172 Python lines, 13 JavaScript lines, 4 shell lines and 49 private K test lines. These counts exclude frozen vectors, generated bindings and vendor code.
