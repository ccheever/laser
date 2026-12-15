#!/bin/bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
export GROUP="$PWD"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
# Workaround 32. Export-only edits can otherwise reuse an archive without the new symbols.
export LASER_CACHE_DIR="$(mktemp -d "$LASER_CACHE_DIR/content.XXXXXXXX")"
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE="$(realpath "$RUST_TREE")"; fi
w=$(mktemp -d "$CARGO_TARGET_DIR/content.XXXXXXXX")
export TMPDIR="$(realpath "$w")"
echo "$TMPDIR"
(
    cd ..
    mapfile -t files < base/join
    cat "${files[@]}"
    mapfile -t data < base/data.join
    cat "${data[@]}"
    for owner in delivery schema world; do
        while read -r path; do
            if [[ $owner == delivery ]] && grep -Fxq "$owner/$path" base/data.join; then continue; fi
            cat "$owner/$path"
        done < "$owner/join"
    done
) > "$w/content.lsrk"
mapfile -t files < join
cat "${files[@]}" >> "$w/content.lsrk"
cd "$TMPDIR"
pin() {
    if [[ -n ${K_PIN:-} ]]; then echo "$K_PIN";
    elif [[ -f ${KPORT:-.}/compiler-pin ]]; then cat "$KPORT/compiler-pin";
    elif [[ -n ${COMPILER_PIN:-} ]]; then echo "$COMPILER_PIN";
    else sha256sum "$(command -v "$LASER")" | cut -d" " -f1; fi
}
pin > compiler-pin
if [[ -f ${KPORT:-.}/exact3-pin ]]; then cat "$KPORT/exact3-pin" > exact3-pin; else echo "${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}" > exact3-pin; fi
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
cargo build "${opt[@]}" --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/artifacts"
mapfile -t libs < <(python3 -c 'import sys,json,os;print(*sorted({"-Ldependency="+os.path.dirname(f) for l in sys.stdin for f in json.loads(l).get("filenames",[])}),sep="\n")' < "$TMPDIR/artifacts")
if [[ $profile == release ]]; then
    CONTENT_ABI="$TMPDIR/abi/content.rs" rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "${libs[@]}" --extern "exact_game_core=$CARGO_TARGET_DIR/release/libexact_game_core.rlib" -Lnative="$TMPDIR" -lstatic=content "$GROUP/oracle/bench.rs" -o "$TMPDIR/bench"
    python3 -c 'import subprocess,sys,resource; subprocess.run([sys.argv[1]],check=True);print("peak_rss_kib",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)' "$TMPDIR/bench"
    exit
fi
CONTENT_ABI="$TMPDIR/abi/content.rs" rustc --edition 2021 -O -Lnative="$TMPDIR" -lstatic=content "$GROUP/oracle/decimal.rs" -o "$TMPDIR/decimal"
"$TMPDIR/decimal" | tee "$TMPDIR/decimal.count"
. "$GROUP/oracle/generated.sh"
. "$GROUP/oracle/harvest.sh"
cd "$TMPDIR"
./reference > vectors
sed 's/$/|/' vectors | cmp - "$GROUP/oracle/vectors"
node "$GROUP/oracle/wasm.mjs" | tee wasm.count
python3 "$GROUP/oracle/replay.py"
python3 "$GROUP/oracle/guards.py"
. "$GROUP/oracle/adapter/check.sh"
cd "$TMPDIR"
cmp compiler-pin <(pin)
python3 "$GROUP/oracle/evidence.py"
