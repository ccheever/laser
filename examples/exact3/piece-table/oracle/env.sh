source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch"
s="$TMPDIR/$(basename "$PWD")"
mkdir -p "$s/bin"
# lld 21 rejects arm64e.x1 in the Xcode SDK. Keep all compiler flags.
cat > "$s/bin/clang" <<'SH'
#!/bin/bash
source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
case "$*" in
  *wasm32*) exec /opt/homebrew/opt/llvm@21/bin/clang "$@" ;;
  *) exec /usr/bin/clang "${@/-fuse-ld=lld/-fuse-ld=/usr/bin/ld}" ;;
esac
SH
chmod +x "$s/bin/clang"
ln -sf "$(command -v llvm-ar)" "$s/bin/ar"
export PATH="$s/bin:$PATH"
