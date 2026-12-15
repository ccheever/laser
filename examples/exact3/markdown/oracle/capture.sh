set -euo pipefail
export CARGO_MANIFEST_DIR="$R/markdown" LOG="$D/fixtures"
python3 oracle/capture.py
rustc --edition 2021 --test -O "$D/cases/markdown.rs" --extern exact_markdown="$(cat "$D/rlib")" -o "$D/capture"
: > "$LOG"
"$D/capture" --include-ignored --test-threads=1
rustc --edition 2021 --test oracle/refusals.rs --extern exact_markdown="$(cat "$D/rlib")" -o "$D/refusals-stock"
"$D/refusals-stock"
