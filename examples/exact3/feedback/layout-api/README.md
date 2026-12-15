Run `laser build multi3.lsrk --target=wasm32 --release` on compiler
`2f0700f0` with LLVM 22. The function computes the upper 64 bits of
an unsigned product from four wrapping 32-by-32 products and carries.
LLVM 22.1.6 folds these into `mul nuw i128` and a shift by 64. Wasm
lowering then references `__multi3`, which the freestanding link
cannot resolve. The same source links with Ubuntu clang 18.1.3.
I expected a standalone Wasm module using i64 operations with no
runtime imports. This is the high half of layout/unit's `lu_product`.
The checked u64 multiply helper fixed by item 19 is never called.
