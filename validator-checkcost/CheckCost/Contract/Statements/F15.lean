import CheckCost.Contract.Frames
import CheckCost.Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open CheckCost.Contract
namespace CheckCost.Contract.Statements.F15
def s0000 : Stmt := (.seq (.assign "$equalityLeft0" (.local "next@5741")) (.assign "$equalityRight1" (.lit (.bits .w8 61))))
theorem checked_s0000 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get002, CheckCost.Contract.Frames.F15.get003, CheckCost.Contract.Frames.F15.get001]; all_goals decide +kernel
def s0001 : Stmt := (.seq (.ite (.seq (.assign "$equalityLeft2" (.local "c@5734")) (.assign "$equalityRight3" (.lit (.bits .w8 61)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft2") (.local "$equalityRight3"))) (.ret [(.lit (.bits .w32 16))]) .skip) (.ite (.seq (.assign "$equalityLeft4" (.local "c@5734")) (.assign "$equalityRight5" (.lit (.bits .w8 33)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft4") (.local "$equalityRight5"))) (.ret [(.lit (.bits .w32 17))]) .skip))
theorem checked_s0001 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0001 = .ok () := by
  simp only [s0001, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get004, CheckCost.Contract.Frames.F15.get006, CheckCost.Contract.Frames.F15.get005, CheckCost.Contract.Frames.F15.get007, CheckCost.Contract.Frames.F15.get000]; all_goals decide +kernel
def s0002 : Stmt := (.seq (.ite (.seq (.assign "$equalityLeft6" (.local "c@5734")) (.assign "$equalityRight7" (.lit (.bits .w8 60)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft6") (.local "$equalityRight7"))) (.ret [(.lit (.bits .w32 18))]) .skip) (.ite (.seq (.assign "$equalityLeft8" (.local "c@5734")) (.assign "$equalityRight9" (.lit (.bits .w8 62)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft8") (.local "$equalityRight9"))) (.ret [(.lit (.bits .w32 19))]) .skip))
theorem checked_s0002 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0002 = .ok () := by
  simp only [s0002, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get008, CheckCost.Contract.Frames.F15.get010, CheckCost.Contract.Frames.F15.get009, CheckCost.Contract.Frames.F15.get011, CheckCost.Contract.Frames.F15.get000]; all_goals decide +kernel
def s0003 : Stmt := (.seq s0001 s0002)
theorem checked_s0003 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0003 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F15.frame 0 s0001 s0002 checked_s0001 checked_s0002
def s0004 : Stmt := .skip
theorem checked_s0004 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0004 = .ok () := by
  simp only [s0004, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0005 : Stmt := (.ite s0000 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft0") (.local "$equalityRight1"))) s0003 s0004)
theorem shell_s0005 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft0") (.local "$equalityRight1"))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get002, CheckCost.Contract.Frames.F15.get003]; all_goals decide +kernel
theorem checked_s0005 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0005 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0000 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft0") (.local "$equalityRight1"))) s0003 s0004 checked_s0000 checked_s0003 checked_s0004 shell_s0005
def s0006 : Stmt := (.ite (.seq (.seq (.assign "$equalityLeft10" (.local "c@5734")) (.assign "$equalityRight11" (.lit (.bits .w8 38)))) (.seq (.assign "$shortCircuitLeft12" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft10") (.local "$equalityRight11")))) (.seq (.assign "$shortCircuitResult13" (.local "$shortCircuitLeft12")) (.ite .skip (.local "$shortCircuitLeft12") (.seq (.assign "$equalityLeft14" (.local "next@5741")) (.seq (.assign "$equalityRight15" (.lit (.bits .w8 38))) (.assign "$shortCircuitResult13" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft14") (.local "$equalityRight15")))))) .skip)))) (.local "$shortCircuitResult13") (.ret [(.lit (.bits .w32 20))]) .skip)
theorem checked_s0006 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0006 = .ok () := by
  simp only [s0006, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get012, CheckCost.Contract.Frames.F15.get016, CheckCost.Contract.Frames.F15.get013, CheckCost.Contract.Frames.F15.get017, CheckCost.Contract.Frames.F15.get014, CheckCost.Contract.Frames.F15.get015, CheckCost.Contract.Frames.F15.get000, CheckCost.Contract.Frames.F15.get001]; all_goals decide +kernel
def s0007 : Stmt := (.ite (.seq (.seq (.assign "$equalityLeft16" (.local "c@5734")) (.assign "$equalityRight17" (.lit (.bits .w8 124)))) (.seq (.assign "$shortCircuitLeft18" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft16") (.local "$equalityRight17")))) (.seq (.assign "$shortCircuitResult19" (.local "$shortCircuitLeft18")) (.ite .skip (.local "$shortCircuitLeft18") (.seq (.assign "$equalityLeft20" (.local "next@5741")) (.seq (.assign "$equalityRight21" (.lit (.bits .w8 124))) (.assign "$shortCircuitResult19" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft20") (.local "$equalityRight21")))))) .skip)))) (.local "$shortCircuitResult19") (.ret [(.lit (.bits .w32 21))]) .skip)
theorem checked_s0007 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0007 = .ok () := by
  simp only [s0007, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get018, CheckCost.Contract.Frames.F15.get022, CheckCost.Contract.Frames.F15.get019, CheckCost.Contract.Frames.F15.get023, CheckCost.Contract.Frames.F15.get020, CheckCost.Contract.Frames.F15.get021, CheckCost.Contract.Frames.F15.get000, CheckCost.Contract.Frames.F15.get001]; all_goals decide +kernel
def s0008 : Stmt := (.seq s0006 s0007)
theorem checked_s0008 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0008 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F15.frame 0 s0006 s0007 checked_s0006 checked_s0007
def s0009 : Stmt := (.seq s0005 s0008)
theorem checked_s0009 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0009 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F15.frame 0 s0005 s0008 checked_s0005 checked_s0008
def s0010 : Stmt := (.seq (.ite (.seq (.seq (.assign "$equalityLeft22" (.local "c@5734")) (.assign "$equalityRight23" (.lit (.bits .w8 61)))) (.seq (.assign "$shortCircuitLeft24" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft22") (.local "$equalityRight23")))) (.seq (.assign "$shortCircuitResult25" (.local "$shortCircuitLeft24")) (.ite .skip (.local "$shortCircuitLeft24") (.seq (.assign "$equalityLeft26" (.local "next@5741")) (.seq (.assign "$equalityRight27" (.lit (.bits .w8 62))) (.assign "$shortCircuitResult25" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft26") (.local "$equalityRight27")))))) .skip)))) (.local "$shortCircuitResult25") (.ret [(.lit (.bits .w32 22))]) .skip) (.assign "$matchScrutinee28" (.local "c@5734")))
theorem checked_s0010 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0010 = .ok () := by
  simp only [s0010, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get024, CheckCost.Contract.Frames.F15.get028, CheckCost.Contract.Frames.F15.get025, CheckCost.Contract.Frames.F15.get029, CheckCost.Contract.Frames.F15.get030, CheckCost.Contract.Frames.F15.get026, CheckCost.Contract.Frames.F15.get027, CheckCost.Contract.Frames.F15.get000, CheckCost.Contract.Frames.F15.get001]; all_goals decide +kernel
def s0011 : Stmt := .skip
theorem checked_s0011 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0011 = .ok () := by
  simp only [s0011, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0012 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 23)))
theorem checked_s0012 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0012 = .ok () := by
  simp only [s0012, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0013 : Stmt := .skip
theorem checked_s0013 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0013 = .ok () := by
  simp only [s0013, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0014 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 24)))
theorem checked_s0014 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0014 = .ok () := by
  simp only [s0014, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0015 : Stmt := .skip
theorem checked_s0015 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0015 = .ok () := by
  simp only [s0015, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0016 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 25)))
theorem checked_s0016 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0016 = .ok () := by
  simp only [s0016, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0017 : Stmt := .skip
theorem checked_s0017 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0017 = .ok () := by
  simp only [s0017, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0018 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 26)))
theorem checked_s0018 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0018 = .ok () := by
  simp only [s0018, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0019 : Stmt := .skip
theorem checked_s0019 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0019 = .ok () := by
  simp only [s0019, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0020 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 27)))
theorem checked_s0020 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0020 = .ok () := by
  simp only [s0020, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0021 : Stmt := .skip
theorem checked_s0021 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0021 = .ok () := by
  simp only [s0021, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0022 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 28)))
theorem checked_s0022 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0022 = .ok () := by
  simp only [s0022, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0023 : Stmt := .skip
theorem checked_s0023 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0023 = .ok () := by
  simp only [s0023, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0024 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 29)))
theorem checked_s0024 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0024 = .ok () := by
  simp only [s0024, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0025 : Stmt := .skip
theorem checked_s0025 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0025 = .ok () := by
  simp only [s0025, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0026 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 30)))
theorem checked_s0026 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0026 = .ok () := by
  simp only [s0026, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0027 : Stmt := .skip
theorem checked_s0027 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0027 = .ok () := by
  simp only [s0027, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0028 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 31)))
theorem checked_s0028 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0028 = .ok () := by
  simp only [s0028, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0029 : Stmt := .skip
theorem checked_s0029 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0029 = .ok () := by
  simp only [s0029, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0030 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 32)))
theorem checked_s0030 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0030 = .ok () := by
  simp only [s0030, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0031 : Stmt := .skip
theorem checked_s0031 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0031 = .ok () := by
  simp only [s0031, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0032 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 33)))
theorem checked_s0032 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0032 = .ok () := by
  simp only [s0032, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0033 : Stmt := .skip
theorem checked_s0033 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0033 = .ok () := by
  simp only [s0033, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0034 : Stmt := (.assign "$matchResult29" (.lit (.bits .w32 34)))
theorem checked_s0034 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0034 = .ok () := by
  simp only [s0034, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0035 : Stmt := (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 45))) (.assign "$matchResult29" (.lit (.bits .w32 35))) (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 42))) (.assign "$matchResult29" (.lit (.bits .w32 36))) (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 47))) (.assign "$matchResult29" (.lit (.bits .w32 37))) (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 37))) (.assign "$matchResult29" (.lit (.bits .w32 38))) (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 60))) (.assign "$matchResult29" (.lit (.bits .w32 39))) (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 62))) (.assign "$matchResult29" (.lit (.bits .w32 40))) (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 33))) (.assign "$matchResult29" (.lit (.bits .w32 41))) (.ite .skip (.lit (.bool true)) (.assign "$matchResult29" (.lit (.bits .w32 0))) .skip))))))))
theorem checked_s0035 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0035 = .ok () := by
  simp only [s0035, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
def s0036 : Stmt := (.ite s0033 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 43))) s0034 s0035)
theorem shell_s0036 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 43))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0036 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0036 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0033 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 43))) s0034 s0035 checked_s0033 checked_s0034 checked_s0035 shell_s0036
def s0037 : Stmt := (.ite s0031 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 61))) s0032 s0036)
theorem shell_s0037 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 61))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0037 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0037 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0031 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 61))) s0032 s0036 checked_s0031 checked_s0032 checked_s0036 shell_s0037
def s0038 : Stmt := (.ite s0029 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 46))) s0030 s0037)
theorem shell_s0038 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 46))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0038 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0038 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0029 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 46))) s0030 s0037 checked_s0029 checked_s0030 checked_s0037 shell_s0038
def s0039 : Stmt := (.ite s0027 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 63))) s0028 s0038)
theorem shell_s0039 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 63))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0039 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0039 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0027 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 63))) s0028 s0038 checked_s0027 checked_s0028 checked_s0038 shell_s0039
def s0040 : Stmt := (.ite s0025 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 58))) s0026 s0039)
theorem shell_s0040 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 58))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0040 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0040 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0025 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 58))) s0026 s0039 checked_s0025 checked_s0026 checked_s0039 shell_s0040
def s0041 : Stmt := (.ite s0023 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 44))) s0024 s0040)
theorem shell_s0041 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 44))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0041 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0041 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0023 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 44))) s0024 s0040 checked_s0023 checked_s0024 checked_s0040 shell_s0041
def s0042 : Stmt := (.ite s0021 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 93))) s0022 s0041)
theorem shell_s0042 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 93))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0042 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0042 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0021 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 93))) s0022 s0041 checked_s0021 checked_s0022 checked_s0041 shell_s0042
def s0043 : Stmt := (.ite s0019 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 91))) s0020 s0042)
theorem shell_s0043 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 91))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0043 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0043 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0019 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 91))) s0020 s0042 checked_s0019 checked_s0020 checked_s0042 shell_s0043
def s0044 : Stmt := (.ite s0017 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 125))) s0018 s0043)
theorem shell_s0044 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 125))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0044 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0044 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0017 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 125))) s0018 s0043 checked_s0017 checked_s0018 checked_s0043 shell_s0044
def s0045 : Stmt := (.ite s0015 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 123))) s0016 s0044)
theorem shell_s0045 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 123))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0045 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0045 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0015 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 123))) s0016 s0044 checked_s0015 checked_s0016 checked_s0044 shell_s0045
def s0046 : Stmt := (.ite s0013 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 41))) s0014 s0045)
theorem shell_s0046 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 41))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0046 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0046 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0013 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 41))) s0014 s0045 checked_s0013 checked_s0014 checked_s0045 shell_s0046
def s0047 : Stmt := (.ite s0011 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 40))) s0012 s0046)
theorem shell_s0047 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 (.ite .skip (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 40))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get030]; all_goals decide +kernel
theorem checked_s0047 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0047 = .ok () :=
  ite_ok program CheckCost.Contract.Frames.F15.frame 0 s0011 (.binary .eq .unsigned (.local "$matchScrutinee28") (.lit (.bits .w8 40))) s0012 s0046 checked_s0011 checked_s0012 checked_s0046 shell_s0047
def s0048 : Stmt := (.ret [(.local "$matchResult29")])
theorem checked_s0048 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0048 = .ok () := by
  simp only [s0048, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F15.get031]; all_goals decide +kernel
def s0049 : Stmt := (.seq s0047 s0048)
theorem checked_s0049 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0049 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F15.frame 0 s0047 s0048 checked_s0047 checked_s0048
def s0050 : Stmt := (.seq s0010 s0049)
theorem checked_s0050 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0050 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F15.frame 0 s0010 s0049 checked_s0010 checked_s0049
def s0051 : Stmt := (.seq s0009 s0050)
theorem checked_s0051 : checkStmt program CheckCost.Contract.Frames.F15.frame 0 s0051 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F15.frame 0 s0009 s0050 checked_s0009 checked_s0050
theorem body_eq : fn_951.body = s0051 := by rfl
theorem stmt_ok : checkStmt program CheckCost.Contract.Frames.F15.frame 0 fn_951.body = .ok () := by
  rw [body_eq]; exact checked_s0051
theorem function_ok : oneFunction program fn_951 = .ok () :=
  oneFunction_ok program fn_951 CheckCost.Contract.Frames.F15.frame CheckCost.Contract.Frames.F15.frame_eq CheckCost.Contract.Frames.F15.preflight_ok stmt_ok CheckCost.Contract.Frames.F15.dag_ok
end CheckCost.Contract.Statements.F15
