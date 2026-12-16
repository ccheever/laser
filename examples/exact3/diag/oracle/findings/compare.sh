if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
work="$s/findings"
mkdir -p "$work"
cp shared/findings.lsrk vendor/base/text.lsrk oracle/findings/client.lsrk "$work"
"$LASER" build "$work/client.lsrk" --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libclient.a" --json >"$work/build.json"
export CLIENT_ABI="$work/abi/client.rs"
crate=exact_diag
source oracle/link.sh
rustc --cfg compare --edition 2021 -C opt-level=3 -C lto=thin -C codegen-units=1 -C panic=abort -L "$work" -l static=client "${args[@]}" --extern "$crate=$oracle_lib" oracle/findings/compare.rs -o "$work/compare"
"$work/compare" "$work/vectors"
cmp "$work/vectors" oracle/findings/vectors
