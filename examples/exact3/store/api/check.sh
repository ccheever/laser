#!/bin/bash
set -euo pipefail
source "$(cd "$(dirname "$0")/../../../../.." && pwd)/lane-env.sh"
export RUST_TEST_THREADS=3
id=sa
source "$LANE_ROOT/laser/examples/exact3/store/api/oracle/check.sh" "${1:-check}"
