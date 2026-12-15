#!/usr/bin/env bash
# Large record copies must compile to memory.copy in a standalone module.
set -eu
exec "${LA_WASM_CLANG:-clang}" -mbulk-memory "$@"
