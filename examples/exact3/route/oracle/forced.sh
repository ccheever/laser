source "$LANE_ROOT/lane-env.sh"
source oracle/env.sh
"$LASER" build "$S/route.lsrk" --target=native64 --lean --force-all-checks --dev --emit-abi "$S/forced" > "$S/forced.log"
clang -O0 -ffp-contract=off -fsanitize=address,undefined -fno-sanitize-recover=all -I"$S/forced" "$S/forced/route.c" oracle/forced.c -o "$S/checked"
"$S/checked" < "$S/replay.bin"
