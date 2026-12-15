# Decimal input experiment

The [study](../../llp/0040-exact3-port.research.md#decimal-input) describes
the remaining Rust paths and cost. Build in the pinned Exact3 workspace
using the [combined recipe](../exact3/README.md). To run this reader alone,
start on a fresh export with empty RUSTFLAGS and run just the decimal
iteration of the package loop. Export RUSTFLAGS and RUSTDOCFLAGS as shown.
From that directory use the same Rust toolchain to run these checks.

```bash
cargo test --offline --locked --release -p exact-num
rustc --edition 2024 -O --test "$K_ROOT/examples/decimal/parity.rs" \
    --extern=laser_decimal="$d/native-decimal/liblaser_decimal.rlib" \
    -o "$d/native-decimal/parity"
"$d/native-decimal/parity"
```

Repeat in a fresh directory with `--force-all-checks` added to the K build.
Use round-to-nearest, ties-to-even for the floating fast path. Signed
zero, infinities and NaNs cross as unsigned bits. Status 1 means empty
input and 2 means invalid input. A native error is a failed experiment.
