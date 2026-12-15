export NORM_CAPTURE="$here/capture.bin"
python3 -B "$group/oracle/harvest.py" setup
(cd work && RUSTFLAGS="-Ldependency=$here" cargo test --offline --locked -p contract-syntax) >harvest.log 2>&1 || { tail -60 harvest.log; exit 1; }
python3 -B "$group/oracle/harvest.py" collect | tee calls.log
(cd "$RUST_TREE" && cargo build --offline --locked --release -p contract-syntax --message-format=json) >stock.json
python3 -B - <<'PY'
from pathlib import Path
import json
libs=[Path(f) for l in open('stock.json') for f in json.loads(l).get('filenames',[]) if f.endswith('.rlib')]
syntax,=[p for p in libs if p.name.startswith('libcontract_syntax')]
Path("lib.path").write_text(str(syntax))
Path("deps").write_text(''.join(str(p)+'\n' for p in sorted({p.parent for p in libs})))
PY
deps=()
while IFS= read -r d; do deps+=(-L "dependency=$d"); done <deps
rustc --edition 2024 -O -C panic=abort "$group/oracle/driver.rs" "${deps[@]}" --extern "contract_syntax=$(cat lib.path)" --extern "norm_ffi=$here/libnorm_ffi.rlib" -L "$here" -o driver
./driver | tee compare.log
