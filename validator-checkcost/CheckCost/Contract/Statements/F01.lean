import CheckCost.Contract.Frames
import CheckCost.Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open CheckCost.Contract
namespace CheckCost.Contract.Statements.F01
def s0000 : Stmt := (.seq (.seq (.assign "$equalityLeft0" (.local "c@536")) (.seq (.assign "$equalityRight1" (.lit (.bits .w8 32))) (.assign "$shortCircuitLeft2" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft0") (.local "$equalityRight1")))))) (.seq (.assign "$shortCircuitResult3" (.local "$shortCircuitLeft2")) (.seq (.ite .skip (.local "$shortCircuitLeft2") .skip (.seq (.assign "$equalityLeft4" (.local "c@536")) (.seq (.assign "$equalityRight5" (.lit (.bits .w8 9))) (.assign "$shortCircuitResult3" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft4") (.local "$equalityRight5"))))))) (.ret [(.local "$shortCircuitResult3")]))))
theorem checked_s0000 : checkStmt program CheckCost.Contract.Frames.F01.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F01.get001, CheckCost.Contract.Frames.F01.get005, CheckCost.Contract.Frames.F01.get002, CheckCost.Contract.Frames.F01.get006, CheckCost.Contract.Frames.F01.get003, CheckCost.Contract.Frames.F01.get004, CheckCost.Contract.Frames.F01.get000]; all_goals decide +kernel
theorem body_eq : fn_942.body = s0000 := by rfl
theorem stmt_ok : checkStmt program CheckCost.Contract.Frames.F01.frame 0 fn_942.body = .ok () := by
  rw [body_eq]; exact checked_s0000
theorem function_ok : oneFunction program fn_942 = .ok () :=
  oneFunction_ok program fn_942 CheckCost.Contract.Frames.F01.frame CheckCost.Contract.Frames.F01.frame_eq CheckCost.Contract.Frames.F01.preflight_ok stmt_ok CheckCost.Contract.Frames.F01.dag_ok
end CheckCost.Contract.Statements.F01
