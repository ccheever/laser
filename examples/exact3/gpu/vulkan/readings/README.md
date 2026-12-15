# Vulkan readings

K checks the actual opened directory owner and mode, derives the three launch durations in milliseconds and selects thermal discard status. Rust still performs file operations and clock sampling, formats messages and drives the benchmark. The isolated Unix test exposes the locked rustix dependency to Darwin. The original reading test bodies are unchanged.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 66 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 21 lines.

The physical reading runner depends on baked fixtures, real Vulkan and wgpu submissions and Linux or Android counters. The pinned validator is absent and the recording examples do not run on Darwin. The judge of saved records is a Rust control. No new device reading is claimed.

    cargo check --manifest-path gpu/Cargo.toml --offline --locked -p exact-gpu-vulkan --features corpus --examples
