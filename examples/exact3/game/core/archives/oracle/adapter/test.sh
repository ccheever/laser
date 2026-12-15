set -eu
# The unmodified registration test runs the workspace's Bun checker.
version=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$RUST_TREE/package.json")
if [[ -n ${BUN_BIN:-} ]]; then
    export PATH="$(dirname "$BUN_BIN"):$PATH"
elif [[ -n ${HOME:-} && -x "$HOME/.bun-$version/bin/bun" ]]; then
    export PATH="$HOME/.bun-$version/bin:$PATH"
fi
bun --version > "$out/bun.log"
python3 "$AR_DIR/oracle/adapter/overlay.py"
export CARGO_TARGET_DIR="$out/adapter-target" CARGO_PROFILE_DEV_DEBUG=0
# Cargo separates encoded flags on ASCII unit separator, preserving spaces.
export CARGO_ENCODED_RUSTFLAGS="-Lnative=$out"
cd integrated/game
for package in exact-game-core exact-game-foresight; do
    python3 "$AR_DIR/oracle/limit.py" --both 3600 "$out/$package.log" cargo test --offline --locked -p "$package" || {
        tail -50 "$out/$package.log" | cut -c1-300
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
cd "$out"
mkdir comparison
cd comparison
(cd "$out/integrated/game"; cargo build --locked --offline --message-format=json -p exact-game-core -p exact-game-durable -p exact-game-drift) > cargo.jsonl
python3 "$AR_DIR/oracle/libs.py" > libs
deps=()
while read -r flag; do deps+=("$flag"); done < libs
libs="$CARGO_TARGET_DIR/debug"
flags=(--edition 2021 "${deps[@]}" --extern "exact_game_core=$libs/libexact_game_core.rlib" --extern "exact_game_durable=$libs/libexact_game_durable.rlib" --extern "exact_game_drift=$libs/libexact_game_drift.rlib")
source "$AR_DIR/oracle/record.sh"
python3 "$AR_DIR/oracle/vectors.py"
cmp vectors.tsv "$AR_DIR/oracle/vectors.tsv"
diff -rq "$out/trace" trace
cmp "$out/regressions.log" regressions.log
