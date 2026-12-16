#!/usr/bin/env bash
# The library build has no Rust or generator dependency.
set -euo pipefail
# Configure one target data bit for signed-zero ties on both replay backends.
if [[ ${1:-} == --tie ]]; then
    case "$(clang -dumpmachine)" in
        x86_64-*|amd64-*) right=true ;;
        arm64-*|aarch64-*) right=false ;;
        *) echo "Unverified min/max tie convention for $(clang -dumpmachine)" >&2; exit 1 ;;
    esac
    printf 'const GM_RIGHT_TIE: bool=%s\n' "$right"
    exit
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
out="${1:-$LASER_CACHE_DIR/game-math}"
mkdir -p "$out"
out=$(cd "$out" && pwd)
cd "$(dirname "$0")"
bash build.sh --tie > "$out/expand.lsrk"
cat vendor/game-data/{text,digest,codec}.lsrk types.lsrk shader_fns.lsrk shaders/expand.lsrk >> "$out/expand.lsrk"
cat "$out/expand.lsrk" shaders/definitions.lsrk turn.lsrk scalar.lsrk power.lsrk mix.lsrk vector.lsrk array.lsrk data.lsrk windows.lsrk shaders/assembly.lsrk > "$out/core.lsrk"
cd "$out"
"$LASER" build core.lsrk --target=native64 --lean --release --emit-abi library > library.log
"$LASER" build core.lsrk --target=wasm32 --lean --release -o library.wasm
