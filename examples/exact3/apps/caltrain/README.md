# Caltrain host

| Rust surface | K counterpart and owner |
|---|---|
| SOURCE, compile, build | CAL_SOURCE, cal_source and cal_step select the app contract and order path compilation, snapshot enumeration and baking. The compiler and snapshot provider own plans and diagnostics. |
| MonospacePlatform, StyledPlatform::measure | cal_measure and cal_chunk borrow UTF-8 and the first run size, count scalar columns and publish three metric words. |
| host_inputs | cal_input supplies the viewport, font and Web column. The host owns the boxed platform. |
| drain_calls, RefSource::query | cal_step orders take, answer, delivery and run. It counts calls, accepts cancellation and borrows the engine, capabilities and data provider for one drain. |
| present | cal_step selects acknowledgment of the pending revision. The engine owns the queue, the caller receives the revision. |
| boot_at, boot | cal_step selects construction, open, drain and present. The caller receives the engine only on success. |

The adapter lends up to 64 KiB at a time and splits only at UTF-8 boundaries. K carries line and column counts across regions and style runs. K validates the input, wraps at Unicode scalar boundaries and publishes three metric words. K directs the four-word operation state. Rust holds opaque resources and forwards the requested Contract, engine, carrier and scene operations. The integrated build also uses the K Caltrain data provider. The first suite compares each real measurement with Rust and the second links without the reference app. Build-time extraction serves the Rust SOURCE constant only.

One million generated cases cover UTF-8, malformed bytes, newlines, empty runs and IEEE inputs. NaN results compare by class. Every other result compares by bits, including both signs of zero. Replay tests include cancellation, unavailable revisions and the distinct debug and release verdict policies.

## Reproduce

Use the pinned lane environment. Set `RUST_TREE` to the Exact3 checkout and keep build products under `CARGO_TARGET_DIR`. The [evidence](evidence.json) records the compiler and Rust versions, commands and counts. The check compares shared files with the newest published base snapshot. It validates every named test in the compiler’s version 2 report. A timeout, missing test or incomplete entry fails the check, including during fault injection. [Source order](oracle/order) describes the join.

- `./check.sh` runs locked offline Cargo tests, regenerates the answers in scratch, checks the committed vectors, runs the native, sanitizer, Pilot and Wasm replays, and checks the adapters. Each early-return control must change an observed result or fail a test. A separate control must detect a correct Rust answer that skips K on one branch. See the [audit response](AUDIT-RESPONSE.md).
- `./check.sh k` builds native and Wasm with Lean without reading the Rust checkout.
- `./check.sh replay` joins the sources and tests the copied tree against committed vectors on Wasm. From the crate directory run the following for each implementation file, including files that contain only constants.

```sh
kmutate lib.lsrk --root . --run 'python3 oracle/check.py replay'
```

[Mutation results](oracle/kmutate.tsv) list the sampled faults. `./check.sh bench` prints paired timings and allocation totals. See [research](research.md) for limitations.

[Coverage](coverage.csv) stops at rung 2. The crate's own tests pass through K. No real dependent at the pin supplies the additional suite required by rung 3.

## Scaffolding

The local harness and benchmarks use 382 Rust lines, 307 Python lines, 13 JavaScript lines and 4 shell lines. The application adapter adds 239 Rust lines. The private K tests use 133 lines. These counts exclude generated bindings, vector data and vendor code. The dependency adapters add 287 vendored Rust lines.
