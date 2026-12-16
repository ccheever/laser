#!/bin/bash
set -euo pipefail
src="$SCENE_DIR"
cd "$RUST_TREE"
compiler=$(rustup which rustc)
if [ "$1" = vectors ]; then
    "$compiler" --edition 2021 -O "$src/oracle/debug_table.rs" -o "$TMPDIR/debug-table"
    "$TMPDIR/debug-table" >"$TMPDIR/debug_table.lsrk"
    cmp "$TMPDIR/debug_table.lsrk" "$src/debug_table.lsrk"
fi
if [ "$1" = measure ]; then
    export CARGO_TARGET_DIR="$TMPDIR/measure-oracle"
    export RUSTFLAGS="--cfg exact_core_no_std"
    cargo build --offline --locked --release -p exact-scene --message-format=json >"$TMPDIR/cargo-$1.jsonl"
elif [ "$1" = native ]; then
    export CARGO_TARGET_DIR="$TMPDIR/native-oracle"
    export RUSTFLAGS="--cfg exact_native --cfg exact_typography"
    cargo build --offline --locked --release -p exact-scene --message-format=json >"$TMPDIR/cargo-$1.jsonl"
else
    cargo build --offline --locked --release -p exact-scene -p exact-scene-images --features exact-scene/native_headers --message-format=json >"$TMPDIR/cargo-$1.jsonl"
fi
cd "$TMPDIR"
deps=()
python3 "$src/oracle/artifacts.py" <"cargo-$1.jsonl" >"artifacts-$1.tsv"
while IFS=$'\t' read -r key value; do
    case "$key" in
        path) deps+=(-L "dependency=$value");;
        exact_scene) scene="$value";;
        exact_scene_images) images="$value";;
        serde_json) json="$value";;
    esac
done <"artifacts-$1.tsv"
flags=(--edition 2021 -C panic=abort -C opt-level=3 "${deps[@]}" --extern exact_scene="$scene")
if [ "$1" = measure ]; then
    "$compiler" "${flags[@]}" "$src/oracle/measure.rs" -o measure
    ./measure
elif [ "$1" = native ]; then
    "$compiler" "${flags[@]}" "$src/oracle/native.rs" -o native-vectors
    ./native-vectors
    "$compiler" "${flags[@]}" --cfg test "$src/oracle/positions.rs" -o positions
    ./positions
    "$compiler" "${flags[@]}" --cfg test --cfg exact_native "$src/oracle/navigation.rs" -o navigation-native
    ./navigation-native
else
    flags+=(--extern exact_scene_images="$images")
    if [ "$1" = skip ]; then
        ulimit -c 0
        python3 "$src/oracle/skip.py" generate
        "$compiler" "${flags[@]}" -C opt-level=1 skip.rs -L . -l static=scene -o skip
        python3 "$src/oracle/skip.py" run
        exit 0
    fi
    if [ "$1" = vectors ]; then
        python3 "$src/oracle/fixtures.py" layout
        "$compiler" "${flags[@]}" "$src/oracle/harvest.rs" -o harvest
        ./harvest
        "$compiler" "${flags[@]}" "$src/oracle/publication.rs" -o publication
        ./publication
        "$compiler" "${flags[@]}" --cfg test "$src/oracle/navigation.rs" -o navigation
        rm -f navigation.bin
        ./navigation
        "$compiler" "${flags[@]}" "$src/oracle/placements.rs" -o placements
        ./placements
        "$compiler" "${flags[@]}" "$src/oracle/rich.rs" -o rich
        ./rich
        "$compiler" "${flags[@]}" --cfg test "$src/oracle/pairs.rs" -o pairs
        ./pairs
        "$compiler" "${flags[@]}" --cfg test --cfg scene_images "$src/oracle/pairs.rs" -o pairs-images
        ./pairs-images
        "$compiler" "${flags[@]}" --extern serde_json="$json" "$src/oracle/select.rs" -o select
        ./select
        "$compiler" "${flags[@]}" --extern serde_json="$json" "$src/oracle/emit.rs" -o emit-test
        (ulimit -c 0; ./emit-test)
        "$compiler" "${flags[@]}" --extern serde_json="$json" "$src/oracle/generators.rs" -o generators
        ./generators
        "$compiler" "${flags[@]}" --extern serde_json="$json" "$src/oracle/native_emit.rs" -o native-emit
        ./native-emit
    else
        "$compiler" "${flags[@]}" "$src/oracle/main.rs" -L . -l static=scene -o compare
        ./compare "$1"
        if [ "$1" = compare ]; then
            bash "$src/oracle/profiles.sh" "$compiler"
            "$compiler" "${flags[@]}" --extern serde_json="$json" --cfg compare_schema "$src/oracle/select.rs" -L . -l static=scene -o schema-compare
            ./schema-compare
            "$compiler" "${flags[@]}" --cfg compare_publication "$src/oracle/publication.rs" -L . -l static=scene -o publication-compare
            ./publication-compare
            deps=()
            while IFS=$'\t' read -r key value; do
                case "$key" in
                    path) deps+=(-L "dependency=$value");;
                    exact_scene) scene="$value";;
                esac
            done <artifacts-native.tsv
            flags=(--edition 2021 -C panic=abort -C opt-level=3 "${deps[@]}" --extern exact_scene="$scene")
            "$compiler" "${flags[@]}" --cfg test --cfg compare_stack "$src/oracle/positions.rs" -L . -l static=scene -o stack-compare
            ./stack-compare
        fi
    fi
fi
