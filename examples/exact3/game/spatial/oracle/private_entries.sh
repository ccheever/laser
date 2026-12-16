# Exercise private helpers in copies, without adding tests to the primary suite.
work="$dir/private"
mkdir -p "$work"
for side in stock adapter; do
  dst="$work/$side"
  mkdir -p "$dst/private_entries"
  extra=()
  src="$RUST_TREE/game/spatial"
  if [[ $side == adapter ]]; then
    src="$PWD/spatial"
    extra=(-L "dependency=$dir/glue" --extern "game_k=$dir/glue/libgame_k.rlib")
    cp "$here/oracle/adapter/exact.rs" "$dst/private_entries/"
  else
    cp "$src/tests/spatial/exact.rs" "$dst/private_entries/"
    cp "$src/examples/kept/readings.txt" "$dst/private_entries/"
  fi
  cp "$src/src/"*.rs "$dst/"
  cp "$src/examples/kept/readings.rs" "$dst/private_entries/"
  cp "$here/oracle/private_entries.rs" "$dst/"
  printf '\nmod private_entries;\n' >>"$dst/lib.rs"
  CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O --test -A warnings "@$dir/release.args" ${extra[@]+"${extra[@]}"} "$dst/lib.rs" -o "$dst/test"
  PORT_OBSERVE=1 "$dst/test" private_entries:: --show-output >"$work/$side.out" || { cat "$work/$side.out"; exit 1; }
done
