# Vulkan corpus

The original seeded Rust generator supplies whole typed frames to the commands group K classifier. Each work kind, tail, recording and borrowed presentation decision is compared with the pinned Rust code. The harness also attempts the real shader bake and requires its exact missing-validator diagnostic on this host. This is supplemental native coverage with no newly credited Rust files.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 42 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python checker has 40 lines.

The corpus build stops at tests/support/bake_corpus.rs:37 with “provide the pinned validator with EXACT_SPIRV_VAL”. The required spirv-val is unavailable. After baking, parity still requires Vulkan and wgpu on the same adapter and validation-enabled device execution.

    cargo check --manifest-path gpu/Cargo.toml --offline --locked -p exact-gpu-vulkan --features corpus
