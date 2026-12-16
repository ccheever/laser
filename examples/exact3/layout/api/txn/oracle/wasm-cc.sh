#!/usr/bin/env bash
# Lower overlapping copies to Wasm memory.copy with no libc dependency.
exec "${LA_WASM_CLANG:-clang}" -mbulk-memory "$@"
