set -euo pipefail
cd "$(dirname "$BASH_SOURCE")/.."
export R="${RUST_TREE:-}" S="${ROUTE_WORK:-$CARGO_TARGET_DIR/route-check}"
mkdir -p "$S"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1 PYTHONOPTIMIZE=0
export CC="${CC:-clang}" AR="${AR:-llvm-ar}"
if [[ $(uname -s) == Darwin && -z "${SDKROOT:-}" ]]; then
    # Older ld64.lld cannot read the new TAPI format. Prefer the prior
    # SDK registered with Command Line Tools when it is available.
    sdk=$(pkgutil --files com.apple.pkg.CLTools_SDK_macOS_LMOS 2>/dev/null |
          awk '/SDKs\/MacOSX[0-9.]*[.]sdk$/ {print; exit}' || true)
    if [[ -n "$sdk" && -d "/$sdk" ]]; then
        export SDKROOT="/$sdk"
    else
        export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
    fi
fi
route_oracle() {
    python3 oracle/link.py reference "$@"
}
