set -euo pipefail
KABI="$S/full/full.rs" rustc -O --edition=2021 -C panic=abort oracle/base_case.rs -L "$S" -l static=full -o "$S/base_case"
"$S/base_case"
