set -eu
d="$OUT_DIR"
cat vendor/base/{text,radix}.lsrk types.lsrk audit_{text,source,typed,table,output}.lsrk unit_throughout.lsrk >"$d/audit.lsrk"
"$LASER" build "$d/audit.lsrk" --release --target=native64 --lean --emit-abi "$d" --json >"$d/audit.json"
"$CC" -O3 -fPIC -ffp-contract=off -shared "$d/audit.c" -o "$d/audit.dylib"
