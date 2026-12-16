set -euo pipefail
python3 oracle/adapter/overlay.py
(cd "$W/tree/game"; cargo test --offline --locked -p exact-game-post -p exact-game-sky --no-fail-fast) 2>&1 | tee "$W/integration.log"
