#!/usr/bin/env bash
set -euo pipefail
# Standalone rustc consumers need ordinary object code on Apple ld.
export CARGO_PROFILE_RELEASE_LTO=false
group_src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
src=$(cd "$group_src/.." && pwd)
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/contract-syntax"
mkdir -p "$TMPDIR"
here=$(mktemp -d "$TMPDIR/cursor.XXXXXXXX")
echo "$here"
cd "$here"
rustc --version >rustc
if [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then
    cp "$KPORT/compiler-pin" compiler-pin
    cp "$KPORT/exact3-pin" exact3-pin
else
    printf '%s\n' "${K_PIN:?}" >compiler-pin
    printf '%s\n' "${EXACT3_PIN:?}" >exact3-pin
fi
python3 "$src/oracle/join.py" "$here" lex cursor
cp joined.lsrk syntax.lsrk
source "$group_src/oracle/prepare.sh"
python3 -B "$group_src/oracle/pack.py"
python3 -B "$src/oracle/audit.py" cursor --compare
cat syntax.lsrk keywords.lsrk "$group_src/tests.lsrk" "$group_src/oracle/control_replay.lsrk" "$group_src/oracle/declaration_replay.lsrk" "$group_src/oracle/args_replay.lsrk" "$group_src/oracle/repair_replay.lsrk" repairs.lsrk closing.lsrk "$group_src/oracle/replay.lsrk" trees.lsrk >cursor_tests.lsrk
"$LASER" test cursor_tests.lsrk | tee parity.log
python3 -B "$group_src/oracle/negative.py" | tee negative.log
"$LASER" verify syntax.lsrk --lean --target=native64 >verify.log
grep "LEAN " verify.log
"$LASER" build syntax.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libsyntax.a" >native.log
python3 -B "$src/oracle/harvest.py" setup
export CS_CST="$group_src/oracle/cst_build.rs"
source "$src/oracle/adapter/test.sh"
source "$group_src/oracle/check_matches.sh" | tee installed-matches.log
bash "$group_src/omissions.sh" "$here" | tee omissions.log
source "$group_src/oracle/generated.sh" | tee generated.log
"$LASER" build syntax.lsrk --release --lean --target=wasm32 \
    --wasm-export laser_cs_p_span_map --wasm-export laser_cs_p_store_extent --wasm-export laser_cs_p_extent_close --wasm-export laser_cs_p_file_request --wasm-export laser_cs_p_session_open --wasm-export laser_cs_p_session_finish --wasm-export laser_cs_p_boot --wasm-export laser_cs_p_retired_id --wasm-export laser_cs_p_apply_optional --wasm-export laser_cs_p_margin_map \
    --wasm-export laser_cs_p_expr_effects --wasm-export laser_cs_p_decl_conflict --wasm-export laser_cs_p_file_outcome --wasm-export laser_cs_p_spelling --wasm-export laser_cs_p_repeated --wasm-export laser_cs_p_indent --wasm-export laser_cs_p_required --wasm-export laser_cs_p_signature_step --wasm-export laser_cs_p_decl_head --wasm-export laser_cs_p_timeline_row --wasm-export laser_cs_p_call_plans --wasm-export laser_cs_p_method_error --wasm-export laser_cs_p_decl_result --wasm-export laser_cs_p_import_line --wasm-export laser_cs_p_element_next --wasm-export laser_cs_p_element_name --wasm-export laser_cs_p_literal_step --wasm-export laser_cs_p_attr_fold --wasm-export laser_cs_p_attr_unit --wasm-export laser_cs_p_call_step --wasm-export laser_cs_p_optional_pass --wasm-export laser_cs_p_recovery_result --wasm-export laser_cs_p_attribute_boundary --wasm-export laser_cs_p_position --wasm-export laser_cs_p_lookahead --wasm-export laser_cs_p_word --wasm-export laser_cs_p_side_frame --wasm-export laser_cs_p_if_return --wasm-export laser_cs_p_if_chain --wasm-export laser_cs_p_if_then --wasm-export laser_cs_p_body_step --wasm-export laser_cs_cst_query --wasm-export laser_cs_p_source_text --wasm-export laser_cs_p_method_plan --wasm-export laser_cs_p_view_plan --wasm-export laser_cs_p_name_policy --wasm-export laser_cs_p_read_key --wasm-export laser_cs_p_named_row --wasm-export laser_cs_is_platform --wasm-export laser_cs_timer_hint --wasm-export laser_cs_unique_attrs --wasm-export laser_cs_p_duplicate_attr --wasm-export laser_cs_section_hint --wasm-export laser_cs_reserved_message --wasm-export laser_cs_p_consume --wasm-export laser_cs_p_line --wasm-export laser_cs_p_option_binder --wasm-export laser_cs_p_if_suffix --wasm-export laser_cs_p_interval_mark --wasm-export laser_cs_p_interval_end --wasm-export laser_cs_p_merge_refusals --wasm-export laser_cs_p_file_refusals --wasm-export laser_cs_p_property_errors --wasm-export laser_cs_is_reserved --wasm-export laser_cs_build_cst \
    --wasm-export laser_cs_cst_address --wasm-export laser_cs_p_statement --wasm-export laser_cs_p_statement_close --wasm-export laser_cs_p_node --wasm-export laser_cs_lex --wasm-export laser_cs_lex_cst \
    --wasm-export laser_cs_measure_edit_geometry --wasm-export laser_cs_wrap_diff_lines --wasm-export laser_cs_scan_raw | tee wasm.log
node "$group_src/oracle/wasm.js" | tee -a wasm.log
node "$group_src/oracle/session.js" | tee -a wasm.log
python3 -B "$group_src/oracle/evidence.py"
