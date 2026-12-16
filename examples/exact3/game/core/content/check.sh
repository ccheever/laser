#!/bin/bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
# The release benchmark links the Cargo rlib with a separate rustc call.
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
export GROUP="$(pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
canonical_dir() { (cd "$1" && pwd -P); }
CARGO_TARGET_DIR=$(canonical_dir "$CARGO_TARGET_DIR")
LASER_CACHE_DIR=$(canonical_dir "$LASER_CACHE_DIR")
export CARGO_TARGET_DIR LASER_CACHE_DIR
# Workaround 32. Export-only edits can otherwise reuse an archive without the new symbols.
export LASER_CACHE_DIR="$(mktemp -d "$LASER_CACHE_DIR/content.XXXXXXXX")"
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE="$(canonical_dir "$RUST_TREE")"; fi
w=$(mktemp -d "$CARGO_TARGET_DIR/content.XXXXXXXX")
export TMPDIR="$(canonical_dir "$w")"
echo "$TMPDIR"
(
    cd ..
    for manifest in base/join base/data.join; do
        while IFS= read -r path; do cat "$path"; done < "$manifest"
    done
    PYTHONPATH=oracle python3 -c 'from pathlib import Path; from base.wire_provider import source; print(source(Path.cwd(),False),end="")'
    PYTHONPATH=oracle python3 -c 'from shared import joined; print(joined(),end="")'
    for owner in delivery schema world; do
        while read -r path; do
            if [[ $owner == delivery ]] && grep -Fxq "$owner/$path" base/data.join; then continue; fi
            cat "$owner/$path"
        done < "$owner/join"
    done
) > "$w/content.lsrk"
python3 oracle/history.py >> "$w/content.lsrk"
while IFS= read -r path; do cat "$path"; done < join >> "$w/content.lsrk"
cd "$TMPDIR"
. "$GROUP/oracle/imports.sh"
pin() {
    if [[ -n ${K_PIN:-${LASER_PIN:-}} ]]; then echo "${K_PIN:-$LASER_PIN}";
    elif [[ -f ${KPORT:-.}/compiler-pin ]]; then cat "$KPORT/compiler-pin";
    elif [[ -n ${COMPILER_PIN:-} ]]; then echo "$COMPILER_PIN";
    else echo "Supply K_PIN or LASER_PIN from the compiler environment" >&2; return 1; fi
}
pin > compiler-pin
if [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then cmp compiler-pin "$KPORT/compiler-pin"; fi
compiler_pair() {
    python3 - "$LASER" "$LASER_LEAN_CHECK" <<'PYTHON'
import hashlib,shutil,sys
for tool in sys.argv[1:]:
    with open(shutil.which(tool),"rb") as f:
        print(hashlib.sha256(f.read()).hexdigest())
PYTHON
}
compiler_pair > compiler-pair
if [[ -f ${KPORT:-.}/exact3-pin ]]; then cat "$KPORT/exact3-pin" > exact3-pin; else echo "${EXACT3_PIN:?supply the Exact3 reference pin}" > exact3-pin; fi
for target in native64 wasm32; do
    "$LASER" verify content.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build content.lsrk --lean --target=native64 --release --emit-abi abi --static-lib libcontent.a > build.log
"$LASER" build content.lsrk --lean --target=wasm32 --release -o content.wasm
if [[ ${1:-} == build ]]; then exit; fi
cd "${RUST_TREE:?}/game"
rustc --version > "$TMPDIR/rustc-version"
profile=debug
opt=()
if [[ ${1:-} == bench ]]; then profile=release; opt=(--release); fi
cargo build ${opt[@]+"${opt[@]}"} --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/artifacts"
libs=()
while IFS= read -r item; do libs+=("$item"); done < <(python3 -c 'import sys,json,os;print(*sorted({"-Ldependency="+os.path.dirname(f) for l in sys.stdin for f in json.loads(l).get("filenames",[])}),sep="\n")' < "$TMPDIR/artifacts")
if [[ $profile == release ]]; then
    CONTENT_ABI="$TMPDIR/abi/content.rs" rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "${libs[@]}" --extern "exact_game_core=$CARGO_TARGET_DIR/release/libexact_game_core.rlib" -Lnative="$TMPDIR" -lstatic=content "$GROUP/oracle/bench.rs" -o "$TMPDIR/bench"
    python3 -c 'import subprocess,sys,resource; subprocess.run([sys.argv[1]],check=True);print("peak_rss_kib",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss//(1024 if sys.platform=="darwin" else 1))' "$TMPDIR/bench"
    exit
fi
CONTENT_ABI="$TMPDIR/abi/content.rs" rustc --edition 2021 -O -Lnative="$TMPDIR" -lstatic=content "$GROUP/oracle/decimal.rs" -o "$TMPDIR/decimal"
"$TMPDIR/decimal" | tee "$TMPDIR/decimal.count"
CONTENT_ABI="$TMPDIR/abi/content.rs" rustc --edition 2021 -O -Lnative="$TMPDIR" -lstatic=content "$GROUP/oracle/session.rs" -o "$TMPDIR/session"
"$TMPDIR/session" | tee "$TMPDIR/session.count"
. "$GROUP/oracle/generated.sh"
. "$GROUP/oracle/boundaries.sh"
. "$GROUP/oracle/harvest.sh"
cd "$TMPDIR"
./reference > vectors
sed 's/$/|/' vectors | cmp - "$GROUP/oracle/vectors"
node "$GROUP/oracle/wasm.mjs" | tee wasm.count
python3 "$GROUP/oracle/adapter/bake_probe.py"
python3 "$GROUP/oracle/replay.py"
python3 "$GROUP/oracle/guards.py"
python3 "$GROUP/oracle/history.py" replay
. "$GROUP/oracle/adapter/check.sh"
cd "$TMPDIR"
. "$GROUP/oracle/native.sh"
cd "$TMPDIR"
cmp compiler-pair <(compiler_pair)
cmp compiler-pin <(pin)
if [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then cmp compiler-pin "$KPORT/compiler-pin"; fi
python3 "$GROUP/oracle/evidence.py"
