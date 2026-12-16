# Assemble a sibling module in ROUTE_WORK. No Rust tree or generated bindings.
set -euo pipefail
export ROUTE_WORK="${ROUTE_WORK:-$CARGO_TARGET_DIR/route-shared}"
source "$(dirname "$0")/../oracle/join.sh"
cat shared/route_table.lsrk >> "$S/route.lsrk"
