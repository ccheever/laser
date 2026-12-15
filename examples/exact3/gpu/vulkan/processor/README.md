# Vulkan processor

K owns the median, extrema, total ordering and mean_khz for typed snapshots. The check runs the unmodified processor tests with those calculations redirected to K. A computed NaN median is compared by class. Every other result, including signed zeros, is compared by bits. Only distinct numeric calls are replayed across the three K builds.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 38 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 9 lines.

The pinned tests also exercise cpuinfo parsing, record validation and host counters. The numeric adapter does not cover those paths. The identity-only case exercises no numeric entry. Live affinity, perf and procfs evidence needs a Linux or Android host. The original text reader and writer remain Rust controls.

    cargo test --manifest-path gpu/Cargo.toml --offline --locked -p exact-gpu-vulkan --test admission processor_tests:: -- --test-threads=1
