# Web picture calls

| Rust | K | Owner |
|---|---|---|
| Shelf, Pictured::pictures | wp_next shelf request | Asset owns Shelf. The game adds producers through the session callback. |
| shelve | wp_next, wp_size, wp_write | K orders input transfer, shelving, wanted lookup and little-endian digest publication. Web owns both buffers. |
| record | wp_next record request | K orders input transfer and record delivery. Session takes the bytes. |
| absent | wp_next health and missing requests | K short circuits on unhealthy sessions. Web retains the refusal. |
| upload | wp_next upload and encode requests | K selects recorded encoding on success. Web owns the frame. |
| bound | wp_next layer request | K requests a development bound. Renderer retains it. |
| export! including arrived, pictures_facts, layer_bound | wp_next, wp_arrived, wp_facts | Macro binds shell symbols. K selects calls and returns asset identity and arrival status. |

Benchmark a missing record report on an empty session.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for alternating optimized pairs with matching outputs. Report raw wall time and process peak RSS without a parity claim. A trap discards unpublished work.

`wp_start` requests consumption of the session input before shelving or recording. `wp_next` emits a follow-up only after success. Returning zero ends the call with the current session result. `wp_write` checks the loan before touching the output. The compiler generates the K bindings. The Rust macro and dispatcher retain the web ABI, opaque error objects and game function pointer.

## Reproduction and scaffolding

Point RUST_TREE at the pinned Exact3 root and use a dedicated CARGO_TARGET_DIR. The driver replaces its scratch copy in CARGO_TARGET_DIR/ports/game. It reads the game lockfile and needs the offline registry, Rust 1.100.1, Python 3, Node, clang and llvm-ar. The release shell check also needs the wasm32-unknown-unknown Rust target and a Wasm-capable clang beside llvm-ar. The benchmark uses macOS /usr/bin/time -l. The compiler pin comes from KPORT/compiler-pin, LASER_PIN or the Git revision of the compiler checkout. The Rust pin comes from EXACT3_PIN or the reference checkout. Evidence also records the actual rustc version and compiler binary SHA-256.

The Rust oracle has 117 lines and the Rust adapter has 90 lines including declarations and comments. The benchmark adds 9 Rust lines. The shell, Python and Node drivers use 274 lines. Handwritten K test helpers use 0 lines. Generated vectors, bindings, unchanged vendor files and all scaffolding are excluded from coverage.

## Mutation audit

Run from the crate directory with the same environment and an existing Cargo target directory. The driver reads the join manifest and committed vectors in each copy. It checks duplicate declarations before testing the joined suite. Raw results are in `oracle/kmutate-*.tsv`.

```sh
kmutate pictures.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
```
