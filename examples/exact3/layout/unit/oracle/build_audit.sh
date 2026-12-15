set -eu
d="$OUT_DIR"
cat vendor/base/{text,radix}.lsrk types.lsrk audit_{text,source,typed,table,output}.lsrk unit_throughout.lsrk >"$d/audit.lsrk"
"$LASER" build "$d/audit.lsrk" --release --target=native64 --lean --emit-abi "$d" --json >"$d/audit.json"
"$CC" -O3 -fPIC -ffp-contract=off -shared "$d/audit.c" -o "$d/audit.dylib"
# Exercise committed compact vectors and bounded local arenas without Rust.
python3 oracle/sweep.py audit >"$d/audit-sweep.log" 2>&1 || {
    tail -20 "$d/audit-sweep.log" >&2
    exit 1
}
