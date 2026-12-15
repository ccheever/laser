if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
export LC_ALL=C
"$LASER" build "$s/port.lsrk" --release --lean --target=native64 --emit-abi "$s/abi" --static-lib "$s/libport.a" --json > "$s/build.json"
export BINDINGS="$s/abi/port.rs"
crate=exact_$(basename "$PWD" | tr - _)
source oracle/link.sh
rustc --edition 2021 -C opt-level=3 -C lto=thin -C codegen-units=1 -C panic=abort -L "$s" -l static=port "${args[@]}" --extern "$crate=$lib/lib$crate.rlib" oracle/check.rs -o "$s/check"
if [ "${1:-}" = bench ]; then
    command time -l "$s/check" bench
else
    "$s/check"
fi
