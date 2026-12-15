# Game asset experiment

The first slice uses the encoding and level inputs in compressed_model_picture.rs
and adds small sides and a deterministic LCG. It checks 268 rows, including the
ASTC block size mutation. See evidence.json. The chain loop has at most 32
levels. Explicit u64 operands preserve lengths on both targets.

The initial optimized [run](oracle/baseline.txt) alternated Rust and K for
200,000 chains per sample after warmup. Median elapsed times were 2.184 ms
and 3.091 ms. Both are scalar with no heap allocation in the loop. Combined
process high water was 2,500 KiB. The boundary is in the K time. This is a
loss on one workload without a noise control or integrated measurement.
Keep Rust in production.

The host's versioned clang linker needs the rustup wasm-ld frontend on PATH
and compiler_builtins for checked wide multiplication. Both are already
installed. Cargo builds under the Exact3 root toolchain, with dependencies
under build/*/*/out.
