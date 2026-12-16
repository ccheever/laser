#!/usr/bin/env bash
set -eu
w="$CC_WORK"
export RUSTC_WRAPPER="$PWD/oracle/link.sh"
export CC_EVENTS="$w/$1.events"
: > "$CC_EVENTS"
cd "$w/$1"
for ex in cc_vectors cc_facts cc_harvest cc_trace cc_cells cc_edges; do
    cargo run --offline --locked -p exact-core-cost --example "$ex" > "$w/$1.$ex" 2> "$w/$1.$ex.log" || { tail -35 "$w/$1.$ex.log"; exit 1; }
done
LC_ALL=C sort -u "$CC_EVENTS" > "$w/$1.cases"
