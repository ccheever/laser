source "$LANE_ROOT/lane-env.sh"
source oracle/env.sh
here="$PWD"
cd "$S"
python3 "$here/oracle/pack.py"
"$LASER" build packed.lsrk --target=native64 --lean --release --emit-abi pnative > pnative.log
"$LASER" build packed.lsrk --target=native64 --lean --dev --force-all-checks --emit-abi pforced > pforced.log
clang -DPACKED -O3 -ffp-contract=off -Ipnative pnative/packed.c "$here/oracle/forced.c" -o pack-fast
clang -DPACKED -O0 -ffp-contract=off -fsanitize=address,undefined -fno-sanitize-recover=all \
    -Ipforced pforced/packed.c "$here/oracle/forced.c" -o pack-san
cat replay.bin pieces.bin > packed.bin
./pack-fast < packed.bin > pack-fast.log
./pack-san < packed.bin > pack-san.log
cat pack-fast.log pack-san.log
