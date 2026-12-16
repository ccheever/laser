# Build the optional projection provider alongside the standalone row reader.
set -euo pipefail
export ROUTE_WORK="${ROUTE_WORK:-$CARGO_TARGET_DIR/route-columns}"
cd "$(dirname "$0")/.."
bash shared/join.sh
cat shared/settled.lsrk >> "$ROUTE_WORK/route.lsrk"
cp shared/columns.lsrk "$ROUTE_WORK/"
