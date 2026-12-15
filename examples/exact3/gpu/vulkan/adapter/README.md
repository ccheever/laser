# Vulkan adapter

K owns the preferred-device fold, selected-version bounds, full-width fence slot, terminal loss observation, Error::lost and modeled image sample and feature masks. Rust supplies the typed native results, provider calls and original candidate list. Only the version test without a live provider is replayed here.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 91 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 21 lines.

The pinned provider needs a live loader to open the required instance, enumerate its physical devices and recover a session. The Rust library excludes this host. Layer and confinement tests cover native calls and the shape of the original Rust sources, which a scalar decision replay cannot replace.

    cargo test --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --features runtime-creation --lib -- --list

## Native result ownership on compiler Update 6

The additional check compiles the unchanged native_result.rs as an oracle
and uses the K result types and renderer for the answer. The adapter
translates ABI words and lends storage. It has no diagnostic templates or
fallback. A skipped call returns no success bit and a replaced answer
flips the loss bit. Both must fail the real comparison. The K replay
includes every captured answer and short-storage controls. The joined
Wasm test checks the mutable buffer and guards a byte beyond its end.

The new files are shared/native_result.lsrk and adapter/reason.lsrk.
The existing worker code supplies ash result names and signed fallback.
The test-only Point variants occupy the same positions on every target.
The stored Refused range indexes a caller-owned byte arena. The backing
bytes must outlive the associated outcome. The runner also checks a
refusal longer than the bound for fixed messages.
