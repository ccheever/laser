here=$1
cp "$here/oracle/fixtures.rs" suite.rs
python3 "$here/oracle/fixtures.py"
CARGO_PKG_NAME=exact-game-core rustc --test --edition 2021 -C overflow-checks=yes "${libs[@]}" \
    --extern exact_game_core="$rel/libexact_game_core.rlib" \
    --extern exact_game_drift="$rel/libexact_game_drift.rlib" suite.rs -o fixtures
./fixtures --test-threads=1 > fixtures.log || { cat fixtures.log; exit 1; }
