# Vulkan walk

All direct tests in presentation.rs run with the present group K classification and extent entries. The check compares the names parsed from the pinned source to the actual calling threads. It repeats the same native comparisons, three-arm replay and mutation campaign as present. Count this campaign once in crate totals.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 0 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python checker has 27 lines.

The physical walk compares rendered images and synchronization against native WSI. It requires the platform surface-tests configuration and a real driver. The standalone in-memory sample does not cover the walk alphabet, physical witness sequences or the driver's direct idle-only guard.

    cargo check --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --target aarch64-linux-android --features surface-tests
