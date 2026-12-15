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

## Records and catalogue

The wire replay uses the unmodified hostile helpers. Row and whole-image
decoding share one K loop. Separate little-endian byte planes preserve the
low 16 bits after three differences. K owns binary search and its comparison
count. K uses linear palette lookup with a fixed 256-colour limit, trading
the Rust sorted index for less storage. No speed claim. The host still
owns the original tests. The first 429 vectors include 29 hostile cases.
The core join uses core's own frozen game/data digest and text dependencies.
Mixing in the newer text file causes gc_draw's no_trap certification to fail.
The original files are unchanged. GPU tags come from the device schema.

## Models

K admits geometry and motion in sequence and returns 15 boundaries for
14 borrowed spans. One validation suffices across owner moves. Record errors
on all triangle prefixes and indexed motion mutations agree, including
hostile key counts. The math dependency is a selection of unchanged
functions from vendor/game/math/vector.lsrk, joined with its types.
Scalar and record calls among those helpers require a join even with
native record imports. Use typed f32 locals for the rounding thresholds.
