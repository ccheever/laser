import S4Shape.V2.Scan.LiteralRows
import S4Shape.V2.Scan.DecimalFrontCode
import S4Shape.V2.Scan.DecimalDispatchCode
import S4Shape.V2.Scan.DecimalColumnCode
import S4Shape.V2.Scan.FrozenRoutes
import S4Shape.V2.Scan.Resources
import Lean

/-!
[observed] Scan-progress audit, included by the package default audit. The
literal syntax, whitespace/comment routes and numeric interior are closed; four smaller residuals remain explicit.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — inspect the actual dependency cones and canonical row type.
-/
namespace S4Shape.V2.ScanProgress.Audit
open Lean Elab Command
set_option maxRecDepth 32768
set_option maxHeartbeats 0
set_option Elab.async false

example : BodyRows → EmitRefines → IdentRefines →
    Completes LaserFragment.fn_934 shapeScan S4Shape.ScanPre := scan_progress_of_rows

example : LiteralRows → EmitRefines → IdentRefines →
    Completes LaserFragment.fn_934 shapeScan S4Shape.ScanPre := scan_progress_of_literal_rows

run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let closed := #[``code_rows,``params_eq,``name_eq,``scan_spine,``body_shape,``outer_shape,``annotation_eq,``cursor_decl,
    ``Path.refl,``Path.trans,``Path.todoStep,``Path.of_checked,``paired_runs_of_paths,
    ``origin_of_entries,``Sync.with_todo,``Sync.variant_source,``Sync.header_inputs,
    ``target_checks,``target_rank_checks,``target_rank,``target_condition,``target_prep,
    ``target_admission,``target_entry_inputs,``target_initialization,``initialization_pair,
    ``admission_pair,``body_progress,``header_progress,``loop_pair,
    ``S4Shape.V2.scan_progress_of_rows,``frozen_scan_complete,``frozen_whitespace,
    ``frozen_comment,``frozen_routing,``frozen_body_progress,
    ``Sync.source_bytes,``Sync.source_initialized,``Sync.byte_eq,``Sync.caller_cells,
    ``Sync.variant_tokens,``Sync.source_fetch,``Sync.source_lengths,
    ``S4Shape.V2.ScanProgress.comment_break_checks,``S4Shape.V2.ScanProgress.target_comment,``S4Shape.V2.ScanProgress.comment_route,
    ``S4Shape.V2.ScanProgress.comment_shape,``S4Shape.V2.ScanProgress.comment_look_shape,``S4Shape.V2.ScanProgress.comment_prep_shape,
    ``S4Shape.V2.ScanProgress.comment_arm_shape,``S4Shape.V2.ScanProgress.comment_arm_parts,``S4Shape.V2.ScanProgress.comment_arguments_exec,
    ``S4Shape.V2.ScanProgress.comment_call_exec,``S4Shape.V2.ScanProgress.comment_comparison_exec,``S4Shape.V2.ScanProgress.comment_arm_exec,
    ``S4Shape.V2.ScanProgress.comment_read_exec,``S4Shape.V2.ScanProgress.comment_white_exec,``S4Shape.V2.ScanProgress.comment_set_exec,
    ``S4Shape.V2.ScanProgress.comment_prep_exec,``S4Shape.V2.ScanProgress.comment_branch_exec,``S4Shape.V2.ScanProgress.comment_front_exec,
    ``S4Shape.V2.ScanProgress.Decimal.prep_certificate,``S4Shape.V2.ScanProgress.Decimal.body_certificate,``S4Shape.V2.ScanProgress.Decimal.loop_shape,
    ``S4Shape.V2.ScanProgress.Decimal.cond_shape,``S4Shape.V2.ScanProgress.Decimal.invariants_shape,``S4Shape.V2.ScanProgress.Decimal.rankchecks_shape,
    ``S4Shape.V2.ScanProgress.Decimal.column_difference_eval,``S4Shape.V2.ScanProgress.Decimal.column_value_eval,``S4Shape.V2.ScanProgress.Decimal.column_range_eval,
    ``S4Shape.V2.ScanProgress.Decimal.column_cast_eval,``S4Shape.V2.ScanProgress.Decimal.column_shape,``S4Shape.V2.ScanProgress.Decimal.column_arithmetic_exec,
    ``S4Shape.V2.ScanProgress.Decimal.column_conversion_exec,``S4Shape.V2.ScanProgress.Decimal.column_write_exec,``S4Shape.V2.ScanProgress.Decimal.literal_column_certificate,
    ``S4Shape.V2.ScanProgress.Decimal.route_test,``S4Shape.V2.ScanProgress.Decimal.dispatch_certificate,``S4Shape.V2.ScanProgress.Decimal.vendor_certificate,
    ``S4Shape.V2.ScanProgress.Decimal.numeric_test,``S4Shape.V2.ScanProgress.Decimal.numeric_certificate,``S4Shape.V2.ScanProgress.Decimal.number_loop,
    ``S4Shape.V2.ScanProgress.Decimal.number_loop_certificate,``S4Shape.V2.ScanProgress.Decimal.restrict_read,``S4Shape.V2.ScanProgress.Decimal.number_exec_sound,
    ``S4Shape.V2.ScanProgress.Decimal.exponent_certificate,``S4Shape.V2.ScanProgress.Decimal.source_input_bound,``S4Shape.V2.ScanProgress.Decimal.v_source_of_read,
    ``S4Shape.V2.ScanProgress.Decimal.facts_todo,``S4Shape.V2.ScanProgress.Decimal.read_effect_params,``S4Shape.V2.ScanProgress.Decimal.facts_after,
    ``S4Shape.V2.ScanProgress.Decimal.exec_sound,``S4Shape.V2.ScanProgress.Decimal.loop_invariants,``S4Shape.V2.ScanProgress.Decimal.loop_rankchecks,
    ``S4Shape.V2.ScanProgress.Decimal.loop_rank,``S4Shape.V2.ScanProgress.Decimal.loop_rank_sign,``S4Shape.V2.ScanProgress.Decimal.loop_extra,
    ``S4Shape.V2.ScanProgress.Decimal.loop_iteration,``S4Shape.V2.ScanProgress.Decimal.fraction_certificate,``S4Shape.V2.ScanProgress.Decimal.front_certificate,
    ``S4Shape.V2.ScanProgress.Decimal.number_prefix_pair,``S4Shape.V2.ScanProgress.Decimal.loopCode_injective,``S4Shape.V2.ScanProgress.Decimal.selectLoop_code,
    ``S4Shape.V2.ScanProgress.Decimal.selectLoop_sound,``S4Shape.V2.ScanProgress.Decimal.sizeRead_sound,``S4Shape.V2.ScanProgress.Decimal.read_cons,
    ``S4Shape.V2.ScanProgress.Decimal.read_filter_keep,``S4Shape.V2.ScanProgress.Decimal.loopAtom_code,``S4Shape.V2.ScanProgress.Decimal.loopAtom_sound,
    ``S4Shape.V2.ScanProgress.Decimal.digit_loop_head,``S4Shape.V2.ScanProgress.Decimal.digit_loop,``S4Shape.V2.ScanProgress.Decimal.digit_loop_exact,
    ``S4Shape.V2.ScanProgress.Decimal.mantissa_shape,``S4Shape.V2.ScanProgress.Decimal.mantissa_certificate,``S4Shape.V2.ScanProgress.Decimal.number_prefix,
    ``S4Shape.V2.ScanProgress.Decimal.decimal_loaded_of_rows,``S4Shape.V2.ScanProgress.Decimal.scan_digits_congr,``S4Shape.V2.ScanProgress.Decimal.endpoint_congr,
    ``S4Shape.V2.ScanProgress.Decimal.fraction_ok_congr,``S4Shape.V2.ScanProgress.Decimal.fraction_end_congr,``S4Shape.V2.ScanProgress.Decimal.exponent_begin_congr,
    ``S4Shape.V2.ScanProgress.Decimal.exponent_ok_congr,``S4Shape.V2.ScanProgress.Decimal.number_end_congr,``S4Shape.V2.ScanProgress.Decimal.numeric_snapshot_congr,
    ``S4Shape.V2.ScanProgress.Decimal.frozen_number_prefix,``S4Shape.V2.ScanProgress.LiteralControl.guard_true,``S4Shape.V2.ScanProgress.LiteralControl.seq_normal,
    ``S4Shape.V2.ScanProgress.LiteralControl.seq_break,``S4Shape.V2.ScanProgress.LiteralControl.ite_select,``S4Shape.V2.ScanProgress.front_shape,
    ``S4Shape.V2.ScanProgress.white_shape,``S4Shape.V2.ScanProgress.read_shape,``S4Shape.V2.ScanProgress.white_prep_exec,
    ``S4Shape.V2.ScanProgress.literal_read_exec,``S4Shape.V2.ScanProgress.white_condition_eval,``S4Shape.V2.ScanProgress.white_guard_eval,
    ``S4Shape.V2.ScanProgress.white_sum_eval,``S4Shape.V2.ScanProgress.literal_white_advance_exec,``S4Shape.V2.ScanProgress.literal_ite_true,
    ``S4Shape.V2.ScanProgress.literal_white_exec,``S4Shape.V2.ScanProgress.token_rows_of_literal_rows,``S4Shape.V2.scan_progress_of_literal_rows,
    ``S4Shape.V2.ScanProgress.read_spine,``S4Shape.V2.ScanProgress.load_pair,``S4Shape.V2.ScanProgress.route_of_loaded,
    ``S4Shape.V2.ScanProgress.body_rows_of_tokens,``S4Shape.V2.scan_progress_of_tokens,``S4Shape.V2.ScanProgress.body_front_shape,
    ``S4Shape.V2.ScanProgress.literal_front_white_exec,``S4Shape.V2.ScanProgress.target_whitespace,``S4Shape.V2.ScanProgress.whitespace_route]
  for name in closed do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
  logInfo m!"V2 scan_progress: {closed.size} checked result cones; zero admissions. Literal syntax, whitespace/comment and the numeric interior are closed; LiteralRows has four explicit local residuals."

#print axioms S4Shape.V2.scan_progress_of_rows
#print axioms frozen_scan_complete
#print axioms frozen_body_progress
#print axioms scan_spine
#print axioms whitespace_route
#print axioms comment_route
#print axioms Decimal.number_prefix_pair
#print axioms S4Shape.V2.scan_progress_of_literal_rows
end S4Shape.V2.ScanProgress.Audit
