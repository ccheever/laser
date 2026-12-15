# Vulkan present

K classifies present completion, requests slot waits, resets and acquisition and handles retained images, effect failures, surface extent and the three-outstanding invariant. The presentation integration tests receive K queue classification and extent checks. Slot requests are compared separately against the pin with a scripted driver.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 80 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 10 lines.

The in-memory boundary does not render. Android and physical WSI fence, retirement and rotation cases require a working surface-tests target plus a qualified Vulkan device, and the queue and clock adapters remain partial.

    cargo check --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --target aarch64-linux-android --features frame-pacing,surface-tests
