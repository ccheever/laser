set -euo pipefail
# Reduce only the storage dimensions in a separate test overlay.
python3 - <<'PY'
import os
from pathlib import Path
src=(Path(os.environ['OVERLAY'])/'markdown/src/lib.rs').read_text()
(Path(os.environ['D'])/'forced.rs').write_text(src.replace('u32::MAX as usize','16',1))
for before,after,count in [('u32::MAX as usize','1024',1),('const PART: usize = 1 << 20;', 'const PART: usize = 23;',1)]:
    if src.count(before)!=count:raise ValueError(before)
    src=src.replace(before,after)
(Path(os.environ['D'])/'narrow.rs').write_text(src)
PY
rustc --edition 2021 --crate-type rlib --crate-name port "$D/narrow.rs" \
    -L "native=$D/k" -lstatic=md -o "$D/libnarrow.rlib"
rustc --edition 2021 oracle/staged.rs --extern stock="$(cat "$D/rlib")" \
    --extern port="$D/libnarrow.rlib" -L "native=$D/k" -o "$D/staged"
"$D/staged"
for checks in yes no; do
    for debug in yes no; do
        rustc --edition 2021 -O -C "overflow-checks=$checks" -C "debug-assertions=$debug" \
            -A dead_code oracle/carry.rs -o "$D/carry"
        "$D/carry" "$checks"
    done
done
rustc --edition 2021 -O --crate-type rlib --crate-name port "$D/forced.rs" \
    -L "native=$D/k" -lstatic=md -o "$D/libforced.rlib"
rustc --edition 2021 -O oracle/paged_inputs.rs --extern stock="$(cat "$D/rlib")" \
    --extern port="$D/libforced.rlib" -L "native=$D/k" -o "$D/paged_inputs"
"$D/paged_inputs"
