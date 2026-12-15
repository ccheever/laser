set -euo pipefail
rustc --edition 2021 --test oracle/refusals.rs --extern exact_markdown="$(cat "$D/rlib")" -o "$D/refusals-stock"
"$D/refusals-stock"
