set -eu
# Keep the reference tree read-only. Recreate the overlay from the exact
# Rust input for each harvest, including when a previous run was interrupted.
if ! test -f "$TMPDIR/overlay/.copied" || [ "${1:-}" = refresh ]; then
    python3 - <<'PY'
import os, shutil
from pathlib import Path
dst = Path(os.environ["TMPDIR"]) / "overlay"
if dst.exists():
    shutil.rmtree(dst)
shutil.copytree(os.environ["RUST_TREE"], dst, symlinks=True,
                ignore=shutil.ignore_patterns(".git", "target"))
(dst / ".copied").touch()
PY
fi
