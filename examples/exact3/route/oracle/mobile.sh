# Optional cross-crate probes. Generate and test only in the lane's scratch tree.
set -euo pipefail
source "$(dirname "$0")/env.sh"
export D="$S/mobile-loans"
mkdir -p "$D/apple" "$D/android"
cp shared/columns.lsrk "$D/android/columns.lsrk"
cp shared/columns.lsrk "$D/apple/route_columns.lsrk"
ROUTE_WORK="$D/provider" bash shared/join_columns.sh
cp "$D/provider/route.lsrk" ../engine/core-engine/windows/bounds.lsrk "$D/apple/"
cp ../apple/shared/columns.lsrk ../apple/types.lsrk "$D/apple/"
(
    cd ../android/hybrid
    PYTHONPATH="$PWD/oracle" python3 - <<'PY'
import os, combined
from pathlib import Path
combined.joined(Path(os.environ["D"])/"android", ["navigation"])
PY
)
for side in android apple; do
    cp "oracle/mobile/$side.lsrk" "$D/$side/loan_test.lsrk"
    (cd "$D/$side" && "$LASER" test loan_test.lsrk)
done
