# Ring fixture

The session has one exclusive caller. K owns the published length, arena
length, barrier bit, table and pending edits. The caller lends backing
storage, grows it on request and retires it after release. Output stays
valid until replacement or release. A short loan publishes nothing.
An unexpected trap discards the session.

| Rust public item | K entry and owner |
|---|---|
| Session, session_new, session_free | rf_new, rf_free initialize and retire the opaque session. The adapter holds its physical allocation. |
| input | rf_input resizes the initialized prefix. The caller fills the entire loan. |
| prepare | rf_prepare replaces pending changes or publishes one refusal with the submission and generation. |
| finish | rf_finish consumes one pending transaction on commit or rollback. |
| surface, set_capabilities | rf_surface, rf_caps update the K device table. |
| output, output_len | rf_output gives the live prefix length. The adapter lends its base pointer. |
| output_arena_len, output_staged | rf_arena, rf_staged read the last fixture metadata. |
| fixture, fixture_surface | rf_fixture, rf_surface_frame publish K recordings and metadata. |
| case | rf_case builds the EGPU frame in K. The Rust carrier projects bytes into device types. |

Run `./check.sh` with the port environment and RUST_TREE set to Exact3.
The benchmark alternates optimized Rust and K construction and
encoding of the two-pass indexed scene (case 14), comparing all bytes.

## Calling convention

The source list in `order` joins unchanged device and web fixture K
with three implementation files. All indices fit u32. A successful
encoder result is the number of bytes in the returned prefix. If it
exceeds capacity, grow the loan and repeat. Zero means an unknown
case. Use rf_unknown to get the original message. MAX u64 signals a
recording outside the slice domain and MAX minus one signals checked
slot overflow. Use checked multiplication in debug and wrapping in
release. The caller cannot retain a view after replacement.

Initialize a private word loan with rf_new. Grow it without losing
the prefix on initialization or surface allocation failure. Prepare
returns 1 for pending changes or 0 for a published rejection. On 2
grow the word loan and retry. On 3 supply 512 output bytes and retry.
Commit only after the host creation barrier succeeds. A failed
prepare drops even an earlier uncommitted candidate. A later surface
attachment survives rollback. Free once and discard all loans.

The Rust adapter owns the Box, backing Vec allocations, pointer
projection and translation of failure into a panic. Its case function
projects a completed recording into the dependent's Frame with device
decode. K owns recording construction, private storage, table offsets,
request ordering, validation and published bytes. This is experimental.
The Rust crate has zero tests. The full Metal build is blocked on the
missing shader compiler. See [research](research.md) for the subset run.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE. Use the pinned Rust toolchain with its wasm32-unknown-unknown
target. For a source export set EXACT3_PIN. The scripts need Python 3,
Cargo, Clang with Wasm support and Node. Cargo builds offline and locked.
Run `./check.sh` to compare the committed vectors, test three K builds,
verify with Lean, run Wasm, exercise the adapter and refresh
[evidence](evidence.json). The Metal tool failure is recorded separately.
Run `./check.sh bench` to refresh [raw samples](oracle/bench.csv).
The build and replay modes work without a Rust tree. To repeat each fault
sample use `kmutate case.lsrk --root . --seed 17 --run './check.sh replay'`
and repeat for indexed.lsrk and session.lsrk.

Scaffolding counts exclude generated bindings. The Rust vector harness
has 192 lines, generator 92, benchmark 34, adapter 124, build script 6
and Metal carrier 16. Private K tests take 51 lines and generated replay
takes 323 lines including those tests. Check and integration scripts take
258 Python lines, Wasm compiler capture 8, Metal isolation 16, Node 32
and the shell entry 4.
