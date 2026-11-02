import CheckCost.Contract.Frames
import CheckCost.Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open CheckCost.Contract
namespace CheckCost.Contract.Statements.F02
def s0000 : Stmt := (.seq (.ite (.seq (.assign "$lhs1" (.local "i@698")) (.assign "$rhs2" (.len "b"))) (.binary .lt .unsigned (.local "$lhs1") (.local "$rhs2")) (.seq (.seq (.assign "$index3" (.local "i@698")) (.guard (.binary .lt .unsigned (.local "$index3") (.len "b")) ⟨"scan.lsr", 32, 5, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField4" "b" (.local "$index3") "value" (.guard ⟨"scan.lsr", 32, 5, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$ifResult0" (.local "$loadField4")))) (.assign "$ifResult0" (.lit (.bits .w8 0)))) (.ret [(.local "$ifResult0")]))
theorem checked_s0000 : checkStmt program CheckCost.Contract.Frames.F02.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F02.get001, CheckCost.Contract.Frames.F02.get004, CheckCost.Contract.Frames.F02.get002, CheckCost.Contract.Frames.F02.get005, CheckCost.Contract.Frames.F02.get003, CheckCost.Contract.Frames.F02.get000]; all_goals decide +kernel
theorem body_eq : fn_944.body = s0000 := by rfl
theorem stmt_ok : checkStmt program CheckCost.Contract.Frames.F02.frame 0 fn_944.body = .ok () := by
  rw [body_eq]; exact checked_s0000
theorem function_ok : oneFunction program fn_944 = .ok () :=
  oneFunction_ok program fn_944 CheckCost.Contract.Frames.F02.frame CheckCost.Contract.Frames.F02.frame_eq CheckCost.Contract.Frames.F02.preflight_ok stmt_ok CheckCost.Contract.Frames.F02.dag_ok
end CheckCost.Contract.Statements.F02
