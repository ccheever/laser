# Record the sf_advance transcripts of the adapter's explore and replay calls
# (oracle/adapter/visit.rs AdvanceLog) while the original Rust tests of
# exact-store-faults check their results. commit_vectors.sh keeps them as
# oracle/advance.bin.gz; oracle/advance_replay.rs replays them in regression.py.
set -euo pipefail
export ADVANCE_LOG="$S/advance.bin"
: >"$ADVANCE_LOG"
source oracle/adapter/prepare.sh advance
cargo test --offline --locked --release -p exact-store-faults -- --test-threads=2
python3 - "$ADVANCE_LOG" <<'PY'
import struct, sys
data = open(sys.argv[1], 'rb').read()
p = runs = calls = 0
while p < len(data):
    n = struct.unpack_from('<I', data, p)[0]
    p += 4 + 16 + n * 68 + 55 * 8
    runs += 1
    calls += n
assert p == len(data)
print(f'{runs} explore transcripts recorded ({calls} sf_advance calls)')
PY
