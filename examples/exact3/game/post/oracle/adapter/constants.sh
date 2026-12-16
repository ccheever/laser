set -euo pipefail
rustc --edition 2021 -L "$W" -lstatic=gp oracle/adapter/constants.rs -o "$W/constants"
"$W/constants" >"$W/constants.txt"
