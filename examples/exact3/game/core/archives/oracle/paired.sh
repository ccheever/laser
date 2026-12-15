# Link the original and a separate copy of the adapter against identical
# dependencies. This also keeps error and Store types identical on both sides.
set -eu
mkdir paired
(
cd paired
python3 "$AR_DIR/oracle/adapter/overlay.py"
python3 "$AR_DIR/oracle/controls.py"
externs=()
while read -r flag; do externs+=("$flag"); done < externs
CARGO_PKG_NAME=exact-game-core GC_ABI="$PWD/controls.rs" rustc --edition 2021 --crate-name backend --crate-type=rlib -Lnative="$out" "${deps[@]}" "${externs[@]}" integrated/game/core/src/lib.rs -o libbackend.rlib
rustc "${flags[@]}" -O -Lnative="$out" --extern backend=libbackend.rlib "$AR_DIR/oracle/generated.rs" -o generated
./generated > ../generated.log
cat ../generated.log
for implementation in exact_game_core backend; do
    rustc "${flags[@]}" -Lnative="$out" --extern backend=libbackend.rlib --cfg "$implementation" "$AR_DIR/oracle/controls.rs" -o "run-$implementation"
    "./run-$implementation" > "$implementation.log"
done
cmp exact_game_core.log backend.log
python3 "$AR_DIR/oracle/controls.py" test > ../controls.log
cat ../controls.log
)
