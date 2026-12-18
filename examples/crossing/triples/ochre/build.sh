#!/bin/sh
set -eu
cd "$(dirname "$0")"
root=$(cd .. && pwd)
export LASER="$root/freeze/laser" LASER_LEAN_CHECK="$root/freeze/laser-lean-check"
export LASER_CACHE_DIR="$PWD/cache"
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"

out=${1:-.}
if [ "$out" != . ]; then
  mkdir "$out"
fi
build() {
  source_file="$1/client.lsrk"
  prefix="$2"
  dir="$out/$3"
  shift 3
  "$LASER" build "$source_file" --release "$@" \
    --codegen-group patch,client --value-result patch.plain,client.score --value-calls \
    --inline-edge value:client.score=value:patch.plain \
    --require-object-leaf patch.value_plain,client.value_score \
    --symbol-prefix "$prefix" --emit-abi "$dir" --static-lib "$dir/lib.a" --json > "$dir.json"
}
set -C
build src ochre_ native --portable-blocks
build control basic_ basic --portable-blocks
build selected fixed_ fixed --prove-asm --asm-only patch.product

clang -std=c11 -O2 -Wall -Wextra -I"$out" test.c \
  "$out/native/lib.a" "$out/basic/lib.a" "$out/fixed/lib.a" -o "$out/check"
"$out/check"
