set -eu
python3 "$AR_DIR/oracle/adapter/overlay.py"
export CARGO_TARGET_DIR="$out/adapter-target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=0
export RUSTFLAGS="-Lnative=$out"
cd integrated/game
for package in exact-game-core exact-game-foresight; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -50 "$out/$package.log" | cut -c1-300
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
