# Vulkan commands

K consumes typed device command tags. It determines Work, native-present tail, remaining recording work and borrowed-target acceptance in one pass. It also emits the two zero-block words and converts viewports to Vulkan coordinates. No serialized command bytes are decoded here.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 62 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 10 lines.

Executing the rest requires the live preflight view, resource and barrier tables, a native command pool and a driver to submit and read pixels. The borrowed presentation target includes an ignored driver test. The Rust library gate removes these cases on this host.

    cargo test --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --features borrowed-presentation,runtime-creation --lib -- --list
