# Vulkan clock

K computes display target phase, observation acceptance and wake requests, run rearming and terminal poll handling. The oracle compares against the unmodified State and worker polling functions including their wake count, retained error and update fields. Timestamps and rates are integers.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 65 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 9 lines.

FrameExecutor startup, retirement and deadline cases require the full queue and a real or injected update source. Hardware callbacks use Android Choreographer and ALooper. Darwin does not compile the crate library with frame-pacing, so the original integrated cases do not execute here.

    cargo test --manifest-path gpu/Cargo.toml --offline --locked -p exact-gpu-vulkan --features frame-pacing --lib -- --list
