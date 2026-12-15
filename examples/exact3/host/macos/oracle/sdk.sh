# lld on this host predates the arm64e.x1 entries in the Xcode 27 SDK.
if [[ $(uname) == Darwin ]]; then
    package=com.apple.pkg.CLTools_SDK_macOS_LMOS
    base=$(pkgutil --pkg-info "$package" | awk '/^location:/ {print $2}') || base=
    sdk=$(pkgutil --files "$package" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || sdk=
    if [[ -n "$sdk" && -d "$base/$sdk" ]]; then
        export MAC_TEST_SDK="$base/$sdk"
    fi
fi
# The Homebrew driver can link the native test arms without libSystem.
# Keep the LLVM tools on PATH and select the system clang driver alone.
if [[ $(uname) == Darwin ]]; then
    system_clang=$(command -p -v clang)
    if [[ $(command -v clang) != "$system_clang" ]]; then
        driver_dir=$(mktemp -d "${TMPDIR:?}/mac-clang.XXXXXX")
        ln -s "$system_clang" "$driver_dir/clang"
        export PATH="$driver_dir:$PATH"
    fi
fi
