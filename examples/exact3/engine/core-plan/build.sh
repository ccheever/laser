#!/usr/bin/env bash
# Build the native index from the K checkout alone.
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export LASER_CACHE_DIR="$LASER_CACHE_DIR/cp"
output="$CARGO_TARGET_DIR/core_plan_index"
mkdir -p "$output"
python3 -B - "$output/idx.lsrk" <<'PY'
from pathlib import Path
import sys
sys.path.insert(0, "oracle")
from trace import join
from schema import imported_owner
Path(sys.argv[1]).with_name("types.lsrk").write_bytes(Path("types.lsrk").read_bytes())
Path(sys.argv[1]).write_text(imported_owner(join()) + Path("index/owner.lsrk").read_text())
PY
cd "$output"
"$LASER" build idx.lsrk --release --lean --owner CpSizeIndex --emit-abi abi --static-lib abi/libcpindex.a
printf '%s\n' "$PWD/abi"
