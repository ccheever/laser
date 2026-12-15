# lld on this host predates the arm64e.x1 entries in the Xcode 27 SDK.
if [[ $(uname) == Darwin ]]; then
    package=com.apple.pkg.CLTools_SDK_macOS_LMOS
    base=$(pkgutil --pkg-info "$package" | awk '/^location:/ {print $2}') || base=
    sdk=$(pkgutil --files "$package" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || sdk=
    if [[ -n "$sdk" && -d "$base/$sdk" ]]; then
        export MAC_TEST_SDK="$base/$sdk"
    fi
fi
