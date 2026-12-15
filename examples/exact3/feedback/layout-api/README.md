# High half of an unsigned product on wasm32

[observed] With compiler `9d7587d8`, Clang 22.1.2 and LLD 22.1.6, run
`LASER_WASM_CC=clang-22 laser build multi3.lsrk --target=wasm32 --release -o "$OUT/high.wasm"`
with `OUT` set to a scratch directory. The freestanding link gives
`undefined symbol: __multi3`. LLVM combines the four wrapping products
and carries in the high half of `layout/unit`'s `lu_product` into
`mul nuw i128` followed by a right shift by 64. The same file links
with Clang 18.1.3 and 21.1.8. Item 19's checked `u64` multiply is absent.

[Request 46](../COMPILER-REQUESTS.md#46-keep-high-and-guarded-products-in-freestanding-wasm32)
covers the joined layout build, the 16-bit carry split and a separate
guarded product that fails on all three Clang versions.
