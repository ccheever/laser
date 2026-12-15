# Replay port study

## Digest and envelope

The primary workload for this stage is 10,000 length-prefixed hashes of
the 1,891-byte legacy fixture per arm. Compare elapsed ns within each of
11 alternating pairs and retain every sample. Both arms borrow identical
storage and allocate no heap per hash. Each streaming state comprises six
64-bit words. This is a logical memory baseline, excluding stack spills,
allocator and process RSS. K includes the checked native call. The first
[run](oracle/bench.csv) took about 6.7 ms per K sample versus 5.7 ms
in optimized Rust. No parity claim on this shared machine.

The input is built with the pinned crate's malformed/cases.rs and legacy
fixture. Rust links the unmodified crate. Stock vectors are regenerated
under scratch and their SHA-256 is recorded. The comparison covers the
envelope up to its digest. A zero there does not validate a capsule.
Vendored game/data supplies streaming SipHash and byte matching. The core
types file is frozen. Both providers use private records or sums across
functions, requiring a fixed join even with native record import support.
The compiler pin comes from COMPILER.md. The source pin is supplied by
the lane because the reference tree has no .git directory.

Initial harness failures were missing transitive rlibs (E0463), missing
CARGO_PKG_NAME in components!, and 'clang: error: unable to execute
command: posix_spawn failed: No such file or directory'. Cargo uses
build/*/*/out on this host. Clang requests wasm-ld-21. A scratch link to
the toolchain's rust-lld supplies it. A nonunique mutation selector
also failed before the check targeted the replay call explicitly.
