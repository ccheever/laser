import Lz4Contract.Frames
import Lz4Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open Lz4Contract
namespace Lz4Contract.Statements.F00
def s0000 : Stmt := (.seq (.assign "$initializer0" (.local "finish@4980")) (.assign "end@5014" (.local "$initializer0")))
theorem checked_s0000 : checkStmt program Lz4Contract.Frames.F00.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get002, Lz4Contract.Frames.F00.get003, Lz4Contract.Frames.F00.get001]; all_goals decide +kernel
def s0001 : Stmt := (.seq (.assign "$lhs1" (.local "end@5014")) (.assign "$rhs2" (.local "begin@4967")))
theorem checked_s0001 : checkStmt program Lz4Contract.Frames.F00.frame 0 s0001 = .ok () := by
  simp only [s0001, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get004, Lz4Contract.Frames.F00.get005, Lz4Contract.Frames.F00.get000, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0002 : Stmt := (.seq (.seq (.assign "$lhs3" (.local "end@5014")) (.seq (.assign "$rhs4" (.lit (.bits .w64 1))) (.guard (.safe .sub .unsigned (.local "$lhs3") (.local "$rhs4") (0) (9007199254740991)) ⟨"scan.lsr", 157, 15, []⟩ "E_OVERFLOW"))) (.seq (.assign "$index5" (.binary .sub .unsigned (.local "$lhs3") (.local "$rhs4"))) (.seq (.guard (.binary .lt .unsigned (.local "$index5") (.len "b")) ⟨"scan.lsr", 157, 13, []⟩ "E_INDEX_OUT_OF_RANGE") (.load "$loadField6" "b" (.local "$index5") "value" (.guard ⟨"scan.lsr", 157, 13, []⟩ "E_INDEX_OUT_OF_RANGE")))))
theorem checked_s0002 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0002 = .ok () := by
  simp only [s0002, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get008, Lz4Contract.Frames.F00.get006, Lz4Contract.Frames.F00.get009, Lz4Contract.Frames.F00.get007, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0003 : Stmt := (.assign "$initializer7" (.local "$loadField6"))
theorem checked_s0003 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0003 = .ok () := by
  simp only [s0003, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get010, Lz4Contract.Frames.F00.get009]; all_goals decide +kernel
def s0004 : Stmt := (.assign "c@5140" (.local "$initializer7"))
theorem checked_s0004 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0004 = .ok () := by
  simp only [s0004, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get010, Lz4Contract.Frames.F00.get011]; all_goals decide +kernel
def s0005 : Stmt := (.seq (.assign "$equalityLeft8" (.local "c@5140")) (.assign "$equalityRight9" (.lit (.bits .w8 32))))
theorem checked_s0005 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0005 = .ok () := by
  simp only [s0005, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get012, Lz4Contract.Frames.F00.get013, Lz4Contract.Frames.F00.get011]; all_goals decide +kernel
def s0006 : Stmt := (.seq (.assign "$shortCircuitLeft10" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft8") (.local "$equalityRight9")))) (.seq (.assign "$shortCircuitResult11" (.local "$shortCircuitLeft10")) (.ite .skip (.local "$shortCircuitLeft10") .skip (.seq (.seq (.assign "$lhs12" (.local "c@5140")) (.seq (.assign "$rhs13" (.lit (.bits .w8 9))) (.assign "$shortCircuitLeft14" (.binary .ge .unsigned (.local "$lhs12") (.local "$rhs13"))))) (.seq (.assign "$shortCircuitResult15" (.local "$shortCircuitLeft14")) (.seq (.ite .skip (.local "$shortCircuitLeft14") (.seq (.assign "$lhs16" (.local "c@5140")) (.seq (.assign "$rhs17" (.lit (.bits .w8 13))) (.assign "$shortCircuitResult15" (.binary .le .unsigned (.local "$lhs16") (.local "$rhs17"))))) .skip) (.assign "$shortCircuitResult11" (.local "$shortCircuitResult15"))))))))
theorem checked_s0006 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0006 = .ok () := by
  simp only [s0006, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get012, Lz4Contract.Frames.F00.get013, Lz4Contract.Frames.F00.get016, Lz4Contract.Frames.F00.get020, Lz4Contract.Frames.F00.get017, Lz4Contract.Frames.F00.get021, Lz4Contract.Frames.F00.get014, Lz4Contract.Frames.F00.get018, Lz4Contract.Frames.F00.get015, Lz4Contract.Frames.F00.get019, Lz4Contract.Frames.F00.get011]; all_goals decide +kernel
def s0007 : Stmt := (.seq s0005 s0006)
theorem checked_s0007 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0007 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0005 s0006 checked_s0005 checked_s0006
def s0008 : Stmt := (.seq (.seq (.assign "$compoundPlace18" (.local "end@5014")) (.assign "$assignmentRhs19" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace18") (.local "$assignmentRhs19") (0) (9007199254740991)) ⟨"scan.lsr", 159, 7, []⟩ "E_OVERFLOW") (.seq (.assign "end@5014" (.binary .sub .unsigned (.local "$compoundPlace18") (.local "$assignmentRhs19"))) .continueLoop)))
theorem checked_s0008 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0008 = .ok () := by
  simp only [s0008, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get023, Lz4Contract.Frames.F00.get022, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0009 : Stmt := .skip
theorem checked_s0009 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0009 = .ok () := by
  simp only [s0009, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0010 : Stmt := (.ite s0007 (.local "$shortCircuitResult11") s0008 s0009)
theorem shell_s0010 : checkStmt program Lz4Contract.Frames.F00.frame 1 (.ite .skip (.local "$shortCircuitResult11") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get015]; all_goals decide +kernel
theorem checked_s0010 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0010 = .ok () :=
  ite_ok program Lz4Contract.Frames.F00.frame 1 s0007 (.local "$shortCircuitResult11") s0008 s0009 checked_s0007 checked_s0008 checked_s0009 shell_s0010
def s0011 : Stmt := (.seq s0004 s0010)
theorem checked_s0011 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0011 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0004 s0010 checked_s0004 checked_s0010
def s0012 : Stmt := (.seq s0003 s0011)
theorem checked_s0012 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0012 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0003 s0011 checked_s0003 checked_s0011
def s0013 : Stmt := (.seq (.seq (.assign "$lhs20" (.local "end@5014")) (.assign "$lhs21" (.local "begin@4967"))) (.seq (.assign "$rhs22" (.lit (.bits .w64 2))) (.seq (.guard (.safe .add .unsigned (.local "$lhs21") (.local "$rhs22") (0) (9007199254740991)) ⟨"scan.lsr", 162, 15, []⟩ "E_OVERFLOW") (.assign "$rhs23" (.binary .add .unsigned (.local "$lhs21") (.local "$rhs22"))))))
theorem checked_s0013 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0013 = .ok () := by
  simp only [s0013, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get024, Lz4Contract.Frames.F00.get025, Lz4Contract.Frames.F00.get026, Lz4Contract.Frames.F00.get027, Lz4Contract.Frames.F00.get000, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0014 : Stmt := (.seq (.assign "$shortCircuitLeft24" (.binary .ge .unsigned (.local "$lhs20") (.local "$rhs23"))) (.seq (.assign "$shortCircuitResult25" (.local "$shortCircuitLeft24")) (.ite .skip (.local "$shortCircuitLeft24") (.seq (.seq (.seq (.assign "$lhs26" (.local "end@5014")) (.assign "$rhs27" (.lit (.bits .w64 2)))) (.seq (.guard (.safe .sub .unsigned (.local "$lhs26") (.local "$rhs27") (0) (9007199254740991)) ⟨"scan.lsr", 162, 30, []⟩ "E_OVERFLOW") (.assign "$index28" (.binary .sub .unsigned (.local "$lhs26") (.local "$rhs27"))))) (.seq (.seq (.guard (.binary .lt .unsigned (.local "$index28") (.len "b")) ⟨"scan.lsr", 162, 28, []⟩ "E_INDEX_OUT_OF_RANGE") (.load "$loadField29" "b" (.local "$index28") "value" (.guard ⟨"scan.lsr", 162, 28, []⟩ "E_INDEX_OUT_OF_RANGE"))) (.seq (.assign "$equalityLeft30" (.local "$loadField29")) (.seq (.assign "$equalityRight31" (.lit (.bits .w8 194))) (.assign "$shortCircuitResult25" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft30") (.local "$equalityRight31")))))))) .skip)))
theorem checked_s0014 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0014 = .ok () := by
  simp only [s0014, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get034, Lz4Contract.Frames.F00.get035, Lz4Contract.Frames.F00.get032, Lz4Contract.Frames.F00.get024, Lz4Contract.Frames.F00.get030, Lz4Contract.Frames.F00.get033, Lz4Contract.Frames.F00.get027, Lz4Contract.Frames.F00.get031, Lz4Contract.Frames.F00.get028, Lz4Contract.Frames.F00.get029, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0015 : Stmt := (.seq (.assign "$shortCircuitLeft32" (.local "$shortCircuitResult25")) (.seq (.assign "$shortCircuitResult33" (.local "$shortCircuitLeft32")) (.ite .skip (.local "$shortCircuitLeft32") (.seq (.seq (.assign "$equalityLeft34" (.local "c@5140")) (.seq (.assign "$equalityRight35" (.lit (.bits .w8 133))) (.assign "$shortCircuitLeft36" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft34") (.local "$equalityRight35")))))) (.seq (.assign "$shortCircuitResult37" (.local "$shortCircuitLeft36")) (.seq (.ite .skip (.local "$shortCircuitLeft36") .skip (.seq (.assign "$equalityLeft38" (.local "c@5140")) (.seq (.assign "$equalityRight39" (.lit (.bits .w8 160))) (.assign "$shortCircuitResult37" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft38") (.local "$equalityRight39"))))))) (.assign "$shortCircuitResult33" (.local "$shortCircuitResult37"))))) .skip)))
theorem checked_s0015 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0015 = .ok () := by
  simp only [s0015, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get038, Lz4Contract.Frames.F00.get042, Lz4Contract.Frames.F00.get039, Lz4Contract.Frames.F00.get043, Lz4Contract.Frames.F00.get036, Lz4Contract.Frames.F00.get040, Lz4Contract.Frames.F00.get029, Lz4Contract.Frames.F00.get037, Lz4Contract.Frames.F00.get041, Lz4Contract.Frames.F00.get011]; all_goals decide +kernel
def s0016 : Stmt := (.seq s0014 s0015)
theorem checked_s0016 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0016 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0014 s0015 checked_s0014 checked_s0015
def s0017 : Stmt := (.seq s0013 s0016)
theorem checked_s0017 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0017 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0013 s0016 checked_s0013 checked_s0016
def s0018 : Stmt := (.seq (.seq (.assign "$compoundPlace40" (.local "end@5014")) (.assign "$assignmentRhs41" (.lit (.bits .w64 2)))) (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace40") (.local "$assignmentRhs41") (0) (9007199254740991)) ⟨"scan.lsr", 163, 7, []⟩ "E_OVERFLOW") (.seq (.assign "end@5014" (.binary .sub .unsigned (.local "$compoundPlace40") (.local "$assignmentRhs41"))) .continueLoop)))
theorem checked_s0018 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0018 = .ok () := by
  simp only [s0018, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get045, Lz4Contract.Frames.F00.get044, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0019 : Stmt := .skip
theorem checked_s0019 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0019 = .ok () := by
  simp only [s0019, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0020 : Stmt := (.ite s0017 (.local "$shortCircuitResult33") s0018 s0019)
theorem shell_s0020 : checkStmt program Lz4Contract.Frames.F00.frame 1 (.ite .skip (.local "$shortCircuitResult33") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get037]; all_goals decide +kernel
theorem checked_s0020 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0020 = .ok () :=
  ite_ok program Lz4Contract.Frames.F00.frame 1 s0017 (.local "$shortCircuitResult33") s0018 s0019 checked_s0017 checked_s0018 checked_s0019 shell_s0020
def s0021 : Stmt := (.seq (.seq (.assign "$lhs42" (.local "end@5014")) (.assign "$lhs43" (.local "begin@4967"))) (.seq (.assign "$rhs44" (.lit (.bits .w64 3))) (.seq (.guard (.safe .add .unsigned (.local "$lhs43") (.local "$rhs44") (0) (9007199254740991)) ⟨"scan.lsr", 166, 15, []⟩ "E_OVERFLOW") (.assign "$rhs45" (.binary .add .unsigned (.local "$lhs43") (.local "$rhs44"))))))
theorem checked_s0021 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0021 = .ok () := by
  simp only [s0021, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get046, Lz4Contract.Frames.F00.get047, Lz4Contract.Frames.F00.get048, Lz4Contract.Frames.F00.get049, Lz4Contract.Frames.F00.get000, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0022 : Stmt := (.seq (.seq (.seq (.assign "$lhs46" (.local "end@5014")) (.assign "$rhs47" (.lit (.bits .w64 3)))) (.seq (.guard (.safe .sub .unsigned (.local "$lhs46") (.local "$rhs47") (0) (9007199254740991)) ⟨"scan.lsr", 167, 17, []⟩ "E_OVERFLOW") (.assign "$index48" (.binary .sub .unsigned (.local "$lhs46") (.local "$rhs47"))))) (.seq (.seq (.guard (.binary .lt .unsigned (.local "$index48") (.len "b")) ⟨"scan.lsr", 167, 15, []⟩ "E_INDEX_OUT_OF_RANGE") (.load "$loadField49" "b" (.local "$index48") "value" (.guard ⟨"scan.lsr", 167, 15, []⟩ "E_INDEX_OUT_OF_RANGE"))) (.seq (.assign "$initializer50" (.local "$loadField49")) (.assign "a@5374" (.local "$initializer50")))))
theorem checked_s0022 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0022 = .ok () := by
  simp only [s0022, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get052, Lz4Contract.Frames.F00.get054, Lz4Contract.Frames.F00.get050, Lz4Contract.Frames.F00.get053, Lz4Contract.Frames.F00.get051, Lz4Contract.Frames.F00.get055, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0023 : Stmt := (.seq (.seq (.assign "$lhs51" (.local "end@5014")) (.assign "$rhs52" (.lit (.bits .w64 2)))) (.seq (.guard (.safe .sub .unsigned (.local "$lhs51") (.local "$rhs52") (0) (9007199254740991)) ⟨"scan.lsr", 168, 17, []⟩ "E_OVERFLOW") (.assign "$index53" (.binary .sub .unsigned (.local "$lhs51") (.local "$rhs52")))))
theorem checked_s0023 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0023 = .ok () := by
  simp only [s0023, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get058, Lz4Contract.Frames.F00.get056, Lz4Contract.Frames.F00.get057, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0024 : Stmt := (.seq (.guard (.binary .lt .unsigned (.local "$index53") (.len "b")) ⟨"scan.lsr", 168, 15, []⟩ "E_INDEX_OUT_OF_RANGE") (.load "$loadField54" "b" (.local "$index53") "value" (.guard ⟨"scan.lsr", 168, 15, []⟩ "E_INDEX_OUT_OF_RANGE")))
theorem checked_s0024 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0024 = .ok () := by
  simp only [s0024, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get058, Lz4Contract.Frames.F00.get059]; all_goals decide +kernel
def s0025 : Stmt := (.assign "$initializer55" (.local "$loadField54"))
theorem checked_s0025 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0025 = .ok () := by
  simp only [s0025, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get060, Lz4Contract.Frames.F00.get059]; all_goals decide +kernel
def s0026 : Stmt := (.assign "d@5399" (.local "$initializer55"))
theorem checked_s0026 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0026 = .ok () := by
  simp only [s0026, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get060, Lz4Contract.Frames.F00.get061]; all_goals decide +kernel
def s0027 : Stmt := (.seq (.seq (.assign "$equalityLeft56" (.local "a@5374")) (.assign "$equalityRight57" (.lit (.bits .w8 225)))) (.seq (.assign "$shortCircuitLeft58" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft56") (.local "$equalityRight57")))) (.assign "$shortCircuitResult59" (.local "$shortCircuitLeft58"))))
theorem checked_s0027 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0027 = .ok () := by
  simp only [s0027, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get062, Lz4Contract.Frames.F00.get063, Lz4Contract.Frames.F00.get064, Lz4Contract.Frames.F00.get065, Lz4Contract.Frames.F00.get055]; all_goals decide +kernel
def s0028 : Stmt := (.seq (.seq (.ite .skip (.local "$shortCircuitLeft58") (.seq (.assign "$equalityLeft60" (.local "d@5399")) (.seq (.assign "$equalityRight61" (.lit (.bits .w8 154))) (.assign "$shortCircuitResult59" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft60") (.local "$equalityRight61")))))) .skip) (.assign "$shortCircuitLeft62" (.local "$shortCircuitResult59"))) (.seq (.assign "$shortCircuitResult63" (.local "$shortCircuitLeft62")) (.ite .skip (.local "$shortCircuitLeft62") (.seq (.assign "$equalityLeft64" (.local "c@5140")) (.seq (.assign "$equalityRight65" (.lit (.bits .w8 128))) (.assign "$shortCircuitResult63" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft64") (.local "$equalityRight65")))))) .skip)))
theorem checked_s0028 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0028 = .ok () := by
  simp only [s0028, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get066, Lz4Contract.Frames.F00.get070, Lz4Contract.Frames.F00.get067, Lz4Contract.Frames.F00.get071, Lz4Contract.Frames.F00.get064, Lz4Contract.Frames.F00.get068, Lz4Contract.Frames.F00.get065, Lz4Contract.Frames.F00.get069, Lz4Contract.Frames.F00.get011, Lz4Contract.Frames.F00.get061]; all_goals decide +kernel
def s0029 : Stmt := (.seq s0027 s0028)
theorem checked_s0029 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0029 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0027 s0028 checked_s0027 checked_s0028
def s0030 : Stmt := (.seq (.assign "$shortCircuitLeft66" (.local "$shortCircuitResult63")) (.assign "$shortCircuitResult67" (.local "$shortCircuitLeft66")))
theorem checked_s0030 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0030 = .ok () := by
  simp only [s0030, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get072, Lz4Contract.Frames.F00.get069, Lz4Contract.Frames.F00.get073]; all_goals decide +kernel
def s0031 : Stmt := .skip
theorem checked_s0031 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0031 = .ok () := by
  simp only [s0031, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0032 : Stmt := .skip
theorem checked_s0032 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0032 = .ok () := by
  simp only [s0032, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0033 : Stmt := (.seq (.seq (.assign "$equalityLeft68" (.local "a@5374")) (.assign "$equalityRight69" (.lit (.bits .w8 226)))) (.seq (.assign "$shortCircuitLeft70" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft68") (.local "$equalityRight69")))) (.assign "$shortCircuitResult71" (.local "$shortCircuitLeft70"))))
theorem checked_s0033 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0033 = .ok () := by
  simp only [s0033, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get074, Lz4Contract.Frames.F00.get075, Lz4Contract.Frames.F00.get076, Lz4Contract.Frames.F00.get077, Lz4Contract.Frames.F00.get055]; all_goals decide +kernel
def s0034 : Stmt := (.seq (.ite .skip (.local "$shortCircuitLeft70") (.seq (.assign "$equalityLeft72" (.local "d@5399")) (.seq (.assign "$equalityRight73" (.lit (.bits .w8 128))) (.assign "$shortCircuitResult71" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft72") (.local "$equalityRight73")))))) .skip) (.assign "$shortCircuitLeft74" (.local "$shortCircuitResult71")))
theorem checked_s0034 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0034 = .ok () := by
  simp only [s0034, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get078, Lz4Contract.Frames.F00.get079, Lz4Contract.Frames.F00.get076, Lz4Contract.Frames.F00.get080, Lz4Contract.Frames.F00.get077, Lz4Contract.Frames.F00.get061]; all_goals decide +kernel
def s0035 : Stmt := (.assign "$shortCircuitResult75" (.local "$shortCircuitLeft74"))
theorem checked_s0035 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0035 = .ok () := by
  simp only [s0035, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get080, Lz4Contract.Frames.F00.get081]; all_goals decide +kernel
def s0036 : Stmt := .skip
theorem checked_s0036 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0036 = .ok () := by
  simp only [s0036, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0037 : Stmt := (.seq (.seq (.assign "$lhs76" (.local "c@5140")) (.seq (.assign "$rhs77" (.lit (.bits .w8 128))) (.assign "$shortCircuitLeft78" (.binary .ge .unsigned (.local "$lhs76") (.local "$rhs77"))))) (.seq (.seq (.assign "$shortCircuitResult79" (.local "$shortCircuitLeft78")) (.ite .skip (.local "$shortCircuitLeft78") (.seq (.assign "$lhs80" (.local "c@5140")) (.seq (.assign "$rhs81" (.lit (.bits .w8 138))) (.assign "$shortCircuitResult79" (.binary .le .unsigned (.local "$lhs80") (.local "$rhs81"))))) .skip)) (.seq (.assign "$shortCircuitLeft82" (.local "$shortCircuitResult79")) (.assign "$shortCircuitResult83" (.local "$shortCircuitLeft82")))))
theorem checked_s0037 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0037 = .ok () := by
  simp only [s0037, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get082, Lz4Contract.Frames.F00.get086, Lz4Contract.Frames.F00.get083, Lz4Contract.Frames.F00.get087, Lz4Contract.Frames.F00.get084, Lz4Contract.Frames.F00.get088, Lz4Contract.Frames.F00.get085, Lz4Contract.Frames.F00.get089, Lz4Contract.Frames.F00.get011]; all_goals decide +kernel
def s0038 : Stmt := (.seq (.seq (.ite .skip (.local "$shortCircuitLeft82") .skip (.seq (.assign "$equalityLeft84" (.local "c@5140")) (.seq (.assign "$equalityRight85" (.lit (.bits .w8 168))) (.assign "$shortCircuitResult83" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft84") (.local "$equalityRight85"))))))) (.assign "$shortCircuitLeft86" (.local "$shortCircuitResult83"))) (.seq (.assign "$shortCircuitResult87" (.local "$shortCircuitLeft86")) (.ite .skip (.local "$shortCircuitLeft86") .skip (.seq (.assign "$equalityLeft88" (.local "c@5140")) (.seq (.assign "$equalityRight89" (.lit (.bits .w8 169))) (.assign "$shortCircuitResult87" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft88") (.local "$equalityRight89")))))))))
theorem checked_s0038 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0038 = .ok () := by
  simp only [s0038, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get090, Lz4Contract.Frames.F00.get094, Lz4Contract.Frames.F00.get091, Lz4Contract.Frames.F00.get095, Lz4Contract.Frames.F00.get088, Lz4Contract.Frames.F00.get092, Lz4Contract.Frames.F00.get089, Lz4Contract.Frames.F00.get093, Lz4Contract.Frames.F00.get011]; all_goals decide +kernel
def s0039 : Stmt := (.seq (.seq (.assign "$shortCircuitLeft90" (.local "$shortCircuitResult87")) (.assign "$shortCircuitResult91" (.local "$shortCircuitLeft90"))) (.seq (.ite .skip (.local "$shortCircuitLeft90") .skip (.seq (.assign "$equalityLeft92" (.local "c@5140")) (.seq (.assign "$equalityRight93" (.lit (.bits .w8 175))) (.assign "$shortCircuitResult91" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft92") (.local "$equalityRight93"))))))) (.assign "$shortCircuitResult75" (.local "$shortCircuitResult91"))))
theorem checked_s0039 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0039 = .ok () := by
  simp only [s0039, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get098, Lz4Contract.Frames.F00.get099, Lz4Contract.Frames.F00.get096, Lz4Contract.Frames.F00.get081, Lz4Contract.Frames.F00.get093, Lz4Contract.Frames.F00.get097, Lz4Contract.Frames.F00.get011]; all_goals decide +kernel
def s0040 : Stmt := (.seq s0038 s0039)
theorem checked_s0040 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0040 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0038 s0039 checked_s0038 checked_s0039
def s0041 : Stmt := (.seq s0037 s0040)
theorem checked_s0041 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0041 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0037 s0040 checked_s0037 checked_s0040
def s0042 : Stmt := .skip
theorem checked_s0042 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0042 = .ok () := by
  simp only [s0042, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0043 : Stmt := (.ite s0036 (.local "$shortCircuitLeft74") s0041 s0042)
theorem shell_s0043 : checkStmt program Lz4Contract.Frames.F00.frame 1 (.ite .skip (.local "$shortCircuitLeft74") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get080]; all_goals decide +kernel
theorem checked_s0043 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0043 = .ok () :=
  ite_ok program Lz4Contract.Frames.F00.frame 1 s0036 (.local "$shortCircuitLeft74") s0041 s0042 checked_s0036 checked_s0041 checked_s0042 shell_s0043
def s0044 : Stmt := (.assign "$shortCircuitResult67" (.local "$shortCircuitResult75"))
theorem checked_s0044 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0044 = .ok () := by
  simp only [s0044, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get073, Lz4Contract.Frames.F00.get081]; all_goals decide +kernel
def s0045 : Stmt := (.seq s0043 s0044)
theorem checked_s0045 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0045 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0043 s0044 checked_s0043 checked_s0044
def s0046 : Stmt := (.seq s0035 s0045)
theorem checked_s0046 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0046 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0035 s0045 checked_s0035 checked_s0045
def s0047 : Stmt := (.seq s0034 s0046)
theorem checked_s0047 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0047 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0034 s0046 checked_s0034 checked_s0046
def s0048 : Stmt := (.seq s0033 s0047)
theorem checked_s0048 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0048 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0033 s0047 checked_s0033 checked_s0047
def s0049 : Stmt := (.ite s0031 (.local "$shortCircuitLeft66") s0032 s0048)
theorem shell_s0049 : checkStmt program Lz4Contract.Frames.F00.frame 1 (.ite .skip (.local "$shortCircuitLeft66") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get072]; all_goals decide +kernel
theorem checked_s0049 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0049 = .ok () :=
  ite_ok program Lz4Contract.Frames.F00.frame 1 s0031 (.local "$shortCircuitLeft66") s0032 s0048 checked_s0031 checked_s0032 checked_s0048 shell_s0049
def s0050 : Stmt := (.assign "$shortCircuitLeft94" (.local "$shortCircuitResult67"))
theorem checked_s0050 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0050 = .ok () := by
  simp only [s0050, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get100, Lz4Contract.Frames.F00.get073]; all_goals decide +kernel
def s0051 : Stmt := (.seq s0049 s0050)
theorem checked_s0051 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0051 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0049 s0050 checked_s0049 checked_s0050
def s0052 : Stmt := (.seq s0030 s0051)
theorem checked_s0052 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0052 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0030 s0051 checked_s0030 checked_s0051
def s0053 : Stmt := (.assign "$shortCircuitResult95" (.local "$shortCircuitLeft94"))
theorem checked_s0053 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0053 = .ok () := by
  simp only [s0053, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get100, Lz4Contract.Frames.F00.get101]; all_goals decide +kernel
def s0054 : Stmt := .skip
theorem checked_s0054 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0054 = .ok () := by
  simp only [s0054, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0055 : Stmt := .skip
theorem checked_s0055 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0055 = .ok () := by
  simp only [s0055, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0056 : Stmt := (.seq (.seq (.assign "$equalityLeft96" (.local "a@5374")) (.assign "$equalityRight97" (.lit (.bits .w8 226)))) (.seq (.assign "$shortCircuitLeft98" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft96") (.local "$equalityRight97")))) (.assign "$shortCircuitResult99" (.local "$shortCircuitLeft98"))))
theorem checked_s0056 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0056 = .ok () := by
  simp only [s0056, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get102, Lz4Contract.Frames.F00.get103, Lz4Contract.Frames.F00.get104, Lz4Contract.Frames.F00.get105, Lz4Contract.Frames.F00.get055]; all_goals decide +kernel
def s0057 : Stmt := (.seq (.seq (.ite .skip (.local "$shortCircuitLeft98") (.seq (.assign "$equalityLeft100" (.local "d@5399")) (.seq (.assign "$equalityRight101" (.lit (.bits .w8 129))) (.assign "$shortCircuitResult99" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft100") (.local "$equalityRight101")))))) .skip) (.assign "$shortCircuitLeft102" (.local "$shortCircuitResult99"))) (.seq (.assign "$shortCircuitResult103" (.local "$shortCircuitLeft102")) (.seq (.ite .skip (.local "$shortCircuitLeft102") (.seq (.assign "$equalityLeft104" (.local "c@5140")) (.seq (.assign "$equalityRight105" (.lit (.bits .w8 159))) (.assign "$shortCircuitResult103" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft104") (.local "$equalityRight105")))))) .skip) (.assign "$shortCircuitResult95" (.local "$shortCircuitResult103")))))
theorem checked_s0057 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0057 = .ok () := by
  simp only [s0057, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get106, Lz4Contract.Frames.F00.get110, Lz4Contract.Frames.F00.get107, Lz4Contract.Frames.F00.get111, Lz4Contract.Frames.F00.get108, Lz4Contract.Frames.F00.get104, Lz4Contract.Frames.F00.get109, Lz4Contract.Frames.F00.get101, Lz4Contract.Frames.F00.get105, Lz4Contract.Frames.F00.get011, Lz4Contract.Frames.F00.get061]; all_goals decide +kernel
def s0058 : Stmt := (.seq s0056 s0057)
theorem checked_s0058 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0058 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0056 s0057 checked_s0056 checked_s0057
def s0059 : Stmt := (.ite s0054 (.local "$shortCircuitLeft94") s0055 s0058)
theorem shell_s0059 : checkStmt program Lz4Contract.Frames.F00.frame 1 (.ite .skip (.local "$shortCircuitLeft94") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get100]; all_goals decide +kernel
theorem checked_s0059 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0059 = .ok () :=
  ite_ok program Lz4Contract.Frames.F00.frame 1 s0054 (.local "$shortCircuitLeft94") s0055 s0058 checked_s0054 checked_s0055 checked_s0058 shell_s0059
def s0060 : Stmt := (.seq s0053 s0059)
theorem checked_s0060 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0060 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0053 s0059 checked_s0053 checked_s0059
def s0061 : Stmt := (.assign "$shortCircuitLeft106" (.local "$shortCircuitResult95"))
theorem checked_s0061 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0061 = .ok () := by
  simp only [s0061, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get112, Lz4Contract.Frames.F00.get101]; all_goals decide +kernel
def s0062 : Stmt := (.assign "$shortCircuitResult107" (.local "$shortCircuitLeft106"))
theorem checked_s0062 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0062 = .ok () := by
  simp only [s0062, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get112, Lz4Contract.Frames.F00.get113]; all_goals decide +kernel
def s0063 : Stmt := .skip
theorem checked_s0063 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0063 = .ok () := by
  simp only [s0063, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0064 : Stmt := .skip
theorem checked_s0064 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0064 = .ok () := by
  simp only [s0064, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0065 : Stmt := (.seq (.seq (.assign "$equalityLeft108" (.local "a@5374")) (.assign "$equalityRight109" (.lit (.bits .w8 227)))) (.seq (.assign "$shortCircuitLeft110" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft108") (.local "$equalityRight109")))) (.assign "$shortCircuitResult111" (.local "$shortCircuitLeft110"))))
theorem checked_s0065 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0065 = .ok () := by
  simp only [s0065, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get114, Lz4Contract.Frames.F00.get115, Lz4Contract.Frames.F00.get116, Lz4Contract.Frames.F00.get117, Lz4Contract.Frames.F00.get055]; all_goals decide +kernel
def s0066 : Stmt := (.seq (.seq (.ite .skip (.local "$shortCircuitLeft110") (.seq (.assign "$equalityLeft112" (.local "d@5399")) (.seq (.assign "$equalityRight113" (.lit (.bits .w8 128))) (.assign "$shortCircuitResult111" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft112") (.local "$equalityRight113")))))) .skip) (.assign "$shortCircuitLeft114" (.local "$shortCircuitResult111"))) (.seq (.assign "$shortCircuitResult115" (.local "$shortCircuitLeft114")) (.seq (.ite .skip (.local "$shortCircuitLeft114") (.seq (.assign "$equalityLeft116" (.local "c@5140")) (.seq (.assign "$equalityRight117" (.lit (.bits .w8 128))) (.assign "$shortCircuitResult115" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft116") (.local "$equalityRight117")))))) .skip) (.assign "$shortCircuitResult107" (.local "$shortCircuitResult115")))))
theorem checked_s0066 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0066 = .ok () := by
  simp only [s0066, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get118, Lz4Contract.Frames.F00.get122, Lz4Contract.Frames.F00.get119, Lz4Contract.Frames.F00.get123, Lz4Contract.Frames.F00.get116, Lz4Contract.Frames.F00.get120, Lz4Contract.Frames.F00.get113, Lz4Contract.Frames.F00.get117, Lz4Contract.Frames.F00.get121, Lz4Contract.Frames.F00.get011, Lz4Contract.Frames.F00.get061]; all_goals decide +kernel
def s0067 : Stmt := (.seq s0065 s0066)
theorem checked_s0067 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0067 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0065 s0066 checked_s0065 checked_s0066
def s0068 : Stmt := (.ite s0063 (.local "$shortCircuitLeft106") s0064 s0067)
theorem shell_s0068 : checkStmt program Lz4Contract.Frames.F00.frame 1 (.ite .skip (.local "$shortCircuitLeft106") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get112]; all_goals decide +kernel
theorem checked_s0068 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0068 = .ok () :=
  ite_ok program Lz4Contract.Frames.F00.frame 1 s0063 (.local "$shortCircuitLeft106") s0064 s0067 checked_s0063 checked_s0064 checked_s0067 shell_s0068
def s0069 : Stmt := (.seq s0062 s0068)
theorem checked_s0069 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0069 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0062 s0068 checked_s0062 checked_s0068
def s0070 : Stmt := (.seq s0061 s0069)
theorem checked_s0070 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0070 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0061 s0069 checked_s0061 checked_s0069
def s0071 : Stmt := (.seq s0060 s0070)
theorem checked_s0071 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0071 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0060 s0070 checked_s0060 checked_s0070
def s0072 : Stmt := (.seq s0052 s0071)
theorem checked_s0072 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0072 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0052 s0071 checked_s0052 checked_s0071
def s0073 : Stmt := (.seq s0029 s0072)
theorem checked_s0073 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0073 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0029 s0072 checked_s0029 checked_s0072
def s0074 : Stmt := (.seq (.seq (.assign "$compoundPlace118" (.local "end@5014")) (.assign "$assignmentRhs119" (.lit (.bits .w64 3)))) (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace118") (.local "$assignmentRhs119") (0) (9007199254740991)) ⟨"scan.lsr", 172, 9, []⟩ "E_OVERFLOW") (.seq (.assign "end@5014" (.binary .sub .unsigned (.local "$compoundPlace118") (.local "$assignmentRhs119"))) .continueLoop)))
theorem checked_s0074 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0074 = .ok () := by
  simp only [s0074, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get125, Lz4Contract.Frames.F00.get124, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0075 : Stmt := .skip
theorem checked_s0075 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0075 = .ok () := by
  simp only [s0075, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0076 : Stmt := (.ite s0073 (.local "$shortCircuitResult107") s0074 s0075)
theorem shell_s0076 : checkStmt program Lz4Contract.Frames.F00.frame 1 (.ite .skip (.local "$shortCircuitResult107") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get113]; all_goals decide +kernel
theorem checked_s0076 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0076 = .ok () :=
  ite_ok program Lz4Contract.Frames.F00.frame 1 s0073 (.local "$shortCircuitResult107") s0074 s0075 checked_s0073 checked_s0074 checked_s0075 shell_s0076
def s0077 : Stmt := (.seq s0026 s0076)
theorem checked_s0077 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0077 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0026 s0076 checked_s0026 checked_s0076
def s0078 : Stmt := (.seq s0025 s0077)
theorem checked_s0078 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0078 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0025 s0077 checked_s0025 checked_s0077
def s0079 : Stmt := (.seq s0024 s0078)
theorem checked_s0079 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0079 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0024 s0078 checked_s0024 checked_s0078
def s0080 : Stmt := (.seq s0023 s0079)
theorem checked_s0080 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0080 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0023 s0079 checked_s0023 checked_s0079
def s0081 : Stmt := (.seq s0022 s0080)
theorem checked_s0081 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0081 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0022 s0080 checked_s0022 checked_s0080
def s0082 : Stmt := .skip
theorem checked_s0082 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0082 = .ok () := by
  simp only [s0082, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0083 : Stmt := (.ite s0021 (.binary .ge .unsigned (.local "$lhs42") (.local "$rhs45")) s0081 s0082)
theorem shell_s0083 : checkStmt program Lz4Contract.Frames.F00.frame 1 (.ite .skip (.binary .ge .unsigned (.local "$lhs42") (.local "$rhs45")) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get046, Lz4Contract.Frames.F00.get049]; all_goals decide +kernel
theorem checked_s0083 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0083 = .ok () :=
  ite_ok program Lz4Contract.Frames.F00.frame 1 s0021 (.binary .ge .unsigned (.local "$lhs42") (.local "$rhs45")) s0081 s0082 checked_s0021 checked_s0081 checked_s0082 shell_s0083
def s0084 : Stmt := .breakLoop
theorem checked_s0084 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0084 = .ok () := by
  simp only [s0084, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0085 : Stmt := (.seq s0083 s0084)
theorem checked_s0085 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0085 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0083 s0084 checked_s0083 checked_s0084
def s0086 : Stmt := (.seq s0020 s0085)
theorem checked_s0086 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0086 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0020 s0085 checked_s0020 checked_s0085
def s0087 : Stmt := (.seq s0012 s0086)
theorem checked_s0087 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0087 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0012 s0086 checked_s0012 checked_s0086
def s0088 : Stmt := (.seq s0002 s0087)
theorem checked_s0088 : checkStmt program Lz4Contract.Frames.F00.frame 1 s0088 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 1 s0002 s0087 checked_s0002 checked_s0087
def s0089 : Stmt := (.while s0001 (.binary .gt .unsigned (.local "$lhs1") (.local "$rhs2")) ⟨"while@5029", [⟨(.andThen (.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "begin@4967") (.local "end@5014"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))) (.orElse (.boolNot (.andThen (.binary .le .unsigned (.local "begin@4967") (.local "end@5014")) (.binary .le .unsigned (.local "end@5014") (.local "finish@4980")))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"scan.lsr", 156, 21, []⟩⟩, ⟨(.andThen (.andThen (.binary .le .unsigned (.local "begin@4967") (.local "end@5014")) (.binary .le .unsigned (.local "end@5014") (.local "finish@4980"))) (.binary .le .unsigned (.local "finish@4980") (.len "b"))), ⟨"scan.lsr", 156, 21, []⟩⟩], (.binary .sub .unsigned (.local "end@5014") (.local "begin@4967")), ⟨"scan.lsr", 156, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@5014") (.local "begin@4967") (0) (9007199254740991))), ⟨"scan.lsr", 156, 82, []⟩⟩], [], []⟩ s0088)
theorem shell_s0089 : checkStmt program Lz4Contract.Frames.F00.frame 0 (.while .skip (.binary .gt .unsigned (.local "$lhs1") (.local "$rhs2")) ⟨"while@5029", [⟨(.andThen (.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "begin@4967") (.local "end@5014"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))) (.orElse (.boolNot (.andThen (.binary .le .unsigned (.local "begin@4967") (.local "end@5014")) (.binary .le .unsigned (.local "end@5014") (.local "finish@4980")))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"scan.lsr", 156, 21, []⟩⟩, ⟨(.andThen (.andThen (.binary .le .unsigned (.local "begin@4967") (.local "end@5014")) (.binary .le .unsigned (.local "end@5014") (.local "finish@4980"))) (.binary .le .unsigned (.local "finish@4980") (.len "b"))), ⟨"scan.lsr", 156, 21, []⟩⟩], (.binary .sub .unsigned (.local "end@5014") (.local "begin@4967")), ⟨"scan.lsr", 156, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@5014") (.local "begin@4967") (0) (9007199254740991))), ⟨"scan.lsr", 156, 82, []⟩⟩], [], []⟩ .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get004, Lz4Contract.Frames.F00.get005, Lz4Contract.Frames.F00.get000, Lz4Contract.Frames.F00.get003, Lz4Contract.Frames.F00.get001]; all_goals decide +kernel
theorem checked_s0089 : checkStmt program Lz4Contract.Frames.F00.frame 0 s0089 = .ok () :=
  while_ok program Lz4Contract.Frames.F00.frame 0 s0001 (.binary .gt .unsigned (.local "$lhs1") (.local "$rhs2")) ⟨"while@5029", [⟨(.andThen (.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "begin@4967") (.local "end@5014"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))) (.orElse (.boolNot (.andThen (.binary .le .unsigned (.local "begin@4967") (.local "end@5014")) (.binary .le .unsigned (.local "end@5014") (.local "finish@4980")))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"scan.lsr", 156, 21, []⟩⟩, ⟨(.andThen (.andThen (.binary .le .unsigned (.local "begin@4967") (.local "end@5014")) (.binary .le .unsigned (.local "end@5014") (.local "finish@4980"))) (.binary .le .unsigned (.local "finish@4980") (.len "b"))), ⟨"scan.lsr", 156, 21, []⟩⟩], (.binary .sub .unsigned (.local "end@5014") (.local "begin@4967")), ⟨"scan.lsr", 156, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@5014") (.local "begin@4967") (0) (9007199254740991))), ⟨"scan.lsr", 156, 82, []⟩⟩], [], []⟩ s0088 checked_s0001 checked_s0088 shell_s0089
def s0090 : Stmt := (.ret [(.local "end@5014")])
theorem checked_s0090 : checkStmt program Lz4Contract.Frames.F00.frame 0 s0090 = .ok () := by
  simp only [s0090, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F00.get003]; all_goals decide +kernel
def s0091 : Stmt := (.seq s0089 s0090)
theorem checked_s0091 : checkStmt program Lz4Contract.Frames.F00.frame 0 s0091 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 0 s0089 s0090 checked_s0089 checked_s0090
def s0092 : Stmt := (.seq s0000 s0091)
theorem checked_s0092 : checkStmt program Lz4Contract.Frames.F00.frame 0 s0092 = .ok () :=
  seq_ok program Lz4Contract.Frames.F00.frame 0 s0000 s0091 checked_s0000 checked_s0091
theorem body_eq : fn_950.body = s0092 := by rfl
theorem stmt_ok : checkStmt program Lz4Contract.Frames.F00.frame 0 fn_950.body = .ok () := by
  rw [body_eq]; exact checked_s0092
theorem function_ok : oneFunction program fn_950 = .ok () :=
  oneFunction_ok program fn_950 Lz4Contract.Frames.F00.frame Lz4Contract.Frames.F00.frame_eq Lz4Contract.Frames.F00.preflight_ok stmt_ok Lz4Contract.Frames.F00.dag_ok
end Lz4Contract.Statements.F00
