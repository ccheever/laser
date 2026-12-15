# Location experiment

The first slice compares 10,000 conversions of u32 to WindowPolicy and back,
including all variants and a seeded xorshift stream. One three-arm test passed.
Changing the upper bound from <=3 to <3 fails test_loc_policy in all arms.
Lean approved 6/6 sites. This scalar slice allocates nothing.

Initial toolchain failures were resolved locally. The default SDK caused
`ld64.lld: error: could not load TAPI file ... unknown target arm64e.x1-macos`.
The installed 26.5 SDK links. Apple ar reported `illegal option -- D` so the
harness compiles emitted C directly. Rustc outside the pin gave E0514, missing
derive search paths gave E0463 and the system linker reported
`Unknown attribute kind (105)` reading LLVM 23 bitcode. The pinned rustc with
thin LTO and all dependency paths works.
