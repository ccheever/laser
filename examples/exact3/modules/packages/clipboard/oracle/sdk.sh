# Respect SDKROOT. Otherwise try the installed Command Line Tools SDKs
# in version order, since older lld builds reject newer TAPI records.
if [ -z "${SDKROOT:-}" ] && command -v pkgutil >/dev/null; then
    default_sdk=$(pkgutil --files com.apple.pkg.CLTools_macOS_SDK | grep -m1 '/SDKs/MacOSX.sdk$' || true)
    if [ -n "$default_sdk" ]; then
        for sdk in "/${default_sdk%/*}"/MacOSX[0-9]*.sdk; do
            if [ -d "$sdk" ]; then export SDKROOT="$sdk"; break; fi
        done
    fi
fi
