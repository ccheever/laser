# Vulkan access

K owns State::enter, per-stage visibility, sync2 legacy stage and access masks, convert_ticks and the Transfers::reserve choice between a tail and a new size class. See the word layouts beside each export. The native oracle compares the entire loan and supplies the K state and returned barrier to the original hazard tests.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 128 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 14 lines.

The pinned crate excludes macOS before creating Context. Driver buffers, timestamp queries, validation traces and readback need a supported Vulkan queue. These tests cannot qualify the pending submission overlay or the lifetime of mapped memory here.

    cargo test --manifest-path gpu/Cargo.toml --offline --locked -p exact-gpu-vulkan --lib -- --list
