#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?source the port environment}" "${LASER_LEAN_CHECK:?}" "${K_PIN:?}" "${EXACT3_PIN:?}"
if [[ -z ${RUST_TREE:-} && -d ../../../../rust/secrets ]]; then
  RUST_TREE=$(cd ../../../../rust && pwd)
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}/exact-secrets-$UID/target}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/k-cache}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/exact-secrets-check" PYTHONDONTWRITEBYTECODE=1
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR/bin"
host=$(rustc -vV | sed -n 's/^host: //p')
lld="$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld"
if [[ -x "$lld" ]]; then
  ln -sf "$lld" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
  ln -sf "$lld" "$TMPDIR/bin/wasm-ld"
  export PATH="$TMPDIR/bin:$PATH"
fi
if [[ "$host" == *-apple-darwin ]]; then
  export SECRETS_LLVM_CLANG="$(command -v clang)"
  export SECRETS_APPLE_CLANG="$(xcrun --sdk macosx --find clang)"
  export SDKROOT="${SDKROOT:-$(xcrun --sdk macosx --show-sdk-path)}"
  mkdir -p "$TMPDIR/darwin-bin"
  ln -sf "$PWD/oracle/darwin_clang.py" "$TMPDIR/darwin-bin/clang"
  export PATH="$TMPDIR/darwin-bin:$PATH"
fi
exec python3 oracle/run.py "$@"
