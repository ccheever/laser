# Game input experiment

[observed] The scalar slice uses explicit binary32 bit rounding with a
magnitude guard. The unguarded seed overflowed at maximum finite. Two
tests passed in all three arms and on wasm32. The native oracle compared
100,012 results bitwise. No heap storage is involved. The initial native
link failed with `clang: error: invalid linker name in argument '-fuse-ld=lld'`
and the wasm link with `posix_spawn failed: No such file or directory`.
The game toolchain supplies both linkers. Clang needs a versioned wasm-ld
name, supplied locally by oracle/env.sh. Timing is reserved for the hub.
