set -eu
(cd "$S/ref" && cargo build -p exact-core-eval --release --offline --locked --message-format=json > "$S/libs.json")
artifact() {
  python3 - "$S/libs.json" "$1" <<'PY'
import sys,json
paths={p for a in map(json.loads,open(sys.argv[1])) if a.get('target',{}).get('name')==sys.argv[2] for p in a.get('filenames',[]) if p.endswith('.rlib')}
assert len(paths)==1,paths
print(paths.pop())
PY
}
# Cargo can place each dependency in its own output directory.
search=()
while IFS= read -r flag; do search+=("$flag"); done < <(python3 - "$S/libs.json" <<'PYTHON'
import sys,json,os
dirs={os.path.dirname(p) for a in map(json.loads,open(sys.argv[1])) for p in a.get("filenames",[])}
for d in sorted(dirs):
    print("-Ldependency="+d)
PYTHON
)
rustc --edition=2021 -O oracle/main.rs -L "$S/out" -l static=ce "${search[@]}" --extern libm="$(artifact libm)" --extern exact_plan="$(artifact exact_plan)" --extern exact_core_eval="$(artifact exact_core_eval)" -o "$S/oracle"
"$S/oracle" "${1:-diff}" | tee "$S/direct.log"
