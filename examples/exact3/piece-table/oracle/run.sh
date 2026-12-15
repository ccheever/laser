if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
export LC_ALL=C
"$LASER" build "$s/port.lsrk" --release --lean --target=native64 --emit-abi "$s/abi" --static-lib "$s/libport.a" --json > "$s/build.json"
python3 oracle/observe.py "$s/abi/port.rs" "$s/probe.rs"
export PORT_DIR="$PWD" BINDINGS="$s/probe.rs"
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
    "$s/check"
fi
