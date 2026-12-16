#!/usr/bin/env bash
# The four reference cases are fixed. Exercise the Wasm arm for survivors.
set -eu
src=$PWD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
PYTHONPATH=oracle python3 -c 'from fault import replay; print(replay("authored_inert_work"))' >"$work/visit.lsrk"
cd "$work"
"$LASER" build visit.lsrk --release --lean --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o scene.wasm
node "$src/oracle/run.js" visits
