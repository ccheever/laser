import CheckCost.Contract.Frames
import CheckCost.Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open CheckCost.Contract
namespace CheckCost.Contract.Statements.F08
def s0000 : Stmt := (.seq (.assign "$initializer0" (.local "start@811")) (.assign "i@857" (.local "$initializer0")))
theorem checked_s0000 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get002, CheckCost.Contract.Frames.F08.get003, CheckCost.Contract.Frames.F08.get000]; all_goals decide +kernel
def s0001 : Stmt := (.seq (.assign "$lhs1" (.local "i@857")) (.assign "$rhs2" (.local "limit@824")))
theorem checked_s0001 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0001 = .ok () := by
  simp only [s0001, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get004, CheckCost.Contract.Frames.F08.get005, CheckCost.Contract.Frames.F08.get003, CheckCost.Contract.Frames.F08.get001]; all_goals decide +kernel
def s0002 : Stmt := (.assign "$shortCircuitLeft3" (.binary .lt .unsigned (.local "$lhs1") (.local "$rhs2")))
theorem checked_s0002 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0002 = .ok () := by
  simp only [s0002, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get004, CheckCost.Contract.Frames.F08.get005, CheckCost.Contract.Frames.F08.get006]; all_goals decide +kernel
def s0003 : Stmt := (.assign "$shortCircuitResult4" (.local "$shortCircuitLeft3"))
theorem checked_s0003 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0003 = .ok () := by
  simp only [s0003, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get006, CheckCost.Contract.Frames.F08.get007]; all_goals decide +kernel
def s0004 : Stmt := .skip
theorem checked_s0004 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0004 = .ok () := by
  simp only [s0004, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0005 : Stmt := (.seq (.seq (.assign "$index5" (.local "i@857")) (.seq (.guard (.binary .lt .unsigned (.local "$index5") (.len "b")) ⟨"scan.lsr", 41, 28, []⟩ "E_INDEX_OUT_OF_RANGE") (.load "$loadField6" "b" (.local "$index5") "value" (.guard ⟨"scan.lsr", 41, 28, []⟩ "E_INDEX_OUT_OF_RANGE")))) (.seq (.assign "$eagerPredicateArgument7" (.local "$loadField6")) (.seq (.fact ⟨"eager predicate expansion: b0abd71ed059", (.lit (.bool true)), .source, ⟨"scan.lsr", 25, 4, ["word at ⟨\"scan.lsr\", 41, 23, []⟩"]⟩⟩) (.assign "$eagerPredicateArgument8" (.local "$eagerPredicateArgument7")))))
theorem checked_s0005 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0005 = .ok () := by
  simp only [s0005, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get010, CheckCost.Contract.Frames.F08.get011, CheckCost.Contract.Frames.F08.get008, CheckCost.Contract.Frames.F08.get009, CheckCost.Contract.Frames.F08.get003]; all_goals decide +kernel
def s0006 : Stmt := (.seq (.seq (.fact ⟨"eager predicate expansion: a3fc2b4958a8", (.lit (.bool true)), .source, ⟨"scan.lsr", 5, 4, ["word at ⟨\"scan.lsr\", 41, 23, []⟩", "letter at ⟨\"scan.lsr\", 26, 3, [\"word at ⟨\\\"scan.lsr\\\", 41, 23, []⟩\"]⟩"]⟩⟩) (.seq (.assign "$lhs9" (.local "$eagerPredicateArgument8")) (.assign "$rhs10" (.lit (.bits .w8 65))))) (.seq (.assign "$shortCircuitLeft11" (.binary .ge .unsigned (.local "$lhs9") (.local "$rhs10"))) (.seq (.assign "$shortCircuitResult12" (.local "$shortCircuitLeft11")) (.ite .skip (.local "$shortCircuitLeft11") (.seq (.assign "$lhs13" (.local "$eagerPredicateArgument8")) (.seq (.assign "$rhs14" (.lit (.bits .w8 90))) (.assign "$shortCircuitResult12" (.binary .le .unsigned (.local "$lhs13") (.local "$rhs14"))))) .skip))))
theorem checked_s0006 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0006 = .ok () := by
  simp only [s0006, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get011, CheckCost.Contract.Frames.F08.get016, CheckCost.Contract.Frames.F08.get012, CheckCost.Contract.Frames.F08.get013, CheckCost.Contract.Frames.F08.get017, CheckCost.Contract.Frames.F08.get014, CheckCost.Contract.Frames.F08.get015]; all_goals decide +kernel
def s0007 : Stmt := (.seq s0005 s0006)
theorem checked_s0007 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0007 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0005 s0006 checked_s0005 checked_s0006
def s0008 : Stmt := (.seq (.assign "$shortCircuitLeft15" (.local "$shortCircuitResult12")) (.seq (.assign "$shortCircuitResult16" (.local "$shortCircuitLeft15")) (.ite .skip (.local "$shortCircuitLeft15") .skip (.seq (.seq (.assign "$lhs17" (.local "$eagerPredicateArgument8")) (.seq (.assign "$rhs18" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft19" (.binary .ge .unsigned (.local "$lhs17") (.local "$rhs18"))))) (.seq (.assign "$shortCircuitResult20" (.local "$shortCircuitLeft19")) (.seq (.ite .skip (.local "$shortCircuitLeft19") (.seq (.assign "$lhs21" (.local "$eagerPredicateArgument8")) (.seq (.assign "$rhs22" (.lit (.bits .w8 122))) (.assign "$shortCircuitResult20" (.binary .le .unsigned (.local "$lhs21") (.local "$rhs22"))))) .skip) (.assign "$shortCircuitResult16" (.local "$shortCircuitResult20"))))))))
theorem checked_s0008 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0008 = .ok () := by
  simp only [s0008, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get011, CheckCost.Contract.Frames.F08.get020, CheckCost.Contract.Frames.F08.get024, CheckCost.Contract.Frames.F08.get021, CheckCost.Contract.Frames.F08.get025, CheckCost.Contract.Frames.F08.get018, CheckCost.Contract.Frames.F08.get022, CheckCost.Contract.Frames.F08.get015, CheckCost.Contract.Frames.F08.get019, CheckCost.Contract.Frames.F08.get023]; all_goals decide +kernel
def s0009 : Stmt := (.assign "$shortCircuitLeft23" (.local "$shortCircuitResult16"))
theorem checked_s0009 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0009 = .ok () := by
  simp only [s0009, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get026, CheckCost.Contract.Frames.F08.get019]; all_goals decide +kernel
def s0010 : Stmt := (.assign "$shortCircuitResult24" (.local "$shortCircuitLeft23"))
theorem checked_s0010 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0010 = .ok () := by
  simp only [s0010, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get026, CheckCost.Contract.Frames.F08.get027]; all_goals decide +kernel
def s0011 : Stmt := (.ite .skip (.local "$shortCircuitLeft23") .skip (.seq (.seq (.seq (.assign "$eagerPredicateArgument25" (.local "$eagerPredicateArgument7")) (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["word at ⟨\"scan.lsr\", 41, 23, []⟩", "digit at ⟨\"scan.lsr\", 26, 16, [\"word at ⟨\\\"scan.lsr\\\", 41, 23, []⟩\"]⟩"]⟩⟩)) (.seq (.assign "$lhs26" (.local "$eagerPredicateArgument25")) (.assign "$rhs27" (.lit (.bits .w8 48))))) (.seq (.seq (.assign "$shortCircuitLeft28" (.binary .ge .unsigned (.local "$lhs26") (.local "$rhs27"))) (.assign "$shortCircuitResult29" (.local "$shortCircuitLeft28"))) (.seq (.ite .skip (.local "$shortCircuitLeft28") (.seq (.assign "$lhs30" (.local "$eagerPredicateArgument25")) (.seq (.assign "$rhs31" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult29" (.binary .le .unsigned (.local "$lhs30") (.local "$rhs31"))))) .skip) (.assign "$shortCircuitResult24" (.local "$shortCircuitResult29"))))))
theorem checked_s0011 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0011 = .ok () := by
  simp only [s0011, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get028, CheckCost.Contract.Frames.F08.get010, CheckCost.Contract.Frames.F08.get029, CheckCost.Contract.Frames.F08.get033, CheckCost.Contract.Frames.F08.get030, CheckCost.Contract.Frames.F08.get034, CheckCost.Contract.Frames.F08.get026, CheckCost.Contract.Frames.F08.get031, CheckCost.Contract.Frames.F08.get027, CheckCost.Contract.Frames.F08.get032]; all_goals decide +kernel
def s0012 : Stmt := (.seq s0010 s0011)
theorem checked_s0012 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0012 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0010 s0011 checked_s0010 checked_s0011
def s0013 : Stmt := (.seq s0009 s0012)
theorem checked_s0013 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0013 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0009 s0012 checked_s0009 checked_s0012
def s0014 : Stmt := (.seq s0008 s0013)
theorem checked_s0014 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0014 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0008 s0013 checked_s0008 checked_s0013
def s0015 : Stmt := (.seq (.assign "$shortCircuitLeft32" (.local "$shortCircuitResult24")) (.seq (.assign "$shortCircuitResult33" (.local "$shortCircuitLeft32")) (.ite .skip (.local "$shortCircuitLeft32") .skip (.seq (.assign "$equalityLeft34" (.local "$eagerPredicateArgument7")) (.seq (.assign "$equalityRight35" (.lit (.bits .w8 95))) (.assign "$shortCircuitResult33" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft34") (.local "$equalityRight35")))))))))
theorem checked_s0015 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0015 = .ok () := by
  simp only [s0015, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get010, CheckCost.Contract.Frames.F08.get037, CheckCost.Contract.Frames.F08.get038, CheckCost.Contract.Frames.F08.get035, CheckCost.Contract.Frames.F08.get027, CheckCost.Contract.Frames.F08.get036]; all_goals decide +kernel
def s0016 : Stmt := (.seq (.assign "$shortCircuitLeft36" (.local "$shortCircuitResult33")) (.assign "$shortCircuitResult37" (.local "$shortCircuitLeft36")))
theorem checked_s0016 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0016 = .ok () := by
  simp only [s0016, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get039, CheckCost.Contract.Frames.F08.get036, CheckCost.Contract.Frames.F08.get040]; all_goals decide +kernel
def s0017 : Stmt := .skip
theorem checked_s0017 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0017 = .ok () := by
  simp only [s0017, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0018 : Stmt := .skip
theorem checked_s0018 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0018 = .ok () := by
  simp only [s0018, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0019 : Stmt := (.seq (.seq (.assign "$index38" (.local "i@857")) (.guard (.binary .lt .unsigned (.local "$index38") (.len "b")) ⟨"scan.lsr", 41, 37, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField39" "b" (.local "$index38") "value" (.guard ⟨"scan.lsr", 41, 37, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$equalityLeft40" (.local "$loadField39"))))
theorem checked_s0019 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0019 = .ok () := by
  simp only [s0019, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get043, CheckCost.Contract.Frames.F08.get041, CheckCost.Contract.Frames.F08.get042, CheckCost.Contract.Frames.F08.get003]; all_goals decide +kernel
def s0020 : Stmt := (.seq (.assign "$equalityRight41" (.lit (.bits .w8 45))) (.assign "$shortCircuitLeft42" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft40") (.local "$equalityRight41")))))
theorem checked_s0020 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0020 = .ok () := by
  simp only [s0020, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get043, CheckCost.Contract.Frames.F08.get044, CheckCost.Contract.Frames.F08.get045]; all_goals decide +kernel
def s0021 : Stmt := (.assign "$shortCircuitResult43" (.local "$shortCircuitLeft42"))
theorem checked_s0021 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0021 = .ok () := by
  simp only [s0021, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get045, CheckCost.Contract.Frames.F08.get046]; all_goals decide +kernel
def s0022 : Stmt := .skip
theorem checked_s0022 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0022 = .ok () := by
  simp only [s0022, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0023 : Stmt := (.seq (.seq (.assign "$lhs44" (.local "i@857")) (.assign "$rhs45" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$lhs44") (.local "$rhs45") (0) (9007199254740991)) ⟨"scan.lsr", 41, 64, []⟩ "E_OVERFLOW") (.assign "$callArgument46" (.binary .add .unsigned (.local "$lhs44") (.local "$rhs45")))))
theorem checked_s0023 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0023 = .ok () := by
  simp only [s0023, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get049, CheckCost.Contract.Frames.F08.get047, CheckCost.Contract.Frames.F08.get048, CheckCost.Contract.Frames.F08.get003]; all_goals decide +kernel
def s0024 : Stmt := (.call ["$callResult47"] "at" [(.buffer "b"), (.value (.local "$callArgument46"))] ⟨"scan.lsr", 41, 58, []⟩)
theorem tail_s0024 : callTail CheckCost.Contract.Frames.F08.frame fn_944 CheckCost.Contract.Frames.F02.frame ["$callResult47"] [(.buffer "b"), (.value (.local "$callArgument46"))] = .ok () := by decide +kernel
theorem checked_s0024 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0024 = .ok () :=
  (call_eq program CheckCost.Contract.Frames.F08.frame 0 ["$callResult47"] "at" [(.buffer "b"), (.value (.local "$callArgument46"))] ⟨"scan.lsr", 41, 58, []⟩ fn_944 CheckCost.Contract.Frames.F02.frame CheckCost.Contract.Frames.F02.lookup CheckCost.Contract.Frames.F02.frame_eq).trans tail_s0024
def s0025 : Stmt := (.assign "$eagerPredicateArgument48" (.local "$callResult47"))
theorem checked_s0025 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0025 = .ok () := by
  simp only [s0025, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get050, CheckCost.Contract.Frames.F08.get051]; all_goals decide +kernel
def s0026 : Stmt := (.seq s0024 s0025)
theorem checked_s0026 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0026 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0024 s0025 checked_s0024 checked_s0025
def s0027 : Stmt := (.seq (.fact ⟨"eager predicate expansion: a3fc2b4958a8", (.lit (.bool true)), .source, ⟨"scan.lsr", 5, 4, ["letter at ⟨\"scan.lsr\", 41, 51, []⟩"]⟩⟩) (.assign "$lhs49" (.local "$eagerPredicateArgument48")))
theorem checked_s0027 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0027 = .ok () := by
  simp only [s0027, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get051, CheckCost.Contract.Frames.F08.get052]; all_goals decide +kernel
def s0028 : Stmt := (.seq s0026 s0027)
theorem checked_s0028 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0028 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0026 s0027 checked_s0026 checked_s0027
def s0029 : Stmt := (.seq s0023 s0028)
theorem checked_s0029 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0029 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0023 s0028 checked_s0023 checked_s0028
def s0030 : Stmt := (.seq (.seq (.assign "$rhs50" (.lit (.bits .w8 65))) (.assign "$shortCircuitLeft51" (.binary .ge .unsigned (.local "$lhs49") (.local "$rhs50")))) (.seq (.assign "$shortCircuitResult52" (.local "$shortCircuitLeft51")) (.ite .skip (.local "$shortCircuitLeft51") (.seq (.assign "$lhs53" (.local "$eagerPredicateArgument48")) (.seq (.assign "$rhs54" (.lit (.bits .w8 90))) (.assign "$shortCircuitResult52" (.binary .le .unsigned (.local "$lhs53") (.local "$rhs54"))))) .skip)))
theorem checked_s0030 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0030 = .ok () := by
  simp only [s0030, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get051, CheckCost.Contract.Frames.F08.get052, CheckCost.Contract.Frames.F08.get056, CheckCost.Contract.Frames.F08.get053, CheckCost.Contract.Frames.F08.get057, CheckCost.Contract.Frames.F08.get054, CheckCost.Contract.Frames.F08.get055]; all_goals decide +kernel
def s0031 : Stmt := (.seq (.assign "$shortCircuitLeft55" (.local "$shortCircuitResult52")) (.assign "$shortCircuitResult56" (.local "$shortCircuitLeft55")))
theorem checked_s0031 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0031 = .ok () := by
  simp only [s0031, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get058, CheckCost.Contract.Frames.F08.get055, CheckCost.Contract.Frames.F08.get059]; all_goals decide +kernel
def s0032 : Stmt := (.seq (.ite .skip (.local "$shortCircuitLeft55") .skip (.seq (.seq (.assign "$lhs57" (.local "$eagerPredicateArgument48")) (.seq (.assign "$rhs58" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft59" (.binary .ge .unsigned (.local "$lhs57") (.local "$rhs58"))))) (.seq (.assign "$shortCircuitResult60" (.local "$shortCircuitLeft59")) (.seq (.ite .skip (.local "$shortCircuitLeft59") (.seq (.assign "$lhs61" (.local "$eagerPredicateArgument48")) (.seq (.assign "$rhs62" (.lit (.bits .w8 122))) (.assign "$shortCircuitResult60" (.binary .le .unsigned (.local "$lhs61") (.local "$rhs62"))))) .skip) (.assign "$shortCircuitResult56" (.local "$shortCircuitResult60")))))) (.assign "$shortCircuitResult43" (.local "$shortCircuitResult56")))
theorem checked_s0032 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0032 = .ok () := by
  simp only [s0032, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get051, CheckCost.Contract.Frames.F08.get060, CheckCost.Contract.Frames.F08.get064, CheckCost.Contract.Frames.F08.get061, CheckCost.Contract.Frames.F08.get065, CheckCost.Contract.Frames.F08.get058, CheckCost.Contract.Frames.F08.get062, CheckCost.Contract.Frames.F08.get046, CheckCost.Contract.Frames.F08.get059, CheckCost.Contract.Frames.F08.get063]; all_goals decide +kernel
def s0033 : Stmt := (.seq s0031 s0032)
theorem checked_s0033 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0033 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0031 s0032 checked_s0031 checked_s0032
def s0034 : Stmt := (.seq s0030 s0033)
theorem checked_s0034 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0034 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0030 s0033 checked_s0030 checked_s0033
def s0035 : Stmt := (.seq s0029 s0034)
theorem checked_s0035 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0035 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0029 s0034 checked_s0029 checked_s0034
def s0036 : Stmt := .skip
theorem checked_s0036 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0036 = .ok () := by
  simp only [s0036, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0037 : Stmt := (.ite s0022 (.local "$shortCircuitLeft42") s0035 s0036)
theorem shell_s0037 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 (.ite .skip (.local "$shortCircuitLeft42") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get045]; all_goals decide +kernel
theorem checked_s0037 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0037 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F08.frame 0 s0022 (.local "$shortCircuitLeft42") s0035 s0036 checked_s0022 checked_s0035 checked_s0036 shell_s0037
def s0038 : Stmt := (.assign "$shortCircuitResult37" (.local "$shortCircuitResult43"))
theorem checked_s0038 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0038 = .ok () := by
  simp only [s0038, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get040, CheckCost.Contract.Frames.F08.get046]; all_goals decide +kernel
def s0039 : Stmt := (.seq s0037 s0038)
theorem checked_s0039 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0039 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0037 s0038 checked_s0037 checked_s0038
def s0040 : Stmt := (.seq s0021 s0039)
theorem checked_s0040 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0040 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0021 s0039 checked_s0021 checked_s0039
def s0041 : Stmt := (.seq s0020 s0040)
theorem checked_s0041 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0041 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0020 s0040 checked_s0020 checked_s0040
def s0042 : Stmt := (.seq s0019 s0041)
theorem checked_s0042 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0042 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0019 s0041 checked_s0019 checked_s0041
def s0043 : Stmt := (.ite s0017 (.local "$shortCircuitLeft36") s0018 s0042)
theorem shell_s0043 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 (.ite .skip (.local "$shortCircuitLeft36") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get039]; all_goals decide +kernel
theorem checked_s0043 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0043 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F08.frame 0 s0017 (.local "$shortCircuitLeft36") s0018 s0042 checked_s0017 checked_s0018 checked_s0042 shell_s0043
def s0044 : Stmt := (.assign "$shortCircuitResult4" (.local "$shortCircuitResult37"))
theorem checked_s0044 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0044 = .ok () := by
  simp only [s0044, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get040, CheckCost.Contract.Frames.F08.get007]; all_goals decide +kernel
def s0045 : Stmt := (.seq s0043 s0044)
theorem checked_s0045 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0045 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0043 s0044 checked_s0043 checked_s0044
def s0046 : Stmt := (.seq s0016 s0045)
theorem checked_s0046 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0046 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0016 s0045 checked_s0016 checked_s0045
def s0047 : Stmt := (.seq s0015 s0046)
theorem checked_s0047 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0047 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0015 s0046 checked_s0015 checked_s0046
def s0048 : Stmt := (.seq s0014 s0047)
theorem checked_s0048 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0048 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0014 s0047 checked_s0014 checked_s0047
def s0049 : Stmt := (.seq s0007 s0048)
theorem checked_s0049 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0049 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0007 s0048 checked_s0007 checked_s0048
def s0050 : Stmt := .skip
theorem checked_s0050 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0050 = .ok () := by
  simp only [s0050, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0051 : Stmt := (.ite s0004 (.local "$shortCircuitLeft3") s0049 s0050)
theorem shell_s0051 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 (.ite .skip (.local "$shortCircuitLeft3") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get006]; all_goals decide +kernel
theorem checked_s0051 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0051 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F08.frame 0 s0004 (.local "$shortCircuitLeft3") s0049 s0050 checked_s0004 checked_s0049 checked_s0050 shell_s0051
def s0052 : Stmt := (.seq s0003 s0051)
theorem checked_s0052 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0052 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0003 s0051 checked_s0003 checked_s0051
def s0053 : Stmt := (.seq s0002 s0052)
theorem checked_s0053 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0053 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0002 s0052 checked_s0002 checked_s0052
def s0054 : Stmt := (.seq s0001 s0053)
theorem checked_s0054 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0054 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0001 s0053 checked_s0001 checked_s0053
def s0055 : Stmt := (.seq (.seq (.assign "$compoundPlace63" (.local "i@857")) (.assign "$assignmentRhs64" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace63") (.local "$assignmentRhs64") (0) (9007199254740991)) ⟨"scan.lsr", 42, 5, []⟩ "E_OVERFLOW") (.assign "i@857" (.binary .add .unsigned (.local "$compoundPlace63") (.local "$assignmentRhs64")))))
theorem checked_s0055 : checkStmt program CheckCost.Contract.Frames.F08.frame 1 s0055 = .ok () := by
  simp only [s0055, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get067, CheckCost.Contract.Frames.F08.get066, CheckCost.Contract.Frames.F08.get003]; all_goals decide +kernel
def s0056 : Stmt := (.while s0054 (.local "$shortCircuitResult4") ⟨"while@869", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@857") (.local "limit@824"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"scan.lsr", 41, 73, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@857") (.local "limit@824")) (.binary .le .unsigned (.local "limit@824") (.len "b"))), ⟨"scan.lsr", 41, 73, []⟩⟩], (.binary .sub .unsigned (.local "limit@824") (.local "i@857")), ⟨"scan.lsr", 41, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "limit@824") (.local "i@857") (0) (9007199254740991))), ⟨"scan.lsr", 41, 114, []⟩⟩], [], []⟩ s0055)
theorem shell_s0056 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 (.while .skip (.local "$shortCircuitResult4") ⟨"while@869", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@857") (.local "limit@824"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"scan.lsr", 41, 73, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@857") (.local "limit@824")) (.binary .le .unsigned (.local "limit@824") (.len "b"))), ⟨"scan.lsr", 41, 73, []⟩⟩], (.binary .sub .unsigned (.local "limit@824") (.local "i@857")), ⟨"scan.lsr", 41, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "limit@824") (.local "i@857") (0) (9007199254740991))), ⟨"scan.lsr", 41, 114, []⟩⟩], [], []⟩ .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get007, CheckCost.Contract.Frames.F08.get003, CheckCost.Contract.Frames.F08.get001]; all_goals decide +kernel
theorem checked_s0056 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0056 = .ok () :=
  while_ok program CheckCost.Contract.Frames.F08.frame 0 s0054 (.local "$shortCircuitResult4") ⟨"while@869", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@857") (.local "limit@824"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"scan.lsr", 41, 73, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@857") (.local "limit@824")) (.binary .le .unsigned (.local "limit@824") (.len "b"))), ⟨"scan.lsr", 41, 73, []⟩⟩], (.binary .sub .unsigned (.local "limit@824") (.local "i@857")), ⟨"scan.lsr", 41, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "limit@824") (.local "i@857") (0) (9007199254740991))), ⟨"scan.lsr", 41, 114, []⟩⟩], [], []⟩ s0055 checked_s0054 checked_s0055 shell_s0056
def s0057 : Stmt := (.ret [(.local "i@857")])
theorem checked_s0057 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0057 = .ok () := by
  simp only [s0057, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F08.get003]; all_goals decide +kernel
def s0058 : Stmt := (.seq s0056 s0057)
theorem checked_s0058 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0058 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0056 s0057 checked_s0056 checked_s0057
def s0059 : Stmt := (.seq s0000 s0058)
theorem checked_s0059 : checkStmt program CheckCost.Contract.Frames.F08.frame 0 s0059 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F08.frame 0 s0000 s0058 checked_s0000 checked_s0058
theorem body_eq : fn_945.body = s0059 := by rfl
theorem stmt_ok : checkStmt program CheckCost.Contract.Frames.F08.frame 0 fn_945.body = .ok () := by
  rw [body_eq]; exact checked_s0059
theorem function_ok : oneFunction program fn_945 = .ok () :=
  oneFunction_ok program fn_945 CheckCost.Contract.Frames.F08.frame CheckCost.Contract.Frames.F08.frame_eq CheckCost.Contract.Frames.F08.preflight_ok stmt_ok CheckCost.Contract.Frames.F08.dag_ok
end CheckCost.Contract.Statements.F08
