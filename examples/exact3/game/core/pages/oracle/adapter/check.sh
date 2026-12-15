set -euo pipefail
pin=$(node -p "require(process.env.RUST_TREE+'/package.json').packageManager.split('@')[1]")
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
export CARGO_TARGET_DIR="$w/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export PROJECTION_ABI="$w/projection/projection.rs"
export PAGES_ABI="$w/abi/pages.rs" RUSTFLAGS="-Lnative=$w"
export PAGES_CONSTANTS="$w/page_constants.rs"
rustc --edition 2021 -Lnative="$w" -lstatic=pages "$g/oracle/adapter/constants.rs" -o "$w/constants"
"$w/constants" > "$PAGES_CONSTANTS"
python3 "$g/oracle/adapter/overlay.py" "$w"
cd "$w/integrated/game"
for profile in debug release; do
    flags=(--no-fail-fast)
    if [[ $profile == release ]]; then flags+=(--release); fi
    for package in exact-game-core exact-game-physics-kinematic; do
        log="$w/$profile-$package.log"
        if ! cargo test --offline --locked -p "$package" "${flags[@]}" > "$log" 2>&1; then
            tail -45 "$log"
            touch "$w/integration.failed"
        fi
        grep '^test result:' "$log" || true
    done
done
