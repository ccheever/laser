# Clang never ends at a shuffle of known lanes, for WebAssembly

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-12-31

LLVM 22.1.8 and 23.1.8 run in circles while they build this for WebAssembly
[observed, 2026-12-31]. For Arm64 it takes 0.3 seconds, and so does WebAssembly if
the number in front is a parameter.

    pub fn endless(b: f32[16], m: u32, edit out: u32[16]):
    	let x = f32x16(-2147483648.0).even_pairs(f32x16(b)).order(15, 6, 4, 11, 2, 5, 10, 1, 7, 7, 8, 11, 8, 14, 6, 6)
    	out[0..+16] = x as u32x16 & u32x16(m)

    python3 -B r/laser.py build x.lsr --target wasm32 -o x.wasm

It takes a shuffle of two, one of which is known, then another shuffle, and then
`&` or `pick`. `sample` shows `DAGCombiner::visitVECTOR_SHUFFLE` and
`SimplifyDemandedVectorElts` again and again: each undoes what the other did. The
search over chains of operations (`r/tests/two_ops.py --wasm --deep 1`) met it
three times in about 350,000 functions. No result is wrong. Until then, load the
known lanes from a small table.
