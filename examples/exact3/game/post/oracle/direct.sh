set -euo pipefail
for graph in args adapter.args; do
    rustc -C debug-assertions=no --edition 2021 "@$W/$graph" oracle/frames.rs -o "$W/frames"
    "$W/frames" >"$W/$graph.frames"
done
cmp "$W/args.frames" "$W/adapter.args.frames"
rustc --edition 2021 "@$W/adapter.args" --test oracle/direct.rs -o "$W/direct"
"$W/direct" | tee "$W/direct.log"
