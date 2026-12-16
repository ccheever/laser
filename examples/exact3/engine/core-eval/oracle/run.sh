set -eu
(cd "$S/ref" && cargo build -p exact-core-eval --release --offline --locked --message-format=json > "$S/libs.json")
python3 -B oracle/libs.py "$S/libs.json" search > "$S/search.txt"
test -s "$S/search.txt"
artifact() { python3 -B oracle/libs.py "$S/libs.json" "$1"; }
# Cargo can place each dependency in its own output directory.
search=()
while IFS= read -r flag; do search[${#search[@]}]="$flag"; done < "$S/search.txt"
rustc --edition=2021 -O oracle/main.rs -L "$S/out" -l static=ce "${search[@]}" --extern libm="$(artifact libm)" --extern exact_plan="$(artifact exact_plan)" --extern exact_core_eval="$(artifact exact_core_eval)" -o "$S/oracle"
"$S/oracle" "${1:-diff}" | tee "$S/direct.log"
