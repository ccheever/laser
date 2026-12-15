# Shared by the check, benchmark and standalone Rust probe.
set -euo pipefail
: "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}" "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"
mkdir -p "$CARGO_TARGET_DIR"
R=$(cd "$RUST_TREE" && pwd -P)
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
D="$CARGO_TARGET_DIR/svg-parse"
mkdir -p "$D/abi"
export CARGO_TARGET_DIR D R TMPDIR="$D"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
crate=$PWD
deps="$CARGO_TARGET_DIR/release"

build_reference() {
    (cd "$R" && CARGO_PROFILE_RELEASE_LTO=off cargo build --offline --locked --release -p exact-svg-parse --message-format=json) >"$D/cargo.json"
    python3 oracle/reference.py
    OUT_DIR=$(cat "$D/schema-dir") cargo build --offline --locked --release \
        --manifest-path "$D/reference/Cargo.toml" --message-format=json >"$D/libm.json"
    python3 - "$D" <<'PY'
import json, sys
from pathlib import Path
d = Path(sys.argv[1])
dirs = set()
for name in ("cargo","libm"):
    for line in (d/(name+".json")).read_text().splitlines():
        a = json.loads(line)
        if a["reason"] != "compiler-artifact": continue
        for f in a["filenames"]:
            if f.endswith(".rlib"):
                dirs.add(str(Path(f).parent))
                if a["target"]["name"] == "libm":
                    (d/"libm-rlib").write_text(f)
(d/"search").write_text("".join(p+"\n" for p in sorted(dirs)))
PY
}

compile_driver() {
    local driver=$1 f
    shift
    local search=()
    while IFS= read -r f; do search+=(-L "dependency=$f"); done <"$D/search"
    (cd "$R" && rustc --edition 2024 -O -Cpanic=abort -Adead_code -Aunused_imports \
        "$crate/oracle/$driver.rs" "${search[@]}" \
        --extern "exact_svg_parse=$deps/libsvg_libm_reference.rlib" \
        --extern "platform_svg=$deps/libexact_svg_parse.rlib" \
        --extern "libm=$(cat "$D/libm-rlib")" -L "native=$D/abi" "$@" -o "$D/$driver")
}

rust_schema() {
    printf '%s/generated.rs\n' "$(cat "$D/schema-dir")"
}
source oracle/tools.sh
