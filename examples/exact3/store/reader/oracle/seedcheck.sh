source "$LANE_ROOT/lane-env.sh"
set -euo pipefail
run() { python3 oracle/evidence.py "$@"; }
run 0 python3 oracle/seeds.py
run 1 "$LASER" build "$S/seeded.lsrk" --lean --release --target=native64 --emit-abi "$S/seeded" --static-lib "$S/libseeded.a"
run 3 bash oracle/adapter/run.sh seeded
