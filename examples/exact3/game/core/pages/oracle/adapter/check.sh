set -euo pipefail
pin=$(node -p "require(process.env.RUST_TREE+'/package.json').packageManager.split('@')[1]")
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
export CARGO_TARGET_DIR="$w/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
python3 "$g/oracle/adapter/trace.py" "$w"
export PROJECTION_ABI="$w/projection-traced.rs"
export PAGES_ABI="$w/pages-traced.rs" RUSTFLAGS="-Lnative=$w"
export PAGES_CONSTANTS="$w/page_constants.rs"
rustc --edition 2021 -Lnative="$w" -lstatic=pages "$g/oracle/adapter/constants.rs" -o "$w/constants"
"$w/constants" > "$PAGES_CONSTANTS"
python3 "$g/oracle/adapter/overlay.py" "$w"
cd "$w/integrated/game"
if ! PAGES_TRACE=once cargo test --offline --locked -p exact-game-core --lib --test suite paged -- --show-output > "$w/probe.log" 2>&1; then
    grep -m1 -A12 -E 'error:|error\[|FAILED' "$w/probe.log" || tail -45 "$w/probe.log"
    exit 1
fi
grep '^test result:' "$w/probe.log"
python3 "$g/oracle/adapter/probe.py" "$w/probe.log"
for profile in debug release; do
    flags=(--no-fail-fast)
    if [[ $profile == release ]]; then flags+=(--release); fi
    for package in exact-game-core exact-game-physics-kinematic; do
        log="$w/$profile-$package.log"
        if ! cargo test --offline --locked -p "$package" "${flags[@]}" > "$log" 2>&1; then
            if grep -qE 'could not compile|error: linking|error\[' "$log" || ! grep -q '^test result: FAILED' "$log"; then
                grep -m1 -A12 -E 'error:|error\[' "$log" || tail -45 "$log"
                exit 1
            fi
            tail -45 "$log"
            touch "$w/integration.failed"
        fi
        grep '^test result:' "$log" || true
    done
done
cargo build --offline --locked -p exact-game-core --release --message-format=json > "$w/linked.jsonl"
source "$g/oracle/adapter/clients.sh"
python3 "$g/oracle/adapter/compare.py"
