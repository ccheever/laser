#!/bin/bash
# Additional unmodified test binaries that need only core and save-check.
# The separate complete dependent suite is exact-game-drift.
set -euo pipefail
out=$1
adapter=$(cd "$(dirname "$0")" && pwd -P)
export TMPDIR="$out" SAVES_ABI="$out/audit.rs"
export CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export CARGO_ENCODED_RUSTFLAGS="-L$out" CARGO_ENCODED_RUSTDOCFLAGS="-L$out"
cd "$out/integrated/game"
cargo build --offline --locked --lib -p exact-game-save-check --message-format=json > "$out/extra.jsonl"
python3 "$adapter/../link.py" "$out/extra.jsonl" exact_game_core exact_game_save_check > "$out/extra-libs"
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < "$out/extra-libs"
export CARGO_PKG_NAME=exact-game-save-check CARGO_MANIFEST_DIR="$PWD/save-check"
for name in argument_routes arguments content_headers default_codec delivery_layouts harness layouts malformed migrations registration report_fields; do
    echo "$name"
    rustc --test --edition=2021 -C overflow-checks=yes -C debug-assertions=yes -L "$out" "${libs[@]}" \
        "save-check/tests/$name.rs" -o "$out/extra_$name"
    "$out/extra_$name" --test-threads=1
done
# Compare all terminal results, including the candidate hash, borrowed
# report and a refusal that arrives only after identity acceptance.
bash "$adapter/stock.sh" "$out"
stock=()
while IFS= read -r arg; do stock+=("$arg"); done < "$out/stock-libs"
rustc --edition 2021 -C overflow-checks=yes "${stock[@]}" "$adapter/../adoption.rs" -o "$out/probe_stock"
rustc --edition 2021 -C overflow-checks=yes -L "$out" "${libs[@]}" "$adapter/../adoption.rs" -o "$out/probe_integrated"
"$out/probe_stock" > "$out/probe_stock.tsv"
"$out/probe_integrated" > "$out/probe_integrated.tsv"
cmp "$out/probe_stock.tsv" "$adapter/../adoption.tsv"
cmp "$out/probe_stock.tsv" "$out/probe_integrated.tsv"
rustc --edition 2021 -C overflow-checks=yes "${stock[@]}" "$adapter/../messages.rs" -o "$out/messages_stock"
rustc --edition 2021 -C overflow-checks=yes -L "$out" "${libs[@]}" "$adapter/../messages.rs" -o "$out/messages_integrated"
"$out/messages_stock" > "$out/messages.tsv"
"$out/messages_integrated" > "$out/messages_integrated.tsv"
cmp "$out/messages.tsv" "$adapter/../messages.tsv"
cmp "$out/messages.tsv" "$out/messages_integrated.tsv"
for name in identity wide closed providers pages decisions published handoff; do
    rustc --edition 2021 -C overflow-checks=yes "${stock[@]}" "$adapter/../$name.rs" -o "$out/${name}_stock"
    rustc --edition 2021 -C overflow-checks=yes -L "$out" "${libs[@]}" "$adapter/../$name.rs" -o "$out/${name}_integrated"
done
"$out/handoff_stock" > "$out/handoff_stock.tsv"
"$out/handoff_integrated" > "$out/handoff_integrated.tsv"
cmp "$out/handoff_stock.tsv" "$adapter/../handoff.tsv"
cmp "$out/handoff_stock.tsv" "$out/handoff_integrated.tsv"
"$out/published_stock" > "$out/published_stock.tsv"
"$out/published_integrated" > "$out/published_integrated.tsv"
cmp "$out/published_stock.tsv" "$adapter/../published.tsv"
cmp "$out/published_stock.tsv" "$out/published_integrated.tsv"
"$out/decisions_stock" > "$out/decisions_stock.tsv"
"$out/decisions_integrated" > "$out/decisions_integrated.tsv"
cmp "$out/decisions_stock.tsv" "$out/decisions_integrated.tsv"
"$out/pages_stock" > "$out/pages_stock.tsv"
"$out/pages_integrated" > "$out/pages_integrated.tsv"
cmp "$out/pages_stock.tsv" "$out/pages_integrated.tsv"
"$out/providers_stock" > "$out/providers_stock.tsv"
"$out/providers_integrated" > "$out/providers_integrated.tsv"
cmp "$out/providers_stock.tsv" "$out/providers_integrated.tsv"
"$out/closed_stock" > "$out/closed_stock.tsv"
"$out/closed_integrated" > "$out/closed_integrated.tsv"
cmp "$out/closed_stock.tsv" "$out/closed_integrated.tsv"
"$out/wide_stock" > "$out/wide_stock.tsv"
"$out/wide_integrated" > "$out/wide_integrated.tsv"
cmp "$out/wide_stock.tsv" "$out/wide_integrated.tsv"
cd "$out"
python3 "$adapter/../messages.py" > message_vectors.lsrk
cat saves.lsrk message_vectors.lsrk > messages.lsrk
"$LASER" test messages.lsrk | tee messages.log
