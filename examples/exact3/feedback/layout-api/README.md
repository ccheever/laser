# High half of an unsigned product on wasm32

[observed] With compiler `335a4d45`, set `OUT` to a scratch directory and run

```sh
LASER_WASM_CC=clang-22 laser build multi3.lsrk --target=wasm32 --release --lean -o "$OUT/high.wasm"
```

The high half of `layout/unit`'s `lu_product` links and runs with Clang
and LLD 18.1.3 and with Clang 21.1.8 or 22.1.2 and LLD 22.1.6.
The compiler supplies `__multi3` when needed. A matching input definition
takes precedence. The high word matched all 49 input pairs in
[request 46](../COMPILER-REQUESTS.md#46-keep-high-and-guarded-products-in-freestanding-wasm32),
which also covers the layout join and guarded multiplication.
