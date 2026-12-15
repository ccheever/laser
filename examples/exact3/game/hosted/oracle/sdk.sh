# Prefer an explicit environment override. Cargo keeps its own SDK.
if [[ -z ${HOSTED_SDK:-} && -z ${SDKROOT:-} && "$(uname)" == Darwin ]] && command -v pkgutil >/dev/null; then
    receipt=com.apple.pkg.CLTools_SDK_macOS_LMOS
    volume=$(pkgutil --pkg-info "$receipt" 2>/dev/null | awk '/^volume: / {print $2}' || true)
    sdk=$(pkgutil --files "$receipt" 2>/dev/null | awk '/\/MacOSX[0-9.]+[.]sdk$/ && !seen {print; seen=1}' || true)
    if [[ -n "$volume" && -n "$sdk" && -d "$volume/$sdk" ]]; then
        export HOSTED_SDK="$volume/$sdk"
    fi
fi
