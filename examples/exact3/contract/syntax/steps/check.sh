#!/usr/bin/env bash
set -euo pipefail
dir=$(cd "$(dirname "$0")" && pwd)
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR=$(cd "$CARGO_TARGET_DIR" && pwd)
here=$(mktemp -d "$TMPDIR/steps.XXXXXXXX")
cd "$here"
echo "$here"
python3 "$dir/oracle/stage.py"
python3 "$dir/../oracle/join.py" . lex tree members cursor steps
"$LASER" verify joined.lsrk --lean --target=native64 >verify.log
grep 'LEAN ' verify.log
if [[ ${1:-} == build ]]; then exit; fi
source "$dir/oracle/prepare.sh"
rustc --edition 2024 -O -C panic=abort "$dir/oracle/vectors.rs" "${deps[@]}" -o vectors
./vectors >launch.txt
cmp launch.txt "$dir/oracle/launch.txt"
python3 "$dir/oracle/replay.py" >launch_tests.lsrk
python3 "$dir/oracle/focus.py" joined.lsrk launch_tests.lsrk >tests.lsrk
"$LASER" test tests.lsrk | tee parity.log
sed 's/tag>=2 and tag<=11/tag>2 and tag<=11/' tests.lsrk >mutant.lsrk
if "$LASER" test mutant.lsrk >mutant.log 2>&1; then exit 1; fi
grep 'FAIL test_cs_launch' mutant.log | head -1
python3 "$dir/oracle/evidence.py"
