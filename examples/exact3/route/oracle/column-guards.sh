set -euo pipefail
source "$(dirname "$0")/env.sh"
cp oracle/column_guards.lsrk "$S/columns/"
(cd "$S/columns" && "$LASER" test column_guards.lsrk)
