: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export src="$PWD" d="${CT_SCRATCH:-$CARGO_TARGET_DIR/coretext-k}"
mkdir -p "$d/tmp" "$d/bin"
export TMPDIR="$d/tmp"
if [[ $(uname) == Darwin ]]; then
    # SDK system libraries are missing from the default ld64.lld search path.
    cat >"$d/bin/clang" <<'SH'
#!/bin/bash
args=()
for arg in "$@"; do
    if [[ "$arg" != -fuse-ld=lld ]]; then args+=("$arg"); fi
done
exec xcrun --sdk macosx clang -ffp-contract=off "${args[@]}"
SH
    chmod +x "$d/bin/clang"
    export PATH="$d/bin:$PATH"
fi
