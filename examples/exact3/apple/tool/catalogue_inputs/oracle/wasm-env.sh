# Source from the group directory. Use the same bulk-memory lowering
# with every Wasm compiler, including clang/LLD 18 on Linux.
wrapper="$(cd ../../../layout/api/oracle && pwd)/wasm-cc.sh"
if [[ "${LASER_WASM_CC:-}" != "$wrapper" ]]; then
    export LA_WASM_CLANG="${LA_WASM_CLANG:-${LASER_WASM_CC:-clang}}"
    export LASER_WASM_CC="$wrapper"
fi
