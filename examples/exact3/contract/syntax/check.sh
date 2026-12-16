#!/usr/bin/env bash
set -euo pipefail
# Standalone rustc consumers need ordinary object code on Apple ld.
export CARGO_PROFILE_RELEASE_LTO=false
src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export TMPDIR="$CARGO_TARGET_DIR/contract-syntax"
mkdir -p "$TMPDIR"
here=$(mktemp -d "$TMPDIR/run.XXXXXXXX")
echo "$here"
cd "$here"
if [[ ${1:-} != build ]]; then
    if [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then
        cp "$KPORT/compiler-pin" compiler-pin
        cp "$KPORT/exact3-pin" exact3-pin
    else
        printf '%s\n' "${K_PIN:?set K_PIN to the compiler commit}" > compiler-pin
        printf '%s\n' "${EXACT3_PIN:?set EXACT3_PIN to the reference commit}" > exact3-pin
    fi
fi
python3 -B "$src/../../base/refresh.py" "$src/vendor/base" | tee base.log
# The base refresh checks every K byte. Check the release marker too,
# before the first compiler invocation or Cargo build.
if [[ -f $src/members/oracle/base.py ]]; then
    python3 -B "$src/members/oracle/base.py" | tee base-marker.log
fi
python3 -B "$src/oracle/join.py" "$here"
"$LASER" verify joined.lsrk --lean --target=native64 > joined.verify.log || { tail -30 joined.verify.log; exit 1; }
grep "LEAN " joined.verify.log
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi "$here/all_abi" --static-lib "$here/libjoined.a" > joined.native.log
"$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_lex > joined.wasm.log
# Run the production graph as well as the standalone mutation input.
"$LASER" verify graph.lsrk --lean --target=native64 > graph.verify.log || { tail -30 graph.verify.log; exit 1; }
grep "LEAN " graph.verify.log
while read -r module; do
    "$LASER" verify "$module" --lean --target=native64 > "$module.verify.log"
    grep "LEAN " "$module.verify.log"
done < <(cat "$src/shared/sources.txt"; echo motion_slots.lsrk; echo document.lsrk)
"$LASER" build graph.lsrk --release --lean --target=native64 --emit-abi "$here/graph_abi" --static-lib "$here/libgraph.a" > graph.native.log
"$LASER" build graph.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_p_tree_view --wasm-export laser_cs_p_span_map --wasm-export laser_cs_p_store_extent --wasm-export laser_cs_p_extent_close --wasm-export laser_cs_p_file_request --wasm-export laser_cs_p_session_open --wasm-export laser_cs_p_session_finish --wasm-export laser_cs_p_boot --wasm-export laser_cs_p_retired_id --wasm-export laser_cs_p_apply_optional --wasm-export laser_cs_p_margin_map --wasm-export laser_cs_known_unit_static --wasm-export laser_cs_scan_raw --wasm-export laser_cs_lex --wasm-export laser_cs_p_action_line --wasm-export laser_cs_p_action --wasm-export laser_cs_scope_literal_roles --wasm-export laser_cs_rescope --wasm-export laser_cs_implicit_notfound --wasm-export laser_cs_implicit_notfound_view --wasm-export laser_cs_resolve_clock_timelines --wasm-export laser_cs_summary --wasm-export laser_cs_scope_collect > graph.wasm.log
python3 -B "$src/oracle/graph.py"
bash "$src/shared/motion-check.sh" "$@" | tee motion.log
bash "$src/shared/document-check.sh" | tee document.log
bash "$src/shared/equality-check.sh" | tee equality.log
bash "$src/shared/expanded-check.sh" | tee expanded.log
bash "$src/shared/parser-check.sh" | tee parser.log
if [[ ${1:-} == build ]]; then exit 0; fi
: "${RUST_TREE:?point RUST_TREE at the pinned Exact3 checkout}"
if [[ $# == 0 ]]; then
    bash "$src/shared/check.sh" | tee shared.log
    bash "$src/shared/diagnostics-check.sh" | tee diagnostics.log
    bash "$src/shared/partial-check.sh" | tee partial.log
    bash "$src/shared/source-check.sh" | tee source.log
    python3 -B "$src/oracle/inspection.py" | tee inspection.log
    mkdir records
    (cd records && python3 -B "$src/oracle/imports.py") | tee records.log
    node "$src/cursor/oracle/session.js" graph.wasm | tee graph.session.log
    node "$src/oracle/actions.js" actions.bin | tee actions.log
    K_ACTION_ABI="$here/graph_abi/graph.rs" rustc --edition 2024 -O -L "$here" -l static=graph "$src/oracle/actions.rs" -o actions
    ./actions | tee -a actions.log
    python3 -B "$src/oracle/evidence.py" --ledger
    python3 -B "$src/oracle/groups.py"
    export K_PIN=$(cat compiler-pin) EXACT3_PIN=$(cat exact3-pin)
    failed=()
    python3 -B "$src/oracle/assembly.py" --prepare
    echo "Checking cursor, tree and expression integration"
    if "$LASER" test assembled.lsrk --native-timeout-ms 3600000 2>&1 | tee assembled.log; then
        python3 -B "$src/oracle/assembly.py" | tee assembly.negative.log || failed+=(assembly_mutations)
    else
        failed+=(assembly)
    fi
    while read -r group; do
        if [[ $group == lex ]]; then continue; fi
        if [[ ! -f $src/$group/check.sh ]]; then
            echo "Missing $group/check.sh" >&2
            failed+=("$group")
            continue
        fi
        echo "Checking $group"
        set +e
        # Different scratch workspaces instrument the same Rust package
        # with different capture formats. Cargo can reuse test executables
        # across them if they share a target directory.
        # Keep package names out of this prefix. Migration attributes
        # integration tests by their Cargo package directory.
        (
            # These two drivers explicitly pass -C lto=thin to rustc.
            if [[ $group == tree || $group == members ]]; then
                export CARGO_PROFILE_RELEASE_LTO=thin
            fi
            export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/syntax-groups/$group"
            mkdir -p "$CARGO_TARGET_DIR" && cd "$here/workspace/contract/syntax/$group" && exec bash ./check.sh
        ) </dev/null > "$here/$group.log" 2>&1
        status=$?
        set -e
        printf '%s\n' "$status" > "$here/$group.status"
        if [[ $status != 0 ]]; then
            tail -30 "$here/$group.log" | cut -c1-300
            failed+=("$group")
        fi
    done < "$here/groups.txt"
    if [[ -f cursor.status && $(<cursor.status) == 0 ]]; then
        echo "Checking nested action statements"
        # Link the fresh, unmodified parser captured by the cursor group
        # and the joined production graph from this run.
        (
            export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/syntax-groups/cursor"
            here=$(head -1 cursor.log)
            source "$src/oracle/compile.sh"
            K_ACTION_ABI="$PWD/graph_abi/graph.rs" rustc --edition 2024 -O -C panic=abort \
                -L "$PWD" -l static=graph "${deps[@]}" --extern "cs_capture=$here/libcs_capture.rlib" \
                "$src/oracle/nested.rs" -o nested
            ./nested
        ) | tee nested.log || failed+=(nested)
    else
        failed+=(nested)
    fi
    echo "Checking lex"
fi
cd "$RUST_TREE"
source "$src/oracle/lexer.sh"
