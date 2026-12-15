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
    local deps="$CARGO_TARGET_DIR/release" paths=() d route json
    while read -r d; do paths+=("-Ldependency=$d"); done < <(find "$deps" -type d \( -name out -o -name deps \))
    # Hash ordering does not identify compatible serde_core instances.
    while read -r route; do
        while read -r json; do
            if (cd "$R" && rustc --edition=2021 -O -C lto=thin "${paths[@]}" \
                --extern exact_route="$route" --extern serde_json="$json" "$@") 2>"$S/link.log"; then
                return 0
            fi
        done < <(find "$deps" -name 'libserde_json-*.rlib')
    done < <(find "$deps" -name 'libexact_route-*.rlib')
    cat "$S/link.log" >&2
    return 1
}
