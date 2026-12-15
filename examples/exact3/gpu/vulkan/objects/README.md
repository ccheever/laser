# Vulkan objects

K chooses completed cache victims in key order, lazy memory indices, per-stage and whole-pipeline hit flags and mip dimensions. The host owns the supplied sorted map and native handles. The Rust oracle removes the returned victim and checks the entire resulting map against evict.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 66 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 13 lines.

A real VkDevice, the adapter completion path and worker-owned Prepared handles are prerequisites for resource transactions and repairs. With the macOS library gate closed, these cases cannot observe object retention or destruction order on the driver.

    cargo test --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --lib -- --list
