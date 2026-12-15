# Game input experiment

[observed] The scalar slice uses explicit binary32 bit rounding with a
magnitude guard. The unguarded seed overflowed at maximum finite. Two
tests passed in all three arms and on wasm32. The native oracle compared
100,012 results bitwise. No heap storage is involved. The initial native
link failed with `clang: error: invalid linker name in argument '-fuse-ld=lld'`
and the wasm link with `posix_spawn failed: No such file or directory`.
The game toolchain supplies both linkers. Clang needs a versioned wasm-ld
name, supplied locally by oracle/env.sh. Timing is reserved for the hub.

[observed] Control lookup uses the Rust declaration order for physical
numbers and a separately sorted byte index for exact matching. The K
test rejected an inserted plus in each of the 150 names. Suggestions use
one edit-distance row and three scores, including lexical rank.

[observed] The merged rules put vectors first. oracle/record.rs wraps
the unmodified Rust crate at test time. All 78 integration cases ran through
the recorder. Their initial standalone build needed CARGO_PKG_NAME for
the core components macro. The unit module uses private helpers. Additional
public probes harvest those inputs and fragment faults separately. The
million-byte case is run by the original test and its vector records the
byte count and exact bounded sentence. Identical owner histories share
a replay function. The manifest maps every recorded owner to it.

[observed] Vendored the base text and number snapshot by Git revision
(the merged copy has no numeric label). Removed the local decimal reader,
shortest writer and UTF-8 walker. The first 110 checks on the bindings
subset passed all three arms including the vendor tests. All string and
numeric work stays in K. The shared Unicode tables increase source size.
