if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
work="$s/shared"
mkdir -p "$work"
cp shared/diagnostic.lsrk oracle/shared/client.lsrk "$work"
"$LASER" build "$work/client.lsrk" --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libclient.a" --json >"$work/build.json"
export CLIENT_ABI="$work/abi/client.rs"
crate=exact_diag
source oracle/link.sh
rustc --edition 2021 -C opt-level=3 -C lto=thin -C codegen-units=1 -C panic=abort -L "$work" -l static=client "${args[@]}" --extern "$crate=$oracle_lib" oracle/shared/compare.rs -o "$work/compare"
"$work/compare" "$work/vectors"
cmp "$work/vectors" oracle/shared/vectors
python3 oracle/shared/titles.py "$s/catalog.bin" > "$work/titles"
grep '^const DX_TITLES:' shared/diagnostic.lsrk | cmp - "$work/titles"
