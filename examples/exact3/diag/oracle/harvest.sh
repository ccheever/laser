if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
export PORT_DIR="$PWD"
unset EXACT_BLESS
export VECTORS="$s/vectors" CARGO_MANIFEST_DIR="$RUST_TREE/$(basename "$PWD")"
: > "$VECTORS"
export PROBE_ANSWERS="$s/adapter.answers"
cp oracle/wire.rs oracle/capture.rs oracle/adapter/probe.rs "$s"
python3 oracle/harvest.py "$s"
crate=exact_$(basename "$PWD" | tr - _)
source oracle/link.sh
rustc --edition 2021 -C opt-level=3 -C lto=thin -C codegen-units=1 -C panic=abort "${args[@]}" --extern "$crate=$oracle_lib" "$s/harvest.rs" -o "$s/harvest"
"$s/harvest" > "$s/harvest.log"
python3 oracle/build_vectors.py "$s"
wc -l "$VECTORS"
