set -eu
source oracle/env.sh
cat $(cat modules) > "$S/ce.lsrk"
"$LASER" test "$S/ce.lsrk" --target=native64 2>&1 | tee "$S/core.log"
"$LASER" build "$S/ce.lsrk" --target=native64 --release --lean --emit-abi "$S/out" --static-lib "$S/out/libce.a" > "$S/build.log"
head -3 "$S/build.log"
d="$CARGO_TARGET_DIR/${PROFILE:-release}/deps"
rustc --edition=2021 -O oracle/main.rs -L "$S/out" -l static=ce -L "dependency=$d" --extern exact_plan="$(ls "$d"/libexact_plan-*.rlib | head -1)" --extern exact_core_eval="$(ls "$d"/libexact_core_eval-*.rlib | head -1)" -o "$S/oracle"
"$S/oracle" "${1:-diff}" | tee "$S/direct.log"
