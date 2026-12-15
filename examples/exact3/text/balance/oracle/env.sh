source "${LANE_ROOT:?}/lane-env.sh"
d="$LANE_ROOT/scratch/$1"
mkdir -p "$d/bin" "$d/tmp"
export TMPDIR="$d/tmp" K_ABI="$d/abi"
if [ "$(uname)" = Darwin ]; then
    ln -sf "$(command -v llvm-ar)" "$d/bin/ar"
    # The installed lld cannot parse arm64e.x1 in this SDK. Use Apple's
    # linker for the native test executables. Keep all sanitizer flags.
    cat > "$d/bin/clang" <<'SCRIPT'
#!/bin/bash
source "${LANE_ROOT:?}/lane-env.sh"
args=()
for arg in "$@"; do
    if [[ "$arg" != -fuse-ld=lld ]]; then args+=("$arg"); fi
done
exec /usr/bin/clang -ffp-contract=off "${args[@]}"
SCRIPT
    chmod +x "$d/bin/clang"
    export PATH="$d/bin:$PATH"
fi
