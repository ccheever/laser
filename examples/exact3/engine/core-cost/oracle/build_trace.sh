#!/usr/bin/env bash
set -eu
w=$CC_WORK
cp oracle/build_trace.rs "$w/build_trace.rs"
echo '#[path="source.inc"] mod sources;' >> "$w/build_trace.rs"
sed -n '/^fn main()/,$p' "$RUST_TREE/engine/core-cost/build.rs" >> "$w/build_trace.rs"
rustc --edition 2021 "$w/build_trace.rs" -o "$w/build_trace"
(cd "$RUST_TREE/engine/core-cost" && "$w/build_trace") > "$w/build.trace"
sed -n '/^pub fn launch/,$p' "$RUST_TREE/engine/core-cost/examples/launch/report.rs" > "$w/report.inc"
cp oracle/launch_trace.rs "$w/launch_trace.rs"
sed -n '/^fn main()/,$p' "$RUST_TREE/engine/core-cost/examples/launch_core.rs" >> "$w/launch_trace.rs"
rustc --edition 2021 "$w/launch_trace.rs" -o "$w/launch_trace"
{
    echo 'extern crate self as exact_core_cost; pub mod k { include!(concat!(env!("CC_WORK"),"/abi/library.rs")); }'
    sed '/include!("report.inc");/,$d' oracle/launch_trace.rs
    cat oracle/adapter/examples/launch/report.rs
    echo '}'
    sed -n '/^fn main()/,$p' oracle/adapter/examples/launch_core.rs
} > "$w/launch_adapter.rs"
rustc --edition 2021 "$w/launch_adapter.rs" -L "$w" -l static=ccost -o "$w/launch_adapter"
: > "$w/launch.trace"
for arg in baseline baseline1 base ""; do
    for i in 0 1 18446744073709551615; do
        CC_INS=$i CC_NS=1122334455 "$w/launch_trace" "$arg" > "$w/launch.output"
        CC_INS=$i CC_NS=1122334455 "$w/launch_adapter" "$arg" > "$w/launch.actual"
        cmp "$w/launch.output" "$w/launch.actual"
        printf '%s\t%s\t%s\n' "$arg" "$i" "RECORD$(tr -d '\n' < "$w/launch.output")" >> "$w/launch.trace"
    done
done
mkdir -p "$w/records"
cp oracle/products.rs "$w/products.rs"
for name in hello_core hello_core_all hello_core_flex hello_core_flex_buttons hello_core_inline rows_core notes_core; do
    printf '#[path="%s/engine/core-cost/examples/%s.rs"] mod %s;\n' "$RUST_TREE" "$name" "$name" >> "$w/products.rs"
done
for stem in hello rows notes; do
    printf %s "$stem" > "$w/records/$stem.plan"
    echo 'exact_core_plan::Links{layout:None,data:None}' > "$w/records/$stem.links.rs"
done
OUT_DIR="$w/records" rustc --edition 2021 "$w/products.rs" -o "$w/products"
EXACT_NOTES_ROWS=3 "$w/products" > "$w/products.trace"
{
    echo 'enum Law { Flat, Residual, Bulk }'
    sed -n '/^pub const NOTES:/,/^];/p' "$RUST_TREE/engine/core-cost/src/judge.rs" | sed 's/^pub const/const/'
    echo 'fn main(){ for (i,s,l) in NOTES { println!("{i} {s} {}",l as u32); } }'
} > "$w/turns.rs"
rustc --edition 2021 "$w/turns.rs" -o "$w/turns"
"$w/turns" > "$w/turns.trace"
