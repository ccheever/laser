#!/usr/bin/env bash
# Checks the published K forms (EXPORTS.md) from a separate consumer:
# K tests on every native arm and in Wasm, Lean on native64 and wasm32,
# and probe.rs against the stock exact_gpu_device crate. Needs LASER,
# LASER_LEAN_CHECK, CARGO_TARGET_DIR, RUST_TREE and K_PIN (or a compiler
# checkout beside LASER). Writes evidence.json.
set -euo pipefail
: "${LASER:?set LASER}" "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false RUSTUP_TOOLCHAIN=1.100.1
export LASER="$(realpath "$(command -v "$LASER")")"
mkdir -p "$CARGO_TARGET_DIR/device-shared"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")"
export K_PIN="$(git -C "$(dirname "$LASER")" rev-parse HEAD 2>/dev/null || printf '%s\n' "${K_PIN:?set K_PIN}")"
[[ "$K_PIN" =~ ^[0-9a-f]{40}$ ]]
cd "$(dirname "$0")"
T="$CARGO_TARGET_DIR/device-shared"
# The committed pushes are what the committed generator writes.
python3 gen_commands.py --check command.lsrk
# Cargo's JSON messages name the rlib and each dependency's directory;
# the layout under the target directory differs between cargo versions.
mapfile -t A < <(CARGO_TARGET_DIR="$T" cargo build --offline --locked --release --lib \
  --manifest-path "$RUST_TREE/gpu/device/Cargo.toml" --message-format=json | python3 -c '
import json, os, sys
rlib, deps = None, []
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") != "compiler-artifact": continue
    for f in m["filenames"]:
        if not f.endswith(".rlib"): continue
        if m["target"]["name"] == "exact_gpu_device": rlib = f
        elif os.path.dirname(f) not in deps: deps.append(os.path.dirname(f))
assert rlib, "cargo named no exact_gpu_device rlib"
print(rlib, *deps, sep="\n")')
[[ ${#A[@]} -ge 1 && -f "${A[0]}" ]]
python3 check.py "${A[@]}"
