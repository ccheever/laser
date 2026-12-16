#!/usr/bin/env bash
set -euo pipefail
s="$EA_BUILD"
export TMPDIR="$s"
linker="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/host: //p')/bin/gcc-ld/wasm-ld"
export LASER_WASM_CC="${LASER_WASM_CC:-$(command -v clang)}"
if [[ -x $linker ]]; then
    # Rustup's lld-wrapper locates rust-lld relative to argv[0]. Preserve
    # the wrapper's original path even when clang looks up a versioned name.
    python3 - "$linker" "$s/wasm-ld" "$s/wasm-ld-$("$LASER_WASM_CC" -dumpversion | cut -d. -f1)" <<'PYTHON'
from pathlib import Path
from shlex import quote
import sys
for name in sys.argv[2:]:
    path=Path(name)
    path.unlink(missing_ok=True)
    path.write_text('#!/bin/sh\nexec '+quote(sys.argv[1])+' "$@"\n')
    path.chmod(0o755)
PYTHON
fi
export PATH="$s:$PATH"
python3 oracle/rejections.py
"$LASER" test shared_tests.lsrk inventory_tests.lsrk receiver_tests.lsrk --target=native64 --native-timeout-ms 3600000
python3 oracle/join.py "$s/api.lsrk"
python3 oracle/audit.py "$s/api.lsrk"
if [[ ${1:-} == replay ]]; then
    cat "$s/api.lsrk" oracle/replay.lsrk "$s/replay.lsrk" > "$s/replay_all.lsrk"
else
    python3 oracle/pack.py --committed
    cat "$s/api.lsrk" oracle/replay.lsrk "$s/stock.lsrk" > "$s/replay_all.lsrk"
fi
python3 oracle/audit.py "$s/replay_all.lsrk"
"$LASER" test "$s/replay_all.lsrk" --target=native64 --native-timeout-ms 3600000
for target in native64 wasm32; do
    "$LASER" verify "$s/api.lsrk" --target="$target" --lean --json > "$s/$target.json"
done
"$LASER" build "$s/api.lsrk" --target=native64 --release --lean --emit-abi "$s/abi" > "$s/native.log"
head -3 "$s/native.log"
"$LASER" build "$s/replay_all.lsrk" --target=wasm32 --release --lean --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$s/api.wasm"
node oracle/wasm.js "$s/api.wasm"
