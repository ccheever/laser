set -euo pipefail
source "$NUM_DIR/oracle/join.sh"
"$LASER" test "$d/direct.lsrk" --target=native64 --json > "$d/direct.json"
python3 oracle/results.py "$d/direct.lsrk" "$d/direct.json"
for target in native64 wasm32; do
  "$LASER" verify "$d/num.lsrk" --target="$target" --lean --json > "$d/$target.verify"
done
"$LASER" build "$d/num.lsrk" --release --lean --target=native64 --emit-abi "$d" --json > "$d/build.json"
"$LASER" build "$d/num.lsrk" --release --lean --target=wasm32 -o "$d/num.wasm"
python3 - <<'CHECK'
import json, os
from pathlib import Path
root = Path(os.environ["TMPDIR"])
build = json.loads((root/"build.json").read_text())
for target in ("native64", "wasm32"):
    report = json.loads((root/(target+".verify")).read_text())
    assert report["ok"] and report["lean_certify_ok"]
    approved, total = report["lean_approved_sites"], report["lean_total_sites"]
    assert (approved, total) == (build["lean_approved"], build["lean_total"])
    print(target, "Lean", approved, "of", total, "residual", total-approved)
CHECK

"$LASER" build "$d/direct.lsrk" "$@" --release --lean --target=native64 --emit-abi "$d" --json > "$d/replay-build.json"
"$LASER" build "$d/direct.lsrk" "$@" --release --lean --target=wasm32 -o "$d/tests.wasm"
mv "$d/direct.rs" "$d/bindings.rs"

cp oracle/check.rs oracle/generated.rs "$d"
bash oracle/bind.sh
clang -std=c11 -O3 -ffp-contract=off -fstack-usage -c "$d/direct.c" -o "$d/replay.o"
llvm-ar rcsD "$d/libreplay.a" "$d/replay.o"
cd "$RUST_TREE"
rustc --edition 2024 -O --crate-name k --crate-type rlib "$d/bindings.rs" -Lnative="$d" -lstatic=replay --out-dir "$d"
rustc --edition 2021 -Clto=thin -Ccodegen-units=1 -Cpanic=abort -O "$d/check.rs" --extern k="$d/libk.rlib" --extern exact_num="$d/stock-target/release/libexact_num.rlib" -o "$d/check"
cd "$d"
"$d/check"
node "$NUM_DIR/oracle/replay.mjs"
