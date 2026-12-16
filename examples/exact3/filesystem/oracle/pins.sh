set -eu
d="$TMPDIR/pin-client"
mkdir -p "$d"
cp shared/fs_pins.lsrk "$d/"
echo 'from "fs_pins.lsrk" import FsPins, FsPinResult, FsPinned, fs_pins, fs_pin_begin, fs_pin_finish, fs_pin_surface' > "$d/client.lsrk"
cat pin_tests.lsrk >> "$d/client.lsrk"
"$LASER" test "$d/client.lsrk" --json > "$d/results.json" || { cat "$d/results.json"; exit 1; }
python3 - "$d" <<'PY'
import json, sys
from pathlib import Path
root = Path(sys.argv[1])
r = json.loads((root/"results.json").read_text())
assert r["ok"] and r["test_report_version"] == 2 and r["passed"] > 0
entry, = r["entries"]
assert entry["status"] == "complete" and Path(entry["path"]) == root/"client.lsrk"
assert all(t["status"] == "passed" for t in entry["tests"])
print(r["passed"], "imported pin tests passed")
PY
"$LASER" build "$d/client.lsrk" --release --lean --emit-abi "$d/abi"
clang -std=c11 -O3 -ffp-contract=off -c "$d/abi/fs_pins.c" -o "$d/ops.o"
FS_PINS_RS="$d/abi/fs_pins.rs" rustc --edition 2024 -O oracle/pins.rs -C link-arg="$d/ops.o" -o "$d/compare"
"$d/compare"
