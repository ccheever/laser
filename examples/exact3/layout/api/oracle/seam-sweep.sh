#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
export LA_WASM_CLANG=clang LASER_WASM_CC="$PWD/oracle/wasm-cc.sh"
case "$1" in
    resolved_text|paragraph_loans|engine_shaping|run_pages|corpus_style|line_publication|release_batches|corpus_views|corpus_session)
        exec python3 -B oracle/export_check.py "$@"
        ;;
esac
testfile="shared/${1}_tests.lsrk"
if [[ $1 = postings ]]; then
    folder=$(mktemp -d "$TMPDIR/postings_XXXXXXXX")
    trap 'rm -f "$folder"/{exchange,postings,postings_tests}.lsrk; rmdir "$folder"' EXIT
    cp shared/postings.lsrk "$testfile" "$folder"
    PYTHONPATH=oracle python3 -B -c 'from imports import modules,ROOT; print(modules((ROOT/"shared.lsrk").read_text())[1],end="")' > "$folder/exchange.lsrk"
    testfile=$folder/postings_tests.lsrk
elif [[ $1 = metal_manifest ]]; then
    file=$(mktemp "$TMPDIR/manifest_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import metal_manifest; print(metal_manifest())' >> "$file"
    testfile=$file
elif [[ $1 = validation || $1 = held_answers || $1 = style_debug ]]; then
    file=$(mktemp "$TMPDIR/validation_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" > "$file"
    PYTHONPATH=oracle python3 -B -c 'import seams,sys; print(getattr(seams,sys.argv[1])(True))' "$1" >> "$file"
    testfile=$file
elif [[ $1 = shape_dispatch ]]; then
    folder=$(mktemp -d "$TMPDIR/dispatch_XXXXXXXX")
    trap 'rm -f "$folder"/{exchange,postings,dispatch}.lsrk; rmdir "$folder"' EXIT
    PYTHONPATH=oracle python3 -B -c 'from seams import shape_dispatch, Path; import sys; shape_dispatch(Path(sys.argv[1]))' "$folder"
    testfile=$folder/dispatch.lsrk
elif [[ $1 = glyph_hash || $1 = line_holds ]]; then
    file=$(mktemp "$TMPDIR/line_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared.lsrk core/{lib,budget}.lsrk text/lines.lsrk > "$file"
    if [[ $1 = line_holds ]]; then
        PYTHONPATH=oracle python3 -B -c 'from seams import selection; print(selection("core/pages.lsrk","la_u32_page_key_slot"))' >> "$file"
        cat text/{index,intern}.lsrk >> "$file"
    fi
    cat "shared/${1}.lsrk" >> "$file"
    testfile=$file
elif [[ $1 = node_journal ]]; then
    file=$(mktemp shared/node_XXXXXXXX.lsrk)
    trap 'rm -f "$file"' EXIT
    cat "$testfile" > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import node_journal; print(node_journal(True))' >> "$file"
    testfile=$file
elif [[ $1 = ancestors ]]; then
    file=$(mktemp "$TMPDIR/ancestors_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared.lsrk vendor/layout/unit/lib.lsrk > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import ancestor_storage; print(ancestor_storage(True))' >> "$file"
    testfile=$file
elif [[ $1 = paged_text ]]; then
    file=$(mktemp "$TMPDIR/paged_text_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared.lsrk shared/paged_text.lsrk tree/scan.lsrk > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import selection; print(selection("tree/admission.lsrk","la_tree_classify","la_tree_classify_stored"))' >> "$file"
    testfile=$file
elif [[ $1 = grid_tree ]]; then
    file=$(mktemp "$TMPDIR/tree_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared.lsrk > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import grid_tree; print(grid_tree(True))' >> "$file"
    testfile=$file
elif [[ $1 = grid_flow ]]; then
    file=$(mktemp "$TMPDIR/flow_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared.lsrk > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import grid_flow; print(grid_flow(True))' >> "$file"
    testfile=$file
elif [[ $1 = grid_fragments ]]; then
    file=$(mktemp "$TMPDIR/fragments_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared.lsrk > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import grid_fragments; print(grid_fragments())' >> "$file"
    testfile=$file
elif [[ $1 = grid_questions ]]; then
    file=$(mktemp "$TMPDIR/questions_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared.lsrk vendor/layout/unit/lib.lsrk core/types.lsrk lists/{store,space}.lsrk shared/grid_questions.lsrk > "$file"
    testfile=$file
elif [[ $1 = grid_children ]]; then
    file=$(mktemp "$TMPDIR/children_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared.lsrk > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import child_operations; print(child_operations())' >> "$file"
    testfile=$file
elif [[ $1 = grid_checkpoint ]]; then
    file=$(mktemp "$TMPDIR/grid_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared.lsrk > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import child_operations, selection, Path; print(child_operations(),selection("lists/space.lsrk","la_lists_finish"),Path("lists/lanes.lsrk").read_text().split("fn la_lanes_container(")[0],Path("shared/grid_checkpoint.lsrk").read_text(),sep="\n")' >> "$file"
    testfile=$file
elif [[ $1 = chunks ]]; then
    file=$(mktemp "$TMPDIR/chunks_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import chunk_storage; print(chunk_storage())' >> "$file"
    testfile=$file
elif [[ $1 = inline_cache ]]; then
    file=$(mktemp "$TMPDIR/inline_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import inline_cache; from pathlib import Path; print(Path("shared.lsrk").read_text(),inline_cache(),sep="\n")' >> "$file"
    testfile=$file
elif [[ $1 = cold_context ]]; then
    file=$(mktemp "$TMPDIR/cold_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "$testfile" > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import cold_context; from run import join; print(join(),cold_context(),sep="\n")' >> "$file"
    testfile=$file
elif [[ $1 = calc_values ]]; then
    file=$(mktemp shared/calc_XXXXXXXX.lsrk)
    trap 'rm -f "$file"' EXIT
    cat "$testfile" > "$file"
    PYTHONPATH=oracle python3 -B -c 'from seams import calculation_files; from run import join; print(join(calculation_files()))' >> "$file"
    testfile=$file
elif [[ $1 = entries ]]; then
    file=$(mktemp "$TMPDIR/entries_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat vendor/base/table.lsrk core/map.lsrk shared/entries.lsrk "$testfile" > "$file"
    testfile=$file
elif [[ $1 = constructors ]]; then
    file=$(mktemp shared/make_XXXXXXXX.lsrk)
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared/constructors.lsrk > "$file"
    testfile=$file
elif [[ $1 = layout_callbacks || $1 = writes ]]; then
    file=$(mktemp "$TMPDIR/measure.XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat "shared/$1.lsrk" "$testfile" > "$file"
    testfile=$file
fi
if [[ $1 = line_holds ]]; then
    PYTHONPATH=oracle python3 -B -c 'from seams import line_view_test; print(line_view_test()[0])' >> "$testfile"
    if [[ ${2:-} = --fast ]]; then
        cat >> "$testfile" <<'K'

pub fn la_line_hold_probe() -> u32:
	facets fuel
	if not test_la_stock_line_views(): return 0
	if not test_la_line_view_share_refusal(): return 0
	if not test_la_line_view_lifetime(): return 0
	if not test_la_line_hold_retirement(): return 0
	if not test_la_line_hold_boundaries(): return 0
	return 1
K
        value=$("$LASER" run "$testfile" --entry la_line_hold_probe)
        [[ $value = 1 ]]
        exit
    fi
fi
if [[ $1 = paged_calcs && ${2:-} = --fast ]]; then
    file=$(mktemp shared/calc_pages_XXXXXXXX.lsrk)
    trap 'rm -f "$file"' EXIT
    cat "$testfile" > "$file"
    cat >> "$file" <<'K'

pub fn la_calc_page_probe() -> u32:
	facets fuel
	if not test_la_calc_page_crossing(): return 0
	if not test_la_calc_page_limits(): return 0
	return 1
K
    value=$("$LASER" run "$file" --entry la_calc_page_probe)
    [[ $value = 1 ]]
    exit
fi
if [[ $1 = node_journal && ${2:-} = --fast ]]; then
    cat >> "$testfile" <<'K'

pub fn la_node_probe() -> u32:
	facets fuel
	if test_la_node_journal_depth(): return 1
	return 0
K
    value=$("$LASER" run "$testfile" --entry la_node_probe)
    [[ $value = 1 ]]
    exit
fi
python3 -B oracle/laser_tests.py "$testfile"
if [[ $1 = pages || $1 = cache || $1 = patches || $1 = tree || $1 = frames || $1 = solvers || $1 = styles || $1 = factories || $1 = receipts || $1 = layout_job || $1 = fields || $1 = calculations || $1 = calc_values ]]; then
    "$LASER" build "$testfile" --target=wasm32 --release --lean -o "$TMPDIR/guards.wasm"
    node oracle/guards.mjs "$TMPDIR/guards.wasm" "$1"
fi
