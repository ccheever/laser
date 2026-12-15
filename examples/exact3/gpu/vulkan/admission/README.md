# Vulkan admission

K owns the fullDrawIndexUint32 check, binding alignment and range, compute workgroup limits, transfer footprint, transient constraints and texture limits including mip byte counts. The format arithmetic uses the vendored device implementation unchanged. The oracle compares refusal categories and returned sizes. Rust retains public diagnostic formatting.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 111 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 11 lines.

ValidationView, live resource and shader tables and the physical format snapshot are required to run preflight in command order. The ASTC integration target only executes on Linux or Android and the library gate excludes Darwin. This host cannot run either the frame comparison or the validation-enabled ASTC dispatch.

    cargo test --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --lib --test astc_zero_init -- --list
