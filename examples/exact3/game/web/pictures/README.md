# Web picture calls

| Rust | K | Owner |
|---|---|---|
| Shelf, Pictured::pictures | wp_next shelf request | Asset owns Shelf. The game adds producers through the session callback. |
| shelve | wp_next, wp_fits, wp_size, wp_write | K orders input transfer, shelving, wanted lookup and little-endian digest publication. Web owns both buffers. |
| record | wp_next record request | K orders input transfer and record delivery. Session takes the bytes. |
| absent | wp_next health and missing requests | K short circuits on unhealthy sessions. Web retains the refusal. |
| upload | wp_next upload and encode requests | K selects recorded encoding on success. Web owns the frame. |
| bound | wp_next layer request | K requests a development bound. Renderer retains it. |
| export! including arrived, pictures_facts, layer_bound | wp_start, wp_next, wp_seed, wp_live, wp_arrived, wp_facts | Macro binds shell symbols. K selects calls and returns asset identity and arrival status. |

Benchmark a missing record report on an empty session.

A trap discards unpublished work.

`wp_start` requests consumption of the session input before shelving or recording. `wp_next` emits a follow-up only after success. Returning zero ends the call with the current session result. `wp_write` checks the loan before touching the output. The compiler generates the K bindings. The Rust macro and dispatcher retain the web ABI, opaque error objects and game function pointer.

## Reproduction and scaffolding

Use the environment’s LASER, LASER_LEAN_CHECK and K_PIN or LASER_PIN. Set RUST_TREE to the pinned Exact3 root and EXACT3_PIN to its revision for an unpacked source tree. The full check accepts EXACT3_BASE as the reference fallback. It records the active compiler pin, binary SHA-256 and rustc version. The runner needs Python 3.9+, Node, clang, an archiver and the offline registry for the reference toolchain. CC and LLVM_AR can override native tools. The release web check needs the wasm32-unknown-unknown target and a clang that can emit Wasm. Set WASM_CC to override discovery.

Use a dedicated CARGO_TARGET_DIR. With none set the driver creates a temporary target and prints its location. The working game copy under audit-ports/game is replaced between runs. Files generated for this crate go under `$CARGO_TARGET_DIR/audit-ports/exact-game-web-pictures/`. The source tree remains unchanged. The checked-in evidence, oracle/k-only.json and bench.json are copies of completed scratch runs.

- `./check.sh` verifies K, runs native and Wasm checks, compares a fresh Rust harvest with the committed vectors, runs the mutation checks and integrates the adapter. It writes scratch evidence.json.
- `./check.sh k-only` builds and runs the K suite and Wasm smoke test with no Rust tree. It writes k-only.json.
- `./check.sh harvest` regenerates only scratch vectors.lsrk for inspection.
- `./check.sh bench` writes seven alternating release pairs to scratch bench.json. The workload records elapsed nanoseconds. The driver uses wait4 for each child and converts Linux KiB to bytes. On macOS the value already counts bytes.

Compare arithmetic NaNs by class. No test treats a computed NaN payload as a bit oracle. Finite output bits, signed zeros and serialized bytes must match exactly.

The pictures adapter checks wp_fits before allocating an output loan. Counts up to 536,870,911 fit the u32 byte extent. The next count is refused. The digest length calculation stays u64. The replay checks exact and short loans, empty lists, continuation order, refusal and the two development seed flags.

The Rust oracle and auxiliary tests use 118 lines. The Rust adapter uses 91 lines. The benchmark adds 9 Rust lines. The shell, Python and Node drivers use 363 lines. Handwritten K test helpers use 14 lines. Scaffolding, bindings, generated vectors and vendor files are excluded from coverage.

The Wasm build needs wasm-ld on PATH or in the active Rust toolchain’s gcc-ld directory. The full check also bypasses a K call in a separate scratch test after the normal runs. A compilation error cannot satisfy that negative control. The failing test names are recorded in evidence.json under skip_k. See [the audit response](AUDIT-RESPONSE.md) for the new checks.

## Mutation audit

Run from the crate directory. The replay driver joins the copy under test with its own committed vectors. See `oracle/kmutate-*.tsv` for individual outcomes.

```sh
kmutate pictures.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
```
