# Vulkan adapter

K owns the preferred-device fold, selected-version bounds, full-width fence slot, terminal loss observation, Error::lost and modeled image sample and feature masks. Rust supplies the typed native results, provider calls and original candidate list. Only the version test without a live provider is replayed here.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 91 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 21 lines.

The pinned provider needs a live loader to open the required instance, enumerate its physical devices and recover a session. The Rust library excludes this host. Layer and confinement tests cover native calls and the shape of the original Rust sources, which a scalar decision replay cannot replace.

    cargo test --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --features runtime-creation --lib -- --list
