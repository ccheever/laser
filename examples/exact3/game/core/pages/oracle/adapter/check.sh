set -euo pipefail
export CARGO_TARGET_DIR="$w/build" CARGO_PROFILE_DEV_DEBUG=0
export PAGES_ABI="$w/abi/pages.rs" RUSTFLAGS="-Lnative=$w"
python3 "$g/oracle/adapter/overlay.py" "$w"
cd "$w/integrated/game"
for package in exact-game-core exact-game-physics-kinematic; do
    cargo test --offline --locked -p "$package" > "$w/$package.log" 2>&1 || {
        tail -65 "$w/$package.log"
        exit 1
    }
    grep '^test result:' "$w/$package.log"
done
