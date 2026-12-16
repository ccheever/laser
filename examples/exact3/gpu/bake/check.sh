#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
unset GB_TAGS
cd "$(dirname "$0")"
export S="${CARGO_TARGET_DIR:?}/gpu-bake" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$S/bin"
export TMPDIR="$S"
snapshots=(../../base/snapshot/[0-9][0-9][0-9])
latest=${snapshots[${#snapshots[@]}-1]}
for file in vendor/base/*/*.lsrk; do
    cmp "$file" "$latest/${file##*/}"
    echo "$file matches snapshot ${latest##*/}"
done
for file in vendor/{device,manifest}/*.lsrk; do cmp "$file" "../${file#vendor/}"; done
bash oracle/manifest.sh
mkdir -p "$S/store" "$S/stream"
"$LASER" build owned/streaming.lsrk --owner WordStream --release --lean --emit-abi "$S/stream" --static-lib "$S/stream/libstreaming.a"
"$LASER" build owned/libraries.lsrk --owner Library --release --lean --emit-abi "$S/store" --static-lib "$S/store/liblibraries.a"
python3 oracle/join.py >"$S/bake.lsrk"
"$LASER" build "$S/bake.lsrk" --target=native64 --release --lean --emit-abi "$S/abi" --static-lib "$S/libbake.a" >"$S/build.log"
head -3 "$S/build.log"
if [[ ${1:-} == build ]]; then exit; fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
: "${EXACT3_PIN:?}" "${K_PIN:?}"
grep -F "\"$(rustc --version | cut -d' ' -f2)\"" "$RUST_TREE/rust-toolchain.toml"
cargo build --manifest-path "$RUST_TREE/gpu/Cargo.toml" --offline --locked --release -p exact-gpu-bake --features vulkan,naga/hlsl-out --message-format=json >"$S/artifacts"
python3 oracle/link.py
if [[ ${1:-} == bench ]]; then
    "$S/oracle" bench
    for arm in rust k; do
        python3 -c 'import subprocess,resource,sys
subprocess.check_output(sys.argv[1:])
print(sys.argv[2], "ru_maxrss", resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)' "$S/oracle" "$arm"
    done
    exit
fi
if [[ $(uname -s) == Linux ]]; then
    version=$(clang -dumpversion | cut -d. -f1)
    if ! command -v "wasm-ld-$version" >/dev/null; then
        host=$(rustc -vV | sed -n 's/host: //p')
        ln -sfn "$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld/wasm-ld" "$S/bin/wasm-ld-$version"
        export PATH="$S/bin:$PATH"
    fi
fi
"$S/oracle" >"$S/vectors"
cmp oracle/vectors "$S/vectors"
"$S/oracle" generated 1000000 | tee "$S/generated"
for vectors in oracle/owned/*.vectors; do
    module=${vectors##*/}
    module=${module%.vectors}
    "$S/oracle" "${module}_vectors" >"$S/$module.vectors"
    cmp "$vectors" "$S/$module.vectors"
    "$S/oracle" "$module" 1000000 | tee -a "$S/generated"
done
"$S/oracle" grammar 1000000 | tee -a "$S/generated"
"$S/oracle" growth | tee "$S/growth"
python3 oracle/profiles.py | tee "$S/profiles"
python3 oracle/replay.py
"$LASER" test "$S/replay.lsrk" --json >"$S/tests.json" || { cat "$S/tests.json"; exit 1; }
"$S/oracle" scale | tee "$S/scale"
"$S/oracle" hlsl | tee "$S/hlsl"
(cd "$S" && "$LASER" build bake.lsrk --target=wasm32 --release --lean --wasm-export laser_gb_coordinate)
python3 oracle/wasm.py
(cd "$S" && "$LASER" build suite.lsrk --target=wasm32 --release --lean --wasm-export laser_gb_suite --wasm-ld-arg -zstack-size=1048576)
node oracle/wasm.js | tee "$S/wasm-count"
"$LASER" verify "$S/bake.lsrk" --target=native64 --lean >"$S/verify.log"
head -1 "$S/verify.log"
python3 oracle/coordinate_stage.py faults | tee "$S/seeds"
python3 oracle/seeds.py | tee -a "$S/seeds"
bash oracle/adapter/run.sh
python3 oracle/evidence.py
