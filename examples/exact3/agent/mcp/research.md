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

The session, commands, tools and preflight compile without the Rust tree
using ./check.sh k. Base 003 supplies JSON, UTF-8, integers and radix.
The join strips imports and gives the embedded receipt codec private
visibility to avoid exporting the same symbols as the operation archive.
The original link reported "duplicate symbol: laser_op_to_hex" and
"duplicate symbol: laser_op_from_hex". The operation and Contract schema
files are unchanged. K holds one private McpCall because its boolean and
record calls cannot cross the schema-only import boundary.

The main actions are pure until publication. A K step consumes a validated
request, the session catalog and ordered effect completions. A result can
request one effect, return a reply, or suppress a notification. The host
grows a short loan and retries the same pure step. No effects occur during
retry. Snapshot and approval are separate, and approval triggers a new
snapshot before any write. The host has to keep the handles and completion
records alive. Count and audit changes publish after the final completion.

The initial native integration missed two residual calls to N where the
loop over keys should have called mcp_next. The three-arm build stopped
with "[LSR0102] unknown K function `N`". Both calls have been corrected.
