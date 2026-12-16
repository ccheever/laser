set -euo pipefail
python3 oracle/stock_text.py >"$W/text.rs"
rustc --edition 2021 -O "@$W/args" -L "$W" -lstatic=gp -lstatic=store -lstatic=stage oracle/generated.rs -o "$W/generated"
"$W/generated" "$1" | tee "$W/generated.json"
