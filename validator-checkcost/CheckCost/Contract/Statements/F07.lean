import CheckCost.Contract.Frames
import CheckCost.Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open CheckCost.Contract
namespace CheckCost.Contract.Statements.F07
def s0000 : Stmt := (.seq (.seq (.seq (.assign "$eagerPredicateArgument0" (.local "c@606")) (.fact ⟨"eager predicate expansion: a3fc2b4958a8", (.lit (.bool true)), .source, ⟨"scan.lsr", 5, 4, ["letter at ⟨\"scan.lsr\", 26, 3, []⟩"]⟩⟩)) (.seq (.assign "$lhs1" (.local "$eagerPredicateArgument0")) (.assign "$rhs2" (.lit (.bits .w8 65))))) (.seq (.seq (.assign "$shortCircuitLeft3" (.binary .ge .unsigned (.local "$lhs1") (.local "$rhs2"))) (.assign "$shortCircuitResult4" (.local "$shortCircuitLeft3"))) (.seq (.ite .skip (.local "$shortCircuitLeft3") (.seq (.assign "$lhs5" (.local "$eagerPredicateArgument0")) (.seq (.assign "$rhs6" (.lit (.bits .w8 90))) (.assign "$shortCircuitResult4" (.binary .le .unsigned (.local "$lhs5") (.local "$rhs6"))))) .skip) (.assign "$shortCircuitLeft7" (.local "$shortCircuitResult4")))))
theorem checked_s0000 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F07.get001, CheckCost.Contract.Frames.F07.get002, CheckCost.Contract.Frames.F07.get006, CheckCost.Contract.Frames.F07.get003, CheckCost.Contract.Frames.F07.get007, CheckCost.Contract.Frames.F07.get004, CheckCost.Contract.Frames.F07.get008, CheckCost.Contract.Frames.F07.get005, CheckCost.Contract.Frames.F07.get000]; all_goals decide +kernel
def s0001 : Stmt := (.seq (.assign "$shortCircuitResult8" (.local "$shortCircuitLeft7")) (.ite .skip (.local "$shortCircuitLeft7") .skip (.seq (.seq (.assign "$lhs9" (.local "$eagerPredicateArgument0")) (.seq (.assign "$rhs10" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft11" (.binary .ge .unsigned (.local "$lhs9") (.local "$rhs10"))))) (.seq (.assign "$shortCircuitResult12" (.local "$shortCircuitLeft11")) (.seq (.ite .skip (.local "$shortCircuitLeft11") (.seq (.assign "$lhs13" (.local "$eagerPredicateArgument0")) (.seq (.assign "$rhs14" (.lit (.bits .w8 122))) (.assign "$shortCircuitResult12" (.binary .le .unsigned (.local "$lhs13") (.local "$rhs14"))))) .skip) (.assign "$shortCircuitResult8" (.local "$shortCircuitResult12")))))))
theorem checked_s0001 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0001 = .ok () := by
  simp only [s0001, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F07.get001, CheckCost.Contract.Frames.F07.get014, CheckCost.Contract.Frames.F07.get010, CheckCost.Contract.Frames.F07.get011, CheckCost.Contract.Frames.F07.get015, CheckCost.Contract.Frames.F07.get012, CheckCost.Contract.Frames.F07.get008, CheckCost.Contract.Frames.F07.get013, CheckCost.Contract.Frames.F07.get009]; all_goals decide +kernel
def s0002 : Stmt := (.seq (.assign "$shortCircuitLeft15" (.local "$shortCircuitResult8")) (.assign "$shortCircuitResult16" (.local "$shortCircuitLeft15")))
theorem checked_s0002 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0002 = .ok () := by
  simp only [s0002, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F07.get016, CheckCost.Contract.Frames.F07.get017, CheckCost.Contract.Frames.F07.get009]; all_goals decide +kernel
def s0003 : Stmt := (.seq s0001 s0002)
theorem checked_s0003 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0003 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F07.frame 0 s0001 s0002 checked_s0001 checked_s0002
def s0004 : Stmt := (.ite .skip (.local "$shortCircuitLeft15") .skip (.seq (.seq (.seq (.assign "$eagerPredicateArgument17" (.local "c@606")) (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["digit at ⟨\"scan.lsr\", 26, 16, []⟩"]⟩⟩)) (.seq (.assign "$lhs18" (.local "$eagerPredicateArgument17")) (.assign "$rhs19" (.lit (.bits .w8 48))))) (.seq (.seq (.assign "$shortCircuitLeft20" (.binary .ge .unsigned (.local "$lhs18") (.local "$rhs19"))) (.assign "$shortCircuitResult21" (.local "$shortCircuitLeft20"))) (.seq (.ite .skip (.local "$shortCircuitLeft20") (.seq (.assign "$lhs22" (.local "$eagerPredicateArgument17")) (.seq (.assign "$rhs23" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult21" (.binary .le .unsigned (.local "$lhs22") (.local "$rhs23"))))) .skip) (.assign "$shortCircuitResult16" (.local "$shortCircuitResult21"))))))
theorem checked_s0004 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0004 = .ok () := by
  simp only [s0004, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F07.get018, CheckCost.Contract.Frames.F07.get019, CheckCost.Contract.Frames.F07.get023, CheckCost.Contract.Frames.F07.get020, CheckCost.Contract.Frames.F07.get024, CheckCost.Contract.Frames.F07.get016, CheckCost.Contract.Frames.F07.get021, CheckCost.Contract.Frames.F07.get017, CheckCost.Contract.Frames.F07.get022, CheckCost.Contract.Frames.F07.get000]; all_goals decide +kernel
def s0005 : Stmt := (.assign "$shortCircuitLeft24" (.local "$shortCircuitResult16"))
theorem checked_s0005 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0005 = .ok () := by
  simp only [s0005, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F07.get025, CheckCost.Contract.Frames.F07.get017]; all_goals decide +kernel
def s0006 : Stmt := (.seq s0004 s0005)
theorem checked_s0006 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0006 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F07.frame 0 s0004 s0005 checked_s0004 checked_s0005
def s0007 : Stmt := (.seq (.assign "$shortCircuitResult25" (.local "$shortCircuitLeft24")) (.seq (.ite .skip (.local "$shortCircuitLeft24") .skip (.seq (.assign "$equalityLeft26" (.local "c@606")) (.seq (.assign "$equalityRight27" (.lit (.bits .w8 95))) (.assign "$shortCircuitResult25" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft26") (.local "$equalityRight27"))))))) (.ret [(.local "$shortCircuitResult25")])))
theorem checked_s0007 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0007 = .ok () := by
  simp only [s0007, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F07.get027, CheckCost.Contract.Frames.F07.get028, CheckCost.Contract.Frames.F07.get025, CheckCost.Contract.Frames.F07.get026, CheckCost.Contract.Frames.F07.get000]; all_goals decide +kernel
def s0008 : Stmt := (.seq s0006 s0007)
theorem checked_s0008 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0008 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F07.frame 0 s0006 s0007 checked_s0006 checked_s0007
def s0009 : Stmt := (.seq s0003 s0008)
theorem checked_s0009 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0009 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F07.frame 0 s0003 s0008 checked_s0003 checked_s0008
def s0010 : Stmt := (.seq s0000 s0009)
theorem checked_s0010 : checkStmt program CheckCost.Contract.Frames.F07.frame 0 s0010 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F07.frame 0 s0000 s0009 checked_s0000 checked_s0009
theorem body_eq : fn_943.body = s0010 := by rfl
theorem stmt_ok : checkStmt program CheckCost.Contract.Frames.F07.frame 0 fn_943.body = .ok () := by
  rw [body_eq]; exact checked_s0010
theorem function_ok : oneFunction program fn_943 = .ok () :=
  oneFunction_ok program fn_943 CheckCost.Contract.Frames.F07.frame CheckCost.Contract.Frames.F07.frame_eq CheckCost.Contract.Frames.F07.preflight_ok stmt_ok CheckCost.Contract.Frames.F07.dag_ok
end CheckCost.Contract.Statements.F07
