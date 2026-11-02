import CheckCost.Contract.Frames
import CheckCost.Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open CheckCost.Contract
namespace CheckCost.Contract.Statements.F14
def s0000 : Stmt := (.seq (.seq (.assign "$eagerPredicateArgument0" (.local "c@429")) (.seq (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["digit at ⟨\"scan.lsr\", 16, 3, []⟩"]⟩⟩) (.assign "$lhs1" (.local "$eagerPredicateArgument0")))) (.seq (.seq (.assign "$rhs2" (.lit (.bits .w8 48))) (.assign "$shortCircuitLeft3" (.binary .ge .unsigned (.local "$lhs1") (.local "$rhs2")))) (.seq (.assign "$shortCircuitResult4" (.local "$shortCircuitLeft3")) (.ite .skip (.local "$shortCircuitLeft3") (.seq (.assign "$lhs5" (.local "$eagerPredicateArgument0")) (.seq (.assign "$rhs6" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult4" (.binary .le .unsigned (.local "$lhs5") (.local "$rhs6"))))) .skip))))
theorem checked_s0000 : checkStmt program CheckCost.Contract.Frames.F14.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F14.get001, CheckCost.Contract.Frames.F14.get002, CheckCost.Contract.Frames.F14.get006, CheckCost.Contract.Frames.F14.get003, CheckCost.Contract.Frames.F14.get007, CheckCost.Contract.Frames.F14.get004, CheckCost.Contract.Frames.F14.get005, CheckCost.Contract.Frames.F14.get000]; all_goals decide +kernel
def s0001 : Stmt := (.seq (.assign "$shortCircuitLeft7" (.local "$shortCircuitResult4")) (.seq (.assign "$shortCircuitResult8" (.local "$shortCircuitLeft7")) (.ite .skip (.local "$shortCircuitLeft7") .skip (.seq (.seq (.assign "$lhs9" (.local "c@429")) (.seq (.assign "$rhs10" (.lit (.bits .w8 65))) (.assign "$shortCircuitLeft11" (.binary .ge .unsigned (.local "$lhs9") (.local "$rhs10"))))) (.seq (.assign "$shortCircuitResult12" (.local "$shortCircuitLeft11")) (.seq (.ite .skip (.local "$shortCircuitLeft11") (.seq (.assign "$lhs13" (.local "c@429")) (.seq (.assign "$rhs14" (.lit (.bits .w8 70))) (.assign "$shortCircuitResult12" (.binary .le .unsigned (.local "$lhs13") (.local "$rhs14"))))) .skip) (.assign "$shortCircuitResult8" (.local "$shortCircuitResult12"))))))))
theorem checked_s0001 : checkStmt program CheckCost.Contract.Frames.F14.frame 0 s0001 = .ok () := by
  simp only [s0001, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F14.get014, CheckCost.Contract.Frames.F14.get010, CheckCost.Contract.Frames.F14.get011, CheckCost.Contract.Frames.F14.get015, CheckCost.Contract.Frames.F14.get012, CheckCost.Contract.Frames.F14.get008, CheckCost.Contract.Frames.F14.get013, CheckCost.Contract.Frames.F14.get005, CheckCost.Contract.Frames.F14.get009, CheckCost.Contract.Frames.F14.get000]; all_goals decide +kernel
def s0002 : Stmt := (.seq (.assign "$shortCircuitLeft15" (.local "$shortCircuitResult8")) (.assign "$shortCircuitResult16" (.local "$shortCircuitLeft15")))
theorem checked_s0002 : checkStmt program CheckCost.Contract.Frames.F14.frame 0 s0002 = .ok () := by
  simp only [s0002, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F14.get016, CheckCost.Contract.Frames.F14.get017, CheckCost.Contract.Frames.F14.get009]; all_goals decide +kernel
def s0003 : Stmt := (.seq (.ite .skip (.local "$shortCircuitLeft15") .skip (.seq (.seq (.assign "$lhs17" (.local "c@429")) (.seq (.assign "$rhs18" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft19" (.binary .ge .unsigned (.local "$lhs17") (.local "$rhs18"))))) (.seq (.assign "$shortCircuitResult20" (.local "$shortCircuitLeft19")) (.seq (.ite .skip (.local "$shortCircuitLeft19") (.seq (.assign "$lhs21" (.local "c@429")) (.seq (.assign "$rhs22" (.lit (.bits .w8 102))) (.assign "$shortCircuitResult20" (.binary .le .unsigned (.local "$lhs21") (.local "$rhs22"))))) .skip) (.assign "$shortCircuitResult16" (.local "$shortCircuitResult20")))))) (.ret [(.local "$shortCircuitResult16")]))
theorem checked_s0003 : checkStmt program CheckCost.Contract.Frames.F14.frame 0 s0003 = .ok () := by
  simp only [s0003, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F14.get018, CheckCost.Contract.Frames.F14.get022, CheckCost.Contract.Frames.F14.get019, CheckCost.Contract.Frames.F14.get023, CheckCost.Contract.Frames.F14.get016, CheckCost.Contract.Frames.F14.get020, CheckCost.Contract.Frames.F14.get017, CheckCost.Contract.Frames.F14.get021, CheckCost.Contract.Frames.F14.get000]; all_goals decide +kernel
def s0004 : Stmt := (.seq s0002 s0003)
theorem checked_s0004 : checkStmt program CheckCost.Contract.Frames.F14.frame 0 s0004 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F14.frame 0 s0002 s0003 checked_s0002 checked_s0003
def s0005 : Stmt := (.seq s0001 s0004)
theorem checked_s0005 : checkStmt program CheckCost.Contract.Frames.F14.frame 0 s0005 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F14.frame 0 s0001 s0004 checked_s0001 checked_s0004
def s0006 : Stmt := (.seq s0000 s0005)
theorem checked_s0006 : checkStmt program CheckCost.Contract.Frames.F14.frame 0 s0006 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F14.frame 0 s0000 s0005 checked_s0000 checked_s0005
theorem body_eq : fn_941.body = s0006 := by rfl
theorem stmt_ok : checkStmt program CheckCost.Contract.Frames.F14.frame 0 fn_941.body = .ok () := by
  rw [body_eq]; exact checked_s0006
theorem function_ok : oneFunction program fn_941 = .ok () :=
  oneFunction_ok program fn_941 CheckCost.Contract.Frames.F14.frame CheckCost.Contract.Frames.F14.frame_eq CheckCost.Contract.Frames.F14.preflight_ok stmt_ok CheckCost.Contract.Frames.F14.dag_ok
end CheckCost.Contract.Statements.F14
