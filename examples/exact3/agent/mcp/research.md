# MCP port observations

The first slice is the numeric bound shared by list_contract_files and
check_source. Rust classified 94 inputs, including the two huge u64s in
tests/dev_preflight.rs. The optimized, sanitizer, Pilot and wasm32 replays
agreed. Each of four inclusive-boundary mutations failed. K needs one
u64 argument, a boolean and no heap. The oracle validates acceptance
through real sessions and Contract rather than calling a private parser.
No timing conclusion follows from comparing those two different jobs.

On this host Cargo artifacts live under build rather than deps. The
first standalone rustc attempt reported E0463 for exact_agent_mcp and
serde_json. The harness stages Cargo's reported artifacts. Separate
stock and overlay builds must finish in sequence. Clang looked for
wasm-ld-21 and failed with "posix_spawn failed: No such file or directory".
The check links that name to the installed Rust toolchain's wasm-ld.
