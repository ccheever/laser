set -euo pipefail
pin=$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$W/tree/package.json")
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
python3 oracle/adapter/trace.py
unset POST_CALLS
root=$PWD
cd "$W/tree/game"
test_packages=(cargo test --offline --locked -p exact-game-post -p exact-game-sky --no-fail-fast)
"${test_packages[@]}" 2>&1 | tee "$W/integration.log"
POST_CALLS=1 "${test_packages[@]}" -- --include-ignored --show-output --test-threads=1 >"$W/all.log" 2>&1
grep 'test result' "$W/all.log"
cd "$root"
python3 oracle/adapter/cases.py
