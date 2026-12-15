# Web lowering study

## Standard calls

The roster harness compiles the private Rust module verbatim against
the pinned plan crate. It uses the unit test's Stdlib::ALL input.
K uses the unchanged plan predicates and distinguishes four effects.
A malformed wire ordinal has a separate tag and fails closed.

[Eleven raw pairs](oracle/baseline.csv) follow one warmup. Each sample
classifies 100,000 passes of 63 calls with an identical checksum. Rust
took 5.57 ms at median and K 13.07 ms including the generated ABI.
Both classifiers use scalar locals, zero heap bytes and no retained
storage. This is a storage accounting baseline, not process RSS. The
Rust compiler can inline the match. The measurement includes K call
overhead and gives no reason to replace shipping Rust on speed.

The Linux Clang driver requests a versioned wasm-ld. The check supplies
an executable of that name under scratch forwarding to the available
linker from the pinned Rust toolchain.
