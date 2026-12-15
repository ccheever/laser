# Vulkan queue

K decides the confirmed completion prefix, inspection stop, retirement count and legacy view releases, fault publication prefix and offscreen target admission. Rust supplies typed driver statuses, table state and serials. The oracle compares the original reap, publish_faults and offscreen_target implementations on these snapshots.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 100 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 10 lines.

The live GraphicsQueue needs a native Context and integrated command, allocation and presentation owners. Qualification, cancellation and re-creation require a real supported driver. The host manifest path also needs the full manifest decoder and shader registration, which these typed snapshots do not exercise.

    cargo test --manifest-path gpu/Cargo.toml --offline --locked -p exact-gpu-vulkan --lib -- --list
