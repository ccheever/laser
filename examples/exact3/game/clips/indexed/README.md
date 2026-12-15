# Indexed curves

| Rust API | K contract | Owner |
|---|---|---|
| InPlay (clip, position, weight), InPlay::paired | gci_pair reads clip ID and length, 16.16 position and weight | Caller lends checked animation data, K decides refusal |
| Work (nodes, curves, keys), Default | gci_sample counters starting at zero | Each invocation, visible in development |
| sample_nodes, sample_joints | gci_sample with direct or joint addressing | K validates before writing, resolves rest and tracks, searches, interpolates, blends and publishes poses into caller storage |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.
