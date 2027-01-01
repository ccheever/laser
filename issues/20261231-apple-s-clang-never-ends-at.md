# Apple's Clang never ends at a comparison with some known lanes, for x86-64

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-12-31

Apple's Clang 21 runs in circles while it builds this for x86-64 with SSE4.1 and
without AVX2, as `--target x86_64-macos` does [observed, 2026-12-31]. LLVM 22.1.8
needs a second for all of it, and so does Apple's for `x86_64-linux`, with `-mavx2`,
or for Arm64. With 8 lanes it ends as well.

    pub fn endless(b: f32[16], edit out: u32[16]):
    	out[0..+16] = f32x16([b[0], b[1], -2147483648.0, b[3], 0.0, b[5], b[6], b[7], b[8], b[9], -2147483648.0, b[11], 0.5, b[13], b[14], b[15]]).eq(f32x16(-1.0))

    python3 -B r/laser.py build x.lsr --target x86_64-macos -o x.o

`sample` shows it in `combineX86ShufflesRecursively`: two rules of its back end undo
what the other one did. The search over pairs of operations
(`r/tests/two_ops.py lanes`, as x86-64 on a Mac with Rosetta) met it 23 times in
326,972 functions. No result is wrong. `build` could give Clang a time limit and say
which function it was. Until then, load those lanes from a small table.
