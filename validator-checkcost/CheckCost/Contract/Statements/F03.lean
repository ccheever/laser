import CheckCost.Contract.Frames
import CheckCost.Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open CheckCost.Contract
namespace CheckCost.Contract.Statements.F03
def s0000 : Stmt := (.seq (.seq (.assign "$lhs0" (.local "c@264")) (.assign "$rhs1" (.lit (.bits .w8 65)))) (.seq (.assign "$shortCircuitLeft2" (.binary .ge .unsigned (.local "$lhs0") (.local "$rhs1"))) (.assign "$shortCircuitResult3" (.local "$shortCircuitLeft2"))))
theorem checked_s0000 : checkStmt program CheckCost.Contract.Frames.F03.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F03.get001, CheckCost.Contract.Frames.F03.get002, CheckCost.Contract.Frames.F03.get003, CheckCost.Contract.Frames.F03.get004, CheckCost.Contract.Frames.F03.get000]; all_goals decide +kernel
def s0001 : Stmt := (.seq (.ite .skip (.local "$shortCircuitLeft2") (.seq (.assign "$lhs4" (.local "c@264")) (.seq (.assign "$rhs5" (.lit (.bits .w8 90))) (.assign "$shortCircuitResult3" (.binary .le .unsigned (.local "$lhs4") (.local "$rhs5"))))) .skip) (.assign "$shortCircuitLeft6" (.local "$shortCircuitResult3")))
theorem checked_s0001 : checkStmt program CheckCost.Contract.Frames.F03.frame 0 s0001 = .ok () := by
  simp only [s0001, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F03.get005, CheckCost.Contract.Frames.F03.get006, CheckCost.Contract.Frames.F03.get003, CheckCost.Contract.Frames.F03.get007, CheckCost.Contract.Frames.F03.get004, CheckCost.Contract.Frames.F03.get000]; all_goals decide +kernel
def s0002 : Stmt := (.seq (.assign "$shortCircuitResult7" (.local "$shortCircuitLeft6")) (.seq (.ite .skip (.local "$shortCircuitLeft6") .skip (.seq (.seq (.assign "$lhs8" (.local "c@264")) (.seq (.assign "$rhs9" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft10" (.binary .ge .unsigned (.local "$lhs8") (.local "$rhs9"))))) (.seq (.assign "$shortCircuitResult11" (.local "$shortCircuitLeft10")) (.seq (.ite .skip (.local "$shortCircuitLeft10") (.seq (.assign "$lhs12" (.local "c@264")) (.seq (.assign "$rhs13" (.lit (.bits .w8 122))) (.assign "$shortCircuitResult11" (.binary .le .unsigned (.local "$lhs12") (.local "$rhs13"))))) .skip) (.assign "$shortCircuitResult7" (.local "$shortCircuitResult11")))))) (.ret [(.local "$shortCircuitResult7")])))
theorem checked_s0002 : checkStmt program CheckCost.Contract.Frames.F03.frame 0 s0002 = .ok () := by
  simp only [s0002, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F03.get013, CheckCost.Contract.Frames.F03.get009, CheckCost.Contract.Frames.F03.get014, CheckCost.Contract.Frames.F03.get010, CheckCost.Contract.Frames.F03.get011, CheckCost.Contract.Frames.F03.get007, CheckCost.Contract.Frames.F03.get012, CheckCost.Contract.Frames.F03.get008, CheckCost.Contract.Frames.F03.get000]; all_goals decide +kernel
def s0003 : Stmt := (.seq s0001 s0002)
theorem checked_s0003 : checkStmt program CheckCost.Contract.Frames.F03.frame 0 s0003 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F03.frame 0 s0001 s0002 checked_s0001 checked_s0002
def s0004 : Stmt := (.seq s0000 s0003)
theorem checked_s0004 : checkStmt program CheckCost.Contract.Frames.F03.frame 0 s0004 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F03.frame 0 s0000 s0003 checked_s0000 checked_s0003
theorem body_eq : fn_939.body = s0004 := by rfl
theorem stmt_ok : checkStmt program CheckCost.Contract.Frames.F03.frame 0 fn_939.body = .ok () := by
  rw [body_eq]; exact checked_s0004
theorem function_ok : oneFunction program fn_939 = .ok () :=
  oneFunction_ok program fn_939 CheckCost.Contract.Frames.F03.frame CheckCost.Contract.Frames.F03.frame_eq CheckCost.Contract.Frames.F03.preflight_ok stmt_ok CheckCost.Contract.Frames.F03.dag_ok
end CheckCost.Contract.Statements.F03
