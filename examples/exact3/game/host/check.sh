#!/usr/bin/env bash
set -euo pipefail
export H PYTHONDONTWRITEBYTECODE=1
H=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
export GH_WORK
GH_WORK=$(mktemp -d "$CARGO_TARGET_DIR/gh.XXXXXXXX")
export TMPDIR="$GH_WORK"
echo "Build directory $GH_WORK"
mode=${1:-all}
case "$mode" in
    k) ;;
    all|bench|integrated)
        : "${RUST_TREE:?point RUST_TREE at the Exact3 checkout}"
        RUST_TREE=$(cd "$RUST_TREE" && pwd -P)
        cp "$RUST_TREE/rust-toolchain.toml" "$GH_WORK/"
        # Explicitly override the machine default for the private workspaces.
        export RUSTUP_TOOLCHAIN
        RUSTUP_TOOLCHAIN=$(sed -n 's/^channel = "\([^"]*\)"/\1/p' "$GH_WORK/rust-toolchain.toml")
        test -n "$RUSTUP_TOOLCHAIN"
        ;;
    *) echo "usage: check.sh [k|bench|integrated]" >&2; exit 2 ;;
esac
if [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then
    cp "$KPORT/compiler-pin" "$GH_WORK/start-pin"
fi
cd "$H"
# A crate-only archive can use the published digest even without siblings.
if [[ -f ../../base/refresh.py ]]; then
    python3 ../../base/refresh.py vendor/base
fi
python3 - <<'PYTHON'
import hashlib
import os
from pathlib import Path
base = Path("vendor/base")
assert list(base.rglob("*.lsrk")) == [base/"text.lsrk"]
snapshots = sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))
data = (base/"text.lsrk").read_bytes()
if snapshots:
    version = snapshots[-1].name
    assert data == (snapshots[-1]/"text.lsrk").read_bytes()
else:
    version = (base/"snapshot").read_text().strip()
    assert hashlib.sha256(data).hexdigest() == "dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866"
(Path(os.environ["GH_WORK"])/"base-snapshot").write_text(version)
print("Verified base text snapshot", version)
PYTHON
cat vendor/base/text.lsrk types.lsrk audio.lsrk placement.lsrk view.lsrk scale.lsrk anchors.lsrk bytes.lsrk queue.lsrk record.lsrk interface.lsrk > "$GH_WORK/api.lsrk"
cat "$GH_WORK/api.lsrk" tests/*.lsrk > "$GH_WORK/host.lsrk"
cat "$GH_WORK/api.lsrk" oracle/{geometry,queue,record}.lsrk > "$GH_WORK/comparison.lsrk"
cat "$GH_WORK/api.lsrk" oracle/{ledger,replay,player,embedded}.lsrk > "$GH_WORK/vectors.lsrk"
cat "$GH_WORK/vectors.lsrk" tests/*.lsrk > "$GH_WORK/suite.lsrk"
cd "$GH_WORK"
for src in suite comparison; do
    duplicates=$(grep -E '^(pub )?(fn|const|record|sum|owner) ' "$src.lsrk" |
        sed -E 's/^(pub )?(fn|const|record|sum|owner) ([a-zA-Z_0-9]+).*/\3/' | sort | uniq -d)
    if [[ -n $duplicates ]]; then echo "Duplicate names in $src $duplicates"; exit 1; fi
done
"$LASER" build api.lsrk --release --lean --target=native64 --emit-abi kapi --static-lib libapi.a > apilog
head -3 apilog
if [[ $mode == integrated ]]; then
    source "$H/oracle/adapter/run.sh"
    exit
fi
"$LASER" build comparison.lsrk --lean --target=native64 --release --emit-abi compare --static-lib libhost.a > compare.log
if [[ $mode != k ]]; then
    source "$H/oracle/answer.sh"
    if [[ $mode == bench ]]; then
        python3 "$H/oracle/measure.py"
        exit
    fi
    ./diff | tee diff.log
    source "$H/oracle/harvest.sh"
    ./vectors | tee answers.log
    cmp "$H/oracle/cases.txt" cases.txt
    gzip -dc "$H/oracle/vectors.gz" | cmp - answers
    python3 "$H/oracle/pack.py" | tee pack.log
    cmp "$H/oracle/embedded.lsrk" embedded.lsrk
fi
for name in vectors host; do
    "$LASER" test "$name.lsrk" --target=native64 --json > "$name.json" || { cat "$name.json"; exit 1; }
    python3 "$H/oracle/results.py" "$name"
done
for target in native64 wasm32; do
    "$LASER" verify suite.lsrk --target=$target --lean --json > "$target.json"
done
"$LASER" build suite.lsrk --lean --target=native64 --release --emit-abi abi --static-lib libtests.a > native.log
head -3 native.log
exports=()
while read -r name; do exports+=(--wasm-export "laser_$name"); done < <(sed -nE 's/^pub fn (test_[^(]+).*/\1/p' suite.lsrk)
"$LASER" build suite.lsrk --lean --target=wasm32 --release --wasm-ld-arg -z --wasm-ld-arg stack-size=4194304 "${exports[@]}" -o host.wasm
node "$H/oracle/run.mjs" "${#exports[@]}" | tee wasm.log
cat api.lsrk "$H/oracle/stack.lsrk" > stack.lsrk
"$LASER" build stack.lsrk --lean --target=wasm32 --release --wasm-export laser_gh_stack -o stack.wasm | tee stack-build.log
node "$H/oracle/stack.mjs" | tee stack.log
python3 "$H/oracle/proofs.py" verify
if [[ $mode == k ]]; then exit; fi
source "$H/oracle/adapter/run.sh"
python3 -u "$H/oracle/proofs.py" seeds
if [[ -f start-pin ]]; then cmp start-pin "$KPORT/compiler-pin"; fi
python3 "$H/oracle/evidence.py"
