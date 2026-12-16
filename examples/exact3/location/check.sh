#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
export S="$CARGO_TARGET_DIR/location-check" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$S"
export TMPDIR="$S"
# Where the host has Apple's package database, ask it for the macOS 26 SDK:
# the pinned linker cannot read the stubs of the newer default SDK.
if [[ -z "${SDKROOT:-}" ]] && command -v pkgutil >/dev/null 2>&1; then
  pkg=com.apple.pkg.CLTools_SDK_macOS_LMOS
  volume=$(pkgutil --pkg-info "$pkg" 2>/dev/null | awk '/^volume: /{print $2}' || true)
  for sdk in $(pkgutil --files "$pkg" 2>/dev/null | grep -E '/MacOSX26[.0-9]*[.]sdk$' || true); do
    if [[ -d "$volume$sdk" ]]; then
      export SDKROOT="$volume$sdk"
    fi
  done
fi
# Homebrew clang reads a per-target configuration file whose -isysroot
# overrides SDKROOT, so native links would take the newest SDK again. Native
# compiles go through a wrapper that skips that file and names SDKROOT.
real_clang=$(type -ap clang | grep -v "^$S/toolbin/" | head -1 || true)
if [[ -n "${SDKROOT:-}" && -n "$real_clang" ]] && "$real_clang" --version 2>/dev/null | grep -q '^Homebrew clang'; then
  mkdir -p "$S/toolbin"
  cat > "$S/toolbin/clang" <<EOF
#!/usr/bin/env bash
for arg in "\$@"; do case \$arg in *wasm32*) exec "$real_clang" "\$@";; esac; done
exec "$real_clang" --no-default-config -isysroot "\$SDKROOT" "\$@"
EOF
  chmod +x "$S/toolbin/clang"
  export PATH="$S/toolbin:$PATH"
fi
if [[ ${1:-} != build ]]; then
  : "${RUST_TREE:?}"
  RUST_TREE=$(cd "$RUST_TREE" && pwd -P)
  export RUST_TREE
fi
cd "$(dirname "$0")"
if [[ ${1:-} == build ]]; then
  exec bash oracle/build.sh
fi
if [[ ${1:-} == bench ]]; then
  bash oracle/build.sh
  bash oracle/link.sh bench
  time "$S/bench"
  exit
fi
(cd "$RUST_TREE" && rustc --version) | tee "$S/rustc.log"
for name in base rust debug build verify wasm wasm-run native-replay forced-replay test three mutations probe fuzz-declared fuzz-model fuzz-url adapter skip-k forced harvest corpus url native-loans forced-loans wasm-loans; do : > "$S/$name.log"; done
trap 'exit 143' TERM
trap 'exit 130' INT
trap 'python3 oracle/evidence.py "$?"' EXIT
fail=0
# Every vendored base file must equal the newest published snapshot. Without
# the snapshots beside this crate the comparison cannot run, and that fails.
if [[ -f ../base/refresh.py ]]; then
  python3 ../base/refresh.py vendor/base | tee "$S/base.log" || fail=1
else
  echo "vendor/base: FAILED, ../base/refresh.py and its snapshots are absent" | tee "$S/base.log"
  fail=1
fi
(cd "$RUST_TREE" && cargo test --offline --locked --release -p exact-location -p exact-route) | tee "$S/rust.log"
(cd "$RUST_TREE" && cargo test --offline --locked -p exact-location) | tee "$S/debug.log"
bash oracle/harvest.sh | tee "$S/harvest.log"
python3 oracle/corpus.py | tee "$S/corpus.log"
bash oracle/build.sh
"$LASER" verify "$S/location.lsrk" --target=native64 --lean > "$S/verify.log"
"$LASER" build "$S/location.lsrk" --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 --release --lean -o "$S/location.wasm" | tee "$S/wasm.log"
node oracle/wasm.js "$S/location.wasm" "$S/vectors.bin" | tee "$S/wasm-run.log" || fail=1
(cd "$S" && ./replay vectors.bin all) | tee "$S/native-replay.log" || fail=1
"$LASER" build "$S/location.lsrk" --target=native64 --release --lean --force-all-checks --emit-abi "$S/forced" > "$S/forced.log"
clang -std=c11 -ffp-contract=off -O0 -fsanitize=address,undefined -fno-sanitize-recover=all -I"$S/forced" "$S/forced/location.c" oracle/replay.c -o "$S/forced-check"
"$S/forced-check" "$S/vectors.bin" | tee "$S/forced-replay.log" || fail=1
# These loans intentionally start below the requirement of a one-MiB URL.
"$S/replay" "$S/loans.bin" | tee "$S/native-loans.log" || fail=1
"$S/forced-check" "$S/loans.bin" | tee "$S/forced-loans.log" || fail=1
node oracle/wasm.js "$S/location.wasm" "$S/loans.bin" | tee "$S/wasm-loans.log" || fail=1
for result in native forced wasm; do
  grep -qx 'vectors 4 matched 0 failed' "$S/$result-loans.log" || fail=1
  grep -Eq '^capacity retries [1-9][0-9]*$' "$S/$result-loans.log" || fail=1
done
"$LASER" test "$S/location.lsrk" --target=native64 | tee "$S/test.log" || fail=1
bash oracle/link.sh probe
"$S/probe" | tee "$S/probe.log" || fail=1
bash oracle/link.sh fuzz_declared
# One million generated cases for each of the nine declared entry points.
"$S/fuzz_declared" 9000000 | tee "$S/fuzz-declared.log" || fail=1
bash oracle/link.sh fuzz_model
# One million generated cases for each model entry point and serde path of
# Reason, on generated typed tables, destinations and trees.
"$S/fuzz_model" 1000000 | tee "$S/fuzz-model.log" || fail=1
bash oracle/link.sh fuzz_url
# One million for each URL function, wire read, stored restore and table slot.
"$S/fuzz_url" 11000000 2000000 13000000 | tee "$S/fuzz-url.log" || fail=1
python3 oracle/three.py "${1:-focused}" | tee "$S/three.log" || fail=1
# At most two URL workers alongside a single mutation build or Cargo's two jobs.
url_pid=
if [[ ${1:-focused} == focused ]]; then
  (python3 oracle/three.py url | tee "$S/url.log") &
  url_pid=$!
fi
python3 oracle/mutate.py | tee "$S/mutations.log" || fail=1
bash oracle/adapter/check.sh 2>&1 | tee "$S/adapter.log" || fail=1
bash oracle/adapter/skip_k.sh 2>&1 | tee "$S/skip-k.log" || fail=1
if [[ -n $url_pid ]]; then
  wait "$url_pid" || fail=1
fi
exit "$fail"
