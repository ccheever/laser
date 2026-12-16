set -euo pipefail
cd "$RUST_TREE/game"
libs=()
while IFS= read -r flag; do libs+=("$flag"); done < <(python3 "$g/oracle/deps.py" "$w/cargo.jsonl")
rustc --edition 2021 "${libs[@]}" --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$g/oracle/store.rs" -o "$w/store"
cd "$w"
./store > store.txt
cmp store.txt "$g/oracle/store.txt"
python3 "$g/oracle/store.py" "$g" | tee fixture.log
python3 "$g/oracle/join_sources.py" --store > projection.lsrk
"$LASER" build projection.lsrk --release --lean --target=native64 --symbol-prefix gc_projection_ --emit-abi projection --static-lib libprojection.a > projection.log
python3 "$g/oracle/symbols.py" | tee symbols.log
