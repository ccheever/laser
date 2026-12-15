# Some Xcode launchers set SDKROOT even when lld cannot read that SDK's
# TAPI records. Keep an inherited SDK if usable and probe installed CLT
# alternatives only on macOS. Never change the system developer selection.
if command -v pkgutil >/dev/null; then
    clipboard_sdk_usable() {
        [ -d "$1" ] || return 1
        command -v ld64.lld >/dev/null || return 0
        probe=$(mktemp -d "$CARGO_TARGET_DIR/clipboard-sdk.XXXXXX") || return 1
        if ld64.lld -arch "$(uname -m)" -platform_version macos 12.0 12.0 \
            -dylib -syslibroot "$1" -lSystem -o "$probe/test.dylib" >/dev/null 2>&1; then
            rm -f "$probe/test.dylib"
            rmdir "$probe"
            return 0
        fi
        rm -f "$probe/test.dylib"
        rmdir "$probe"
        return 1
    }
    if ! clipboard_sdk_usable "${SDKROOT:-}"; then
        default_sdk=$(pkgutil --files com.apple.pkg.CLTools_macOS_SDK | grep -m1 '/SDKs/MacOSX.sdk$' || true)
        if [ -n "$default_sdk" ]; then
            for sdk in "/${default_sdk%/*}"/MacOSX[0-9]*.sdk; do
                if clipboard_sdk_usable "$sdk"; then export SDKROOT="$sdk"; break; fi
            done
        fi
    fi
fi
