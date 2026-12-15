source /Users/ccheever/k-port/lanes/kernel-schema/lane-env.sh
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$S/bin" "$S/native"
if [[ $(uname) == Darwin ]]; then
  ln -sf "$(command -v llvm-ar)" "$S/bin/ar"
  cat > "$S/bin/clang" <<'DRIVER'
#!/bin/bash
source /Users/ccheever/k-port/lanes/kernel-schema/lane-env.sh
args=()
for arg in "$@"; do
  if [[ "$arg" != -fuse-ld=lld ]]; then args+=("$arg"); fi
done
exec /usr/bin/clang -ffp-contract=off "${args[@]}"
DRIVER
  chmod +x "$S/bin/clang"
  export PATH="$S/bin:$PATH"
fi
sc_deps=()
for folder in "$CARGO_TARGET_DIR"/release/build/exact-num/*/out; do
  sc_deps+=(-L "$folder")
done
