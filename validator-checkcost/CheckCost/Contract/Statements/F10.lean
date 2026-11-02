import CheckCost.Contract.Frames
import CheckCost.Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open CheckCost.Contract
namespace CheckCost.Contract.Statements.F10
def s0000 : Stmt := (.seq (.seq (.assign "$thresholdNumericDigit0" (.lit (.bits .w8 0))) (.ite .skip (.binary .lt .unsigned (.local "i@265") (.lit (.bits .w64 309))) (.load "$thresholdNumericDigit0" "$threshold" (.local "i@265") "value" (.guard ⟨"number.lsr", 4, 35, []⟩ "E_INDEX_OUT_OF_RANGE")) .skip)) (.seq (.fact ⟨"threshold pool digit in 0..9", (.inRange .unsigned (.local "$thresholdNumericDigit0") 0 9), .source, ⟨"number.lsr", 4, 35, []⟩⟩) (.ret [(.binary .add .unsigned (.local "$thresholdNumericDigit0") (.lit (.bits .w8 48)))])))
theorem checked_s0000 : checkStmt program CheckCost.Contract.Frames.F10.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F10.get001, CheckCost.Contract.Frames.F10.get000]; all_goals decide +kernel
theorem body_eq : fn_937.body = s0000 := by rfl
theorem stmt_ok : checkStmt program CheckCost.Contract.Frames.F10.frame 0 fn_937.body = .ok () := by
  rw [body_eq]; exact checked_s0000
theorem function_ok : oneFunction program fn_937 = .ok () :=
  oneFunction_ok program fn_937 CheckCost.Contract.Frames.F10.frame CheckCost.Contract.Frames.F10.frame_eq CheckCost.Contract.Frames.F10.preflight_ok stmt_ok CheckCost.Contract.Frames.F10.dag_ok
end CheckCost.Contract.Statements.F10
