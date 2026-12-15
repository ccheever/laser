#!/usr/bin/env bash
# The dependency gate also calls rustc directly with a minimal sysroot.
# Give both builds exactly the same no_std binding. Preserve Cargo's flags.
source /home/ccheever/k-port/lanes/engine-core-lead/lane-env.sh
set -euo pipefail
opts=()
case " $* " in
    *" --crate-name exact_core "*) opts=(--extern "core_k=$BRIDGE/libcore_k.rlib") ;;
esac
exec "$CORE_RUSTC" "$@" "-Ldependency=$BRIDGE" "${opts[@]}"
