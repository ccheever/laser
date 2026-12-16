. "$GROUP/oracle/refusals.sh"
# The test modules stay at the pin. Append accessors only to scratch copies.
cp "$GROUP/oracle/"{reference,parts}.rs "$TMPDIR/"
mkdir -p "$TMPDIR/adapter"
cp "$GROUP/oracle/adapter/"{pack,description}.rs "$TMPDIR/adapter/"
for name in look_rows look_bake content_initialisers content; do
    cat "core/tests/$name.rs" "$GROUP/oracle/$name.rs" > "$TMPDIR/$name.rs"
done
cat "$GROUP/../history/oracle/loaded.rs" >> "$TMPDIR/content.rs"
python3 - "$TMPDIR/content.rs" <<'PYTHON'
import sys
from pathlib import Path
p=Path(sys.argv[1])
p.write_text(p.read_text().replace("../../store/tests/alloc.rs",str(Path.cwd()/"store/tests/alloc.rs")))
PYTHON
externs=()
if [[ ${CONTENT_ADAPTER:-0} == 1 ]]; then externs+=(--cfg content_adapter); fi
while IFS= read -r item; do externs+=("$item"); done < <(python3 -c 'import sys,json;print(*["--extern="+a["target"]["name"]+"="+f for a in map(json.loads,sys.stdin) if a.get("target",{}).get("name") in ("exact_game_data","exact_game_store") for f in a["filenames"] if f.endswith(".rlib")],sep="\n")' < "$TMPDIR/artifacts")
CARGO_PKG_NAME=exact-game-core rustc "${externs[@]}" --edition 2021 -A unused -Cdebug-assertions=yes "${libs[@]}" --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$TMPDIR/reference.rs" -o "$TMPDIR/reference"
