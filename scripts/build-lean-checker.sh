#!/usr/bin/env bash
# Build and install the Laser v2 Lean 4 Edge-2 cutpoint checker (`laser-lean-check`)
# into `~/.cache/laser/bin/laser-lean-check` (and optionally alongside `target/release/laser`),
# using the exact pinned Lean 4.36.0 toolchain (`lean/LaserCheck/lean-toolchain`).
#
# @ref LLP 0019.000#13-step-52--ibex3-graduation-to-pr-ready---lean-parity-honest-inline-dispatch-gate--packaging — build-lean-checker.sh
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LEAN_DIR="$REPO_ROOT/lean/LaserCheck"
TOOLCHAIN="$(tr -d '[:space:]' < "$LEAN_DIR/lean-toolchain")"
ELAN_BIN="${HOME}/.elan/toolchains/${TOOLCHAIN//\//--}/bin"
ELAN_BIN="${ELAN_BIN//:/---}"

if [ -d "$ELAN_BIN" ]; then
  export PATH="$ELAN_BIN:$PATH"
fi

if ! command -v lake >/dev/null 2>&1; then
  echo "error: \`lake\` not found for toolchain \`$TOOLCHAIN\`. Install elan + \`elan toolchain install $TOOLCHAIN\`." >&2
  exit 1
fi

echo "Building laser-lean-check ($TOOLCHAIN)..."
(cd "$LEAN_DIR" && lake build)

BUILT_BIN="$LEAN_DIR/.lake/build/bin/laser-lean-check"
if [ ! -f "$BUILT_BIN" ]; then
  echo "error: expected built binary at $BUILT_BIN" >&2
  exit 1
fi

CACHE_BIN_DIR="${HOME}/.cache/laser/bin"
mkdir -p "$CACHE_BIN_DIR"
cp "$BUILT_BIN" "$CACHE_BIN_DIR/laser-lean-check"
chmod +x "$CACHE_BIN_DIR/laser-lean-check"
echo "Installed: $CACHE_BIN_DIR/laser-lean-check"

if [ -d "$REPO_ROOT/target/release" ]; then
  cp "$BUILT_BIN" "$REPO_ROOT/target/release/laser-lean-check"
  chmod +x "$REPO_ROOT/target/release/laser-lean-check"
  echo "Installed: $REPO_ROOT/target/release/laser-lean-check"
fi
