# Boundary checks

Stage these under scratch. These are isolated negative tests for the
compiler and the Rust consumer. Neither is included in production order.

```bash
D="$CARGO_TARGET_DIR/styles-repro"
mkdir -p "$D"
cp repro/*.lsrk vendor/base/006/text.lsrk "$D/"
"$LASER" verify "$D/reader.lsrk" --lean --json
"$LASER" build "$D/name.lsrk" --lean --release --emit-abi "$D" --static-lib "$D/libname.a"
BINDINGS="$D/name.rs" rustc --edition 2021 --emit metadata -o "$D/consumer.rmeta" repro/consumer.rs
```

The first verification reports K_ALLOC_IMPORT because the imported
interface lacks the allocation bound. Joining the definitions suffices.
The final compilation reports E0015. The integration harness uses the K
library to generate the original GROUPS constant's name table before
building the consumer.
