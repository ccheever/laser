# Vulkan windows

K chooses a supported pre-transform, rotation vertex, rotated extent, single advertised format, alpha, image count, usage and suboptimal-turn retention. Rust real configuration expressions run on synthetic capabilities with a supplied conversion capability and no physical device. Compare refusal classes in source order.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 73 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 14 lines.

WSI integration requires a surface loader, native window owner and submitted images. The stock Android surface-tests build also fails at host_window.rs with E0599 for Attachment::Window. Display, fence and pixel cases cannot be qualified on Darwin.

    cargo check --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --target aarch64-linux-android --features frame-pacing,runtime-creation,borrowed-presentation,surface-tests
