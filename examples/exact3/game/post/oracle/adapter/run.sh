set -euo pipefail
pin=$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$W/tree/package.json")
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
(cd "$W/tree/game"; cargo test --offline --locked -p exact-game-post -p exact-game-sky --no-fail-fast) 2>&1 | tee "$W/integration.log"
