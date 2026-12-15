# Caltrain host

| Rust surface | K counterpart and owner |
|---|---|
| SOURCE, compile, build | cal_source and cal_step select the app contract and order path compilation, snapshot enumeration and baking. The compiler and snapshot provider own plans and diagnostics. |
| MonospacePlatform, StyledPlatform::measure | cal_measure borrows UTF-8 and the first run size, counts scalar columns and publishes three metric words. |
| host_inputs | cal_input supplies the viewport, font and Web column. The host owns the boxed platform. |
| drain_calls, RefSource::query | cal_step orders take, answer, delivery and run. It counts calls, accepts cancellation and borrows the engine, capabilities and data provider for one drain. |
| present | cal_step selects acknowledgment of the pending revision. The engine owns the queue, the caller receives the revision. |
| boot_at, boot | cal_step selects construction, open, drain and present. The caller receives the engine only on success. |

The benchmark compares measuring a mixed Unicode paragraph through the platform trait.

This is the target interface. See coverage.csv for verified work. Set RUST_TREE to the pinned Exact3 root and supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh and ./check.sh bench. Compare alternating optimized samples by median paired difference with a repeated Rust control. Keep shipping Rust until a win survives uncertainty on all primary and integrated workloads.
