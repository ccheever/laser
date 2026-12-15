# The surrounding environment selects the compiler, tree and scratch.
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
# The raw rustc oracles need ordinary rlibs, including on macOS.
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export KPORT="${KPORT:-$PLAN_SRC/oracle/pins}"
cd "$RUST_TREE"
export RUST_TREE="$PWD"
export PLAN_RUSTC="$(rustup which rustc)"
export PLAN_TOOLCHAIN="$("$PLAN_RUSTC" --version)"
python3 - <<'PY'
import os
from pathlib import Path
import re
pin = re.search(r'(?m)^channel\s*=\s*"([^"]+)"', Path('rust-toolchain.toml').read_text())[1]
assert os.environ['PLAN_TOOLCHAIN'].split()[1] == pin, (pin, os.environ['PLAN_TOOLCHAIN'])
PY
