#!/usr/bin/env bash
# Lower overlapping copies to Wasm memory.copy with no libc dependency.
set -eu
if [[ -n ${WEB_SHELL_INIT:-} ]]; then source "$WEB_SHELL_INIT"; fi
exec "${LA_WASM_CLANG:-clang}" -mbulk-memory "$@"
