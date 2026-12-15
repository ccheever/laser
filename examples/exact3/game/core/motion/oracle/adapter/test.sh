set -euo pipefail
pin=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$RUST_TREE/package.json")
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
bun --version > bun-version
mkdir hits-core hits-probe
python3 "$here/oracle/adapter/hits.py" instrument
export MOTION_ABI="$PWD/traced.rs" MOTION_TEXT="$PWD/generated.wgsl"
export CARGO_TARGET_DIR="$PWD/adapter-target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_ENCODED_RUSTFLAGS="-Lnative=$PWD"
python3 "$here/oracle/adapter/overlay.py"
cd integrated/game
for package in exact-game-core exact-game-clips; do
    MOTION_HITS="$TMPDIR/hits-core" cargo test --offline --locked -p "$package" > "$TMPDIR/$package.log" 2>&1 || {
        tail -65 "$TMPDIR/$package.log"
        exit 1
    }
    if [[ $package == exact-game-core ]]; then
        python3 "$here/oracle/adapter/probe.py"
    fi
    grep '^test result:' "$TMPDIR/$package.log"
done
