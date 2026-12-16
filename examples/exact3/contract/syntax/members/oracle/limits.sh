export CS_MODULES="$here/profiles.rs"
python3 - <<'PY'
import json, os
from pathlib import Path
stock = Path(os.environ["RUST_TREE"]) / "contract/syntax/src"
adapter = Path.cwd() / "work/contract/syntax/src"
paths = dict(original=stock/"idioms.rs", original_members=stock/"members.rs", ported=adapter/"idioms.rs")
for name in ("bridge","projection","loans","static_words"):
    paths[name] = adapter / (name+".rs")
Path("profiles.rs").write_text("".join(
    f"#[allow(dead_code)] #[path={json.dumps(str(path))}] mod {name};\n" for name,path in paths.items()))
PY
for checks in yes no; do
    flags=(-C debug-assertions=yes)
    if [[ $checks = yes ]]; then flags=(-C debug-assertions=no --cfg cs_checked); fi
    python3 "$src/oracle/driver.py" debug limits "limits-$checks" -C "overflow-checks=$checks" \
        "${flags[@]}" --extern "members_ffi=$here/libmembers.rlib" -L "dependency=$here"
    "./limits-$checks" | tee "limits-$checks.log"
done
python3 "$src/oracle/driver.py" release wide stock-wide
python3 "$src/oracle/driver.py" debug wide adapted-wide -L "dependency=$here"
./stock-wide > stock.bin 2>stock-wide.log
./adapted-wide > adapted.bin 2>adapted-wide.log
cmp stock.bin adapted.bin
cmp stock-wide.log adapted-wide.log
cat adapted-wide.log
