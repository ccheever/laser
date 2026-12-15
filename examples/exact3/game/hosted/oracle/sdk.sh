# SDK 27's TAPI files name targets the pinned linker cannot read.
# Discover the previous installed SDK through the system receipt once.
if [[ -z ${HOSTED_SDK:-} && "$(uname)" == Darwin ]]; then
    sdk=$(pkgutil --files com.apple.pkg.CLTools_SDK_macOS_LMOS 2>/dev/null |
        awk '/\/MacOSX26[0-9.]*[.]sdk$/ {print; exit}' || true)
    if [[ -n "$sdk" && -d "/$sdk" ]]; then export HOSTED_SDK="/$sdk"; fi
fi
