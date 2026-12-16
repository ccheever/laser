if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
export PORT_DIR="$PWD"
export LC_ALL=C
"$LASER" build "$s/port.lsrk" --release --lean --target=native64 --emit-abi "$s/abi" --static-lib "$s/libport.a" --json > "$s/build.json"
export BINDINGS="$s/abi/port.rs"
crate=exact_$(basename "$PWD" | tr - _)
source oracle/link.sh
rustc --edition 2021 -C opt-level=3 -C lto=thin -C codegen-units=1 -C panic=abort -L "$s" -l static=port "${args[@]}" --extern "$crate=$oracle_lib" oracle/check.rs -o "$s/check"
if [ "${1:-}" = bench ]; then
    python3 - "$s/check" <<'PYTIME'
import resource, subprocess, sys
subprocess.run([sys.argv[1], "bench"], check=True)
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print("peak RSS bytes", rss if sys.platform == "darwin" else rss * 1024)
PYTIME
else
    # Cargo builds host-side TOML dependencies as native objects without LTO.
    rustc --edition 2021 -C opt-level=3 -C panic=abort -L "$s" -l static=port "${args[@]}" oracle/tables.rs -o "$s/tables"
    "$s/check" catalog "$s/catalog.bin"
    python3 oracle/cache.py "$s/catalog.bin" > "$s/rows.lsrk"
    tail -1 data.lsrk | cmp - "$s/rows.lsrk"
    echo "K catalogue matches the pinned diagnostic table"
    "$s/tables"
    rustc --edition 2021 -C opt-level=3 -C panic=abort -L "$s" -l static=port oracle/order.rs -o "$s/order"
    "$s/order"
    "$s/check"
fi
