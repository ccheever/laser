set -euo pipefail
KABI="$S/cut/cut.rs" rustc -O --edition=2021 -C panic=abort oracle/base_case.rs -L "$S" -l static=cut -o "$S/base_case"
"$S/base_case"
