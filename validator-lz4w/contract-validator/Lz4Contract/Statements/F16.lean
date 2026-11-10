import Lz4Contract.Frames
import Lz4Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open Lz4Contract
namespace Lz4Contract.Statements.F16
def s0000 : Stmt := (.seq (.assign "$initializer0" (.local "start@1300")) (.assign "i@1393" (.local "$initializer0")))
theorem checked_s0000 : checkStmt program Lz4Contract.Frames.F16.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get011, Lz4Contract.Frames.F16.get012, Lz4Contract.Frames.F16.get001]; all_goals decide +kernel
def s0001 : Stmt := (.seq (.assign "$lhs1" (.local "i@1393")) (.assign "$rhs2" (.local "end@1289")))
theorem checked_s0001 : checkStmt program Lz4Contract.Frames.F16.frame 0 s0001 = .ok () := by
  simp only [s0001, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get013, Lz4Contract.Frames.F16.get014, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0002 : Stmt := (.seq (.seq (.assign "$index3" (.local "i@1393")) (.guard (.binary .lt .unsigned (.local "$index3") (.len "b")) ⟨"lexer.lsr", 63, 13, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField4" "b" (.local "$index3") "value" (.guard ⟨"lexer.lsr", 63, 13, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.assign "$initializer5" (.local "$loadField4")) (.assign "c@1484" (.local "$initializer5")))))
theorem checked_s0002 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0002 = .ok () := by
  simp only [s0002, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get015, Lz4Contract.Frames.F16.get017, Lz4Contract.Frames.F16.get016, Lz4Contract.Frames.F16.get018, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0003 : Stmt := (.seq (.seq (.assign "$eagerPredicateArgument6" (.local "c@1484")) (.seq (.fact ⟨"eager predicate expansion: 30d5dc1557a6", (.lit (.bool true)), .source, ⟨"scan.lsr", 20, 4, ["space at ⟨\"lexer.lsr\", 64, 8, []⟩"]⟩⟩) (.assign "$equalityLeft7" (.local "$eagerPredicateArgument6")))) (.seq (.seq (.assign "$equalityRight8" (.lit (.bits .w8 32))) (.assign "$shortCircuitLeft9" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft7") (.local "$equalityRight8"))))) (.seq (.assign "$shortCircuitResult10" (.local "$shortCircuitLeft9")) (.ite .skip (.local "$shortCircuitLeft9") .skip (.seq (.assign "$equalityLeft11" (.local "$eagerPredicateArgument6")) (.seq (.assign "$equalityRight12" (.lit (.bits .w8 9))) (.assign "$shortCircuitResult10" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft11") (.local "$equalityRight12"))))))))))
theorem checked_s0003 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0003 = .ok () := by
  simp only [s0003, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get019, Lz4Contract.Frames.F16.get024, Lz4Contract.Frames.F16.get020, Lz4Contract.Frames.F16.get025, Lz4Contract.Frames.F16.get021, Lz4Contract.Frames.F16.get022, Lz4Contract.Frames.F16.get023, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0004 : Stmt := (.seq (.seq (.assign "$compoundPlace13" (.local "i@1393")) (.assign "$assignmentRhs14" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace13") (.local "$assignmentRhs14") (0) (9007199254740991)) ⟨"lexer.lsr", 65, 7, []⟩ "E_OVERFLOW") (.seq (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace13") (.local "$assignmentRhs14"))) .continueLoop)))
theorem checked_s0004 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0004 = .ok () := by
  simp only [s0004, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get027, Lz4Contract.Frames.F16.get026, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0005 : Stmt := .skip
theorem checked_s0005 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0005 = .ok () := by
  simp only [s0005, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0006 : Stmt := (.ite s0003 (.local "$shortCircuitResult10") s0004 s0005)
theorem shell_s0006 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult10") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get023]; all_goals decide +kernel
theorem checked_s0006 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0006 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0003 (.local "$shortCircuitResult10") s0004 s0005 checked_s0003 checked_s0004 checked_s0005 shell_s0006
def s0007 : Stmt := (.seq (.assign "$equalityLeft15" (.local "c@1484")) (.assign "$equalityRight16" (.lit (.bits .w8 47))))
theorem checked_s0007 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0007 = .ok () := by
  simp only [s0007, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get028, Lz4Contract.Frames.F16.get029, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0008 : Stmt := (.assign "$shortCircuitLeft17" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft15") (.local "$equalityRight16"))))
theorem checked_s0008 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0008 = .ok () := by
  simp only [s0008, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get028, Lz4Contract.Frames.F16.get029, Lz4Contract.Frames.F16.get030]; all_goals decide +kernel
def s0009 : Stmt := (.assign "$shortCircuitResult18" (.local "$shortCircuitLeft17"))
theorem checked_s0009 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0009 = .ok () := by
  simp only [s0009, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get030, Lz4Contract.Frames.F16.get031]; all_goals decide +kernel
def s0010 : Stmt := .skip
theorem checked_s0010 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0010 = .ok () := by
  simp only [s0010, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0011 : Stmt := (.seq (.seq (.assign "$lhs19" (.local "i@1393")) (.assign "$rhs20" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$lhs19") (.local "$rhs20") (0) (9007199254740991)) ⟨"lexer.lsr", 68, 25, []⟩ "E_OVERFLOW") (.assign "$callArgument21" (.binary .add .unsigned (.local "$lhs19") (.local "$rhs20")))))
theorem checked_s0011 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0011 = .ok () := by
  simp only [s0011, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get034, Lz4Contract.Frames.F16.get032, Lz4Contract.Frames.F16.get033, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0012 : Stmt := (.call ["$callResult22"] "at" [(.buffer "b"), (.value (.local "$callArgument21"))] ⟨"lexer.lsr", 68, 19, []⟩)
theorem tail_s0012 : callTail Lz4Contract.Frames.F16.frame fn_944 Lz4Contract.Frames.F02.frame ["$callResult22"] [(.buffer "b"), (.value (.local "$callArgument21"))] = .ok () := by decide +kernel
theorem checked_s0012 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0012 = .ok () :=
  (call_eq program Lz4Contract.Frames.F16.frame 1 ["$callResult22"] "at" [(.buffer "b"), (.value (.local "$callArgument21"))] ⟨"lexer.lsr", 68, 19, []⟩ fn_944 Lz4Contract.Frames.F02.frame Lz4Contract.Frames.F02.lookup Lz4Contract.Frames.F02.frame_eq).trans tail_s0012
def s0013 : Stmt := (.assign "$equalityLeft23" (.local "$callResult22"))
theorem checked_s0013 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0013 = .ok () := by
  simp only [s0013, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get035, Lz4Contract.Frames.F16.get036]; all_goals decide +kernel
def s0014 : Stmt := (.seq s0012 s0013)
theorem checked_s0014 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0014 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0012 s0013 checked_s0012 checked_s0013
def s0015 : Stmt := (.seq (.assign "$equalityRight24" (.lit (.bits .w8 47))) (.assign "$shortCircuitResult18" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft23") (.local "$equalityRight24")))))
theorem checked_s0015 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0015 = .ok () := by
  simp only [s0015, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get036, Lz4Contract.Frames.F16.get037, Lz4Contract.Frames.F16.get031]; all_goals decide +kernel
def s0016 : Stmt := (.seq s0014 s0015)
theorem checked_s0016 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0016 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0014 s0015 checked_s0014 checked_s0015
def s0017 : Stmt := (.seq s0011 s0016)
theorem checked_s0017 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0017 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0011 s0016 checked_s0011 checked_s0016
def s0018 : Stmt := .skip
theorem checked_s0018 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0018 = .ok () := by
  simp only [s0018, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0019 : Stmt := (.ite s0010 (.local "$shortCircuitLeft17") s0017 s0018)
theorem shell_s0019 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft17") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get030]; all_goals decide +kernel
theorem checked_s0019 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0019 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0010 (.local "$shortCircuitLeft17") s0017 s0018 checked_s0010 checked_s0017 checked_s0018 shell_s0019
def s0020 : Stmt := (.seq s0009 s0019)
theorem checked_s0020 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0020 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0009 s0019 checked_s0009 checked_s0019
def s0021 : Stmt := (.seq s0008 s0020)
theorem checked_s0021 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0021 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0008 s0020 checked_s0008 checked_s0020
def s0022 : Stmt := (.seq s0007 s0021)
theorem checked_s0022 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0022 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0007 s0021 checked_s0007 checked_s0021
def s0023 : Stmt := .breakLoop
theorem checked_s0023 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0023 = .ok () := by
  simp only [s0023, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0024 : Stmt := .skip
theorem checked_s0024 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0024 = .ok () := by
  simp only [s0024, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0025 : Stmt := (.ite s0022 (.local "$shortCircuitResult18") s0023 s0024)
theorem shell_s0025 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult18") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get031]; all_goals decide +kernel
theorem checked_s0025 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0025 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0022 (.local "$shortCircuitResult18") s0023 s0024 checked_s0022 checked_s0023 checked_s0024 shell_s0025
def s0026 : Stmt := (.assign "$initializer25" (.local "i@1393"))
theorem checked_s0026 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0026 = .ok () := by
  simp only [s0026, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get038, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0027 : Stmt := (.seq s0025 s0026)
theorem checked_s0027 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0027 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0025 s0026 checked_s0025 checked_s0026
def s0028 : Stmt := (.seq s0006 s0027)
theorem checked_s0028 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0028 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0006 s0027 checked_s0006 checked_s0027
def s0029 : Stmt := (.seq (.assign "begin@1610" (.local "$initializer25")) (.seq (.assign "$lhs26" (.local "begin@1610")) (.assign "$rhs27" (.local "s@1319.base"))))
theorem checked_s0029 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0029 = .ok () := by
  simp only [s0029, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get038, Lz4Contract.Frames.F16.get040, Lz4Contract.Frames.F16.get041, Lz4Contract.Frames.F16.get039, Lz4Contract.Frames.F16.get006]; all_goals decide +kernel
def s0030 : Stmt := (.seq s0028 s0029)
theorem checked_s0030 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0030 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0028 s0029 checked_s0028 checked_s0029
def s0031 : Stmt := (.seq s0002 s0030)
theorem checked_s0031 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0031 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0002 s0030 checked_s0002 checked_s0030
def s0032 : Stmt := (.seq (.seq (.guard (.safe .sub .unsigned (.local "$lhs26") (.local "$rhs27") (0) (9007199254740991)) ⟨"lexer.lsr", 72, 28, []⟩ "E_OVERFLOW") (.seq (.assign "$lhs28" (.binary .sub .unsigned (.local "$lhs26") (.local "$rhs27"))) (.assign "$rhs29" (.lit (.bits .w64 1))))) (.seq (.guard (.safe .add .unsigned (.local "$lhs28") (.local "$rhs29") (0) (9007199254740991)) ⟨"lexer.lsr", 72, 28, []⟩ "E_OVERFLOW") (.seq (.assign "$conversionArg30" (.binary .add .unsigned (.local "$lhs28") (.local "$rhs29"))) (.assign "$optionPayload31" (.lit (.bits .w32 0))))))
theorem checked_s0032 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0032 = .ok () := by
  simp only [s0032, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get044, Lz4Contract.Frames.F16.get040, Lz4Contract.Frames.F16.get042, Lz4Contract.Frames.F16.get045, Lz4Contract.Frames.F16.get041, Lz4Contract.Frames.F16.get043]; all_goals decide +kernel
def s0033 : Stmt := (.seq (.seq (.ite .skip (.inRange .unsigned (.local "$conversionArg30") (0) (4294967295)) (.assign "$optionPayload31" (.cast .w32 .unsigned (.local "$conversionArg30"))) .skip) (.seq (.assign "$receiver32" (.inRange .unsigned (.local "$conversionArg30") (0) (4294967295))) (.assign "$receiver33" (.local "$optionPayload31")))) (.seq (.guard (.local "$receiver32") ⟨"lexer.lsr", 72, 15, []⟩ "E_UNWRAP_NONE") (.seq (.assign "$assignmentRhs34" (.local "$receiver33")) (.assign "bad_col@1360" (.local "$assignmentRhs34")))))
theorem checked_s0033 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0033 = .ok () := by
  simp only [s0033, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get048, Lz4Contract.Frames.F16.get044, Lz4Contract.Frames.F16.get045, Lz4Contract.Frames.F16.get046, Lz4Contract.Frames.F16.get047, Lz4Contract.Frames.F16.get010]; all_goals decide +kernel
def s0034 : Stmt := (.seq s0032 s0033)
theorem checked_s0034 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0034 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0032 s0033 checked_s0032 checked_s0033
def s0035 : Stmt := (.seq s0031 s0034)
theorem checked_s0035 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0035 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0031 s0034 checked_s0031 checked_s0034
def s0036 : Stmt := (.seq (.assign "$equalityLeft36" (.local "c@1484")) (.assign "$equalityRight37" (.lit (.bits .w8 45))))
theorem checked_s0036 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0036 = .ok () := by
  simp only [s0036, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get050, Lz4Contract.Frames.F16.get051, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0037 : Stmt := (.seq (.assign "$callArgument38" (.local "i@1393")) (.assign "$callArgument39" (.local "end@1289")))
theorem checked_s0037 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0037 = .ok () := by
  simp only [s0037, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get052, Lz4Contract.Frames.F16.get053, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0038 : Stmt := (.call ["$callResult40"] "vendor_end" [(.buffer "b"), (.value (.local "$callArgument38")), (.value (.local "$callArgument39"))] ⟨"lexer.lsr", 74, 7, []⟩)
theorem tail_s0038 : callTail Lz4Contract.Frames.F16.frame fn_949 Lz4Contract.Frames.F09.frame ["$callResult40"] [(.buffer "b"), (.value (.local "$callArgument38")), (.value (.local "$callArgument39"))] = .ok () := by decide +kernel
theorem checked_s0038 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0038 = .ok () :=
  (call_eq program Lz4Contract.Frames.F16.frame 1 ["$callResult40"] "vendor_end" [(.buffer "b"), (.value (.local "$callArgument38")), (.value (.local "$callArgument39"))] ⟨"lexer.lsr", 74, 7, []⟩ fn_949 Lz4Contract.Frames.F09.frame Lz4Contract.Frames.F09.lookup Lz4Contract.Frames.F09.frame_eq).trans tail_s0038
def s0039 : Stmt := (.assign "$ifResult35" (.local "$callResult40"))
theorem checked_s0039 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0039 = .ok () := by
  simp only [s0039, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get054, Lz4Contract.Frames.F16.get049]; all_goals decide +kernel
def s0040 : Stmt := (.seq s0038 s0039)
theorem checked_s0040 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0040 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0038 s0039 checked_s0038 checked_s0039
def s0041 : Stmt := (.seq s0037 s0040)
theorem checked_s0041 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0041 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0037 s0040 checked_s0037 checked_s0040
def s0042 : Stmt := (.assign "$ifResult35" (.local "i@1393"))
theorem checked_s0042 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0042 = .ok () := by
  simp only [s0042, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get049, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0043 : Stmt := (.ite s0036 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft36") (.local "$equalityRight37"))) s0041 s0042)
theorem shell_s0043 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft36") (.local "$equalityRight37"))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get050, Lz4Contract.Frames.F16.get051]; all_goals decide +kernel
theorem checked_s0043 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0043 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0036 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft36") (.local "$equalityRight37"))) s0041 s0042 checked_s0036 checked_s0041 checked_s0042 shell_s0043
def s0044 : Stmt := (.assign "$initializer41" (.local "$ifResult35"))
theorem checked_s0044 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0044 = .ok () := by
  simp only [s0044, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get049, Lz4Contract.Frames.F16.get055]; all_goals decide +kernel
def s0045 : Stmt := (.seq s0043 s0044)
theorem checked_s0045 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0045 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0043 s0044 checked_s0043 checked_s0044
def s0046 : Stmt := (.seq (.assign "vendor@1684" (.local "$initializer41")) (.seq (.assign "$initializer42" (.lit (.bits .w32 0))) (.assign "kind@1773" (.local "$initializer42"))))
theorem checked_s0046 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0046 = .ok () := by
  simp only [s0046, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get055, Lz4Contract.Frames.F16.get057, Lz4Contract.Frames.F16.get058, Lz4Contract.Frames.F16.get056]; all_goals decide +kernel
def s0047 : Stmt := (.seq s0045 s0046)
theorem checked_s0047 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0047 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0045 s0046 checked_s0045 checked_s0046
def s0048 : Stmt := (.seq (.seq (.seq (.assign "$eagerPredicateArgument43" (.local "c@1484")) (.fact ⟨"eager predicate expansion: a3fc2b4958a8", (.lit (.bool true)), .source, ⟨"scan.lsr", 5, 4, ["letter at ⟨\"lexer.lsr\", 79, 8, []⟩"]⟩⟩)) (.seq (.assign "$lhs44" (.local "$eagerPredicateArgument43")) (.assign "$rhs45" (.lit (.bits .w8 65))))) (.seq (.seq (.assign "$shortCircuitLeft46" (.binary .ge .unsigned (.local "$lhs44") (.local "$rhs45"))) (.assign "$shortCircuitResult47" (.local "$shortCircuitLeft46"))) (.seq (.ite .skip (.local "$shortCircuitLeft46") (.seq (.assign "$lhs48" (.local "$eagerPredicateArgument43")) (.seq (.assign "$rhs49" (.lit (.bits .w8 90))) (.assign "$shortCircuitResult47" (.binary .le .unsigned (.local "$lhs48") (.local "$rhs49"))))) .skip) (.assign "$shortCircuitLeft50" (.local "$shortCircuitResult47")))))
theorem checked_s0048 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0048 = .ok () := by
  simp only [s0048, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get059, Lz4Contract.Frames.F16.get060, Lz4Contract.Frames.F16.get064, Lz4Contract.Frames.F16.get061, Lz4Contract.Frames.F16.get065, Lz4Contract.Frames.F16.get062, Lz4Contract.Frames.F16.get066, Lz4Contract.Frames.F16.get063, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0049 : Stmt := (.seq (.assign "$shortCircuitResult51" (.local "$shortCircuitLeft50")) (.ite .skip (.local "$shortCircuitLeft50") .skip (.seq (.seq (.assign "$lhs52" (.local "$eagerPredicateArgument43")) (.seq (.assign "$rhs53" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft54" (.binary .ge .unsigned (.local "$lhs52") (.local "$rhs53"))))) (.seq (.assign "$shortCircuitResult55" (.local "$shortCircuitLeft54")) (.seq (.ite .skip (.local "$shortCircuitLeft54") (.seq (.assign "$lhs56" (.local "$eagerPredicateArgument43")) (.seq (.assign "$rhs57" (.lit (.bits .w8 122))) (.assign "$shortCircuitResult55" (.binary .le .unsigned (.local "$lhs56") (.local "$rhs57"))))) .skip) (.assign "$shortCircuitResult51" (.local "$shortCircuitResult55")))))))
theorem checked_s0049 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0049 = .ok () := by
  simp only [s0049, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get059, Lz4Contract.Frames.F16.get068, Lz4Contract.Frames.F16.get072, Lz4Contract.Frames.F16.get069, Lz4Contract.Frames.F16.get073, Lz4Contract.Frames.F16.get066, Lz4Contract.Frames.F16.get070, Lz4Contract.Frames.F16.get067, Lz4Contract.Frames.F16.get071]; all_goals decide +kernel
def s0050 : Stmt := (.seq (.assign "$shortCircuitLeft58" (.local "$shortCircuitResult51")) (.assign "$shortCircuitResult59" (.local "$shortCircuitLeft58")))
theorem checked_s0050 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0050 = .ok () := by
  simp only [s0050, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get074, Lz4Contract.Frames.F16.get067, Lz4Contract.Frames.F16.get075]; all_goals decide +kernel
def s0051 : Stmt := (.seq s0049 s0050)
theorem checked_s0051 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0051 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0049 s0050 checked_s0049 checked_s0050
def s0052 : Stmt := (.seq (.seq (.ite .skip (.local "$shortCircuitLeft58") .skip (.seq (.assign "$equalityLeft60" (.local "c@1484")) (.seq (.assign "$equalityRight61" (.lit (.bits .w8 95))) (.assign "$shortCircuitResult59" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft60") (.local "$equalityRight61"))))))) (.assign "$shortCircuitLeft62" (.local "$shortCircuitResult59"))) (.seq (.assign "$shortCircuitResult63" (.local "$shortCircuitLeft62")) (.ite .skip (.local "$shortCircuitLeft62") .skip (.seq (.assign "$lhs64" (.local "vendor@1684")) (.seq (.assign "$rhs65" (.local "i@1393")) (.assign "$shortCircuitResult63" (.binary .gt .unsigned (.local "$lhs64") (.local "$rhs65"))))))))
theorem checked_s0052 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0052 = .ok () := by
  simp only [s0052, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get076, Lz4Contract.Frames.F16.get077, Lz4Contract.Frames.F16.get080, Lz4Contract.Frames.F16.get081, Lz4Contract.Frames.F16.get074, Lz4Contract.Frames.F16.get078, Lz4Contract.Frames.F16.get075, Lz4Contract.Frames.F16.get079, Lz4Contract.Frames.F16.get018, Lz4Contract.Frames.F16.get012, Lz4Contract.Frames.F16.get056]; all_goals decide +kernel
def s0053 : Stmt := (.seq s0051 s0052)
theorem checked_s0053 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0053 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0051 s0052 checked_s0051 checked_s0052
def s0054 : Stmt := (.seq s0048 s0053)
theorem checked_s0054 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0054 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0048 s0053 checked_s0048 checked_s0053
def s0055 : Stmt := (.seq (.assign "$lhs67" (.local "vendor@1684")) (.assign "$rhs68" (.local "i@1393")))
theorem checked_s0055 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0055 = .ok () := by
  simp only [s0055, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get083, Lz4Contract.Frames.F16.get084, Lz4Contract.Frames.F16.get012, Lz4Contract.Frames.F16.get056]; all_goals decide +kernel
def s0056 : Stmt := (.assign "$ifResult66" (.local "vendor@1684"))
theorem checked_s0056 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0056 = .ok () := by
  simp only [s0056, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get082, Lz4Contract.Frames.F16.get056]; all_goals decide +kernel
def s0057 : Stmt := (.seq (.assign "$callArgument69" (.local "i@1393")) (.assign "$callArgument70" (.local "end@1289")))
theorem checked_s0057 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0057 = .ok () := by
  simp only [s0057, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get085, Lz4Contract.Frames.F16.get086, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0058 : Stmt := (.call ["$callResult71"] "ident_end" [(.buffer "b"), (.value (.local "$callArgument69")), (.value (.local "$callArgument70"))] ⟨"lexer.lsr", 83, 9, []⟩)
theorem tail_s0058 : callTail Lz4Contract.Frames.F16.frame fn_945 Lz4Contract.Frames.F08.frame ["$callResult71"] [(.buffer "b"), (.value (.local "$callArgument69")), (.value (.local "$callArgument70"))] = .ok () := by decide +kernel
theorem checked_s0058 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0058 = .ok () :=
  (call_eq program Lz4Contract.Frames.F16.frame 1 ["$callResult71"] "ident_end" [(.buffer "b"), (.value (.local "$callArgument69")), (.value (.local "$callArgument70"))] ⟨"lexer.lsr", 83, 9, []⟩ fn_945 Lz4Contract.Frames.F08.frame Lz4Contract.Frames.F08.lookup Lz4Contract.Frames.F08.frame_eq).trans tail_s0058
def s0059 : Stmt := (.assign "$ifResult66" (.local "$callResult71"))
theorem checked_s0059 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0059 = .ok () := by
  simp only [s0059, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get087, Lz4Contract.Frames.F16.get082]; all_goals decide +kernel
def s0060 : Stmt := (.seq s0058 s0059)
theorem checked_s0060 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0060 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0058 s0059 checked_s0058 checked_s0059
def s0061 : Stmt := (.seq s0057 s0060)
theorem checked_s0061 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0061 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0057 s0060 checked_s0057 checked_s0060
def s0062 : Stmt := (.ite s0055 (.binary .gt .unsigned (.local "$lhs67") (.local "$rhs68")) s0056 s0061)
theorem shell_s0062 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.binary .gt .unsigned (.local "$lhs67") (.local "$rhs68")) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get083, Lz4Contract.Frames.F16.get084]; all_goals decide +kernel
theorem checked_s0062 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0062 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0055 (.binary .gt .unsigned (.local "$lhs67") (.local "$rhs68")) s0056 s0061 checked_s0055 checked_s0056 checked_s0061 shell_s0062
def s0063 : Stmt := (.assign "$assignmentRhs72" (.local "$ifResult66"))
theorem checked_s0063 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0063 = .ok () := by
  simp only [s0063, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get088, Lz4Contract.Frames.F16.get082]; all_goals decide +kernel
def s0064 : Stmt := (.seq s0062 s0063)
theorem checked_s0064 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0064 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0062 s0063 checked_s0062 checked_s0063
def s0065 : Stmt := (.seq (.assign "i@1393" (.local "$assignmentRhs72")) (.seq (.assign "$assignmentRhs73" (.lit (.bits .w32 1))) (.assign "kind@1773" (.local "$assignmentRhs73"))))
theorem checked_s0065 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0065 = .ok () := by
  simp only [s0065, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get088, Lz4Contract.Frames.F16.get089, Lz4Contract.Frames.F16.get012, Lz4Contract.Frames.F16.get058]; all_goals decide +kernel
def s0066 : Stmt := (.seq s0064 s0065)
theorem checked_s0066 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0066 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0064 s0065 checked_s0064 checked_s0065
def s0067 : Stmt := (.seq (.seq (.assign "$eagerPredicateArgument74" (.local "c@1484")) (.seq (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["digit at ⟨\"lexer.lsr\", 86, 15, []⟩"]⟩⟩) (.assign "$lhs75" (.local "$eagerPredicateArgument74")))) (.seq (.seq (.assign "$rhs76" (.lit (.bits .w8 48))) (.assign "$shortCircuitLeft77" (.binary .ge .unsigned (.local "$lhs75") (.local "$rhs76")))) (.seq (.assign "$shortCircuitResult78" (.local "$shortCircuitLeft77")) (.ite .skip (.local "$shortCircuitLeft77") (.seq (.assign "$lhs79" (.local "$eagerPredicateArgument74")) (.seq (.assign "$rhs80" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult78" (.binary .le .unsigned (.local "$lhs79") (.local "$rhs80"))))) .skip))))
theorem checked_s0067 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0067 = .ok () := by
  simp only [s0067, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get090, Lz4Contract.Frames.F16.get091, Lz4Contract.Frames.F16.get095, Lz4Contract.Frames.F16.get092, Lz4Contract.Frames.F16.get096, Lz4Contract.Frames.F16.get093, Lz4Contract.Frames.F16.get094, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0068 : Stmt := (.seq (.assign "$lhs81" (.local "i@1393")) (.assign "$rhs82" (.local "end@1289")))
theorem checked_s0068 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0068 = .ok () := by
  simp only [s0068, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get097, Lz4Contract.Frames.F16.get098, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0069 : Stmt := (.assign "$shortCircuitLeft83" (.binary .lt .unsigned (.local "$lhs81") (.local "$rhs82")))
theorem checked_s0069 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0069 = .ok () := by
  simp only [s0069, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get097, Lz4Contract.Frames.F16.get098, Lz4Contract.Frames.F16.get099]; all_goals decide +kernel
def s0070 : Stmt := (.assign "$shortCircuitResult84" (.local "$shortCircuitLeft83"))
theorem checked_s0070 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0070 = .ok () := by
  simp only [s0070, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get099, Lz4Contract.Frames.F16.get100]; all_goals decide +kernel
def s0071 : Stmt := .skip
theorem checked_s0071 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0071 = .ok () := by
  simp only [s0071, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0072 : Stmt := (.seq (.seq (.assign "$index85" (.local "i@1393")) (.guard (.binary .lt .unsigned (.local "$index85") (.len "b")) ⟨"lexer.lsr", 87, 30, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField86" "b" (.local "$index85") "value" (.guard ⟨"lexer.lsr", 87, 30, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.assign "$eagerPredicateArgument87" (.local "$loadField86")) (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["digit at ⟨\"lexer.lsr\", 87, 24, []⟩"]⟩⟩))))
theorem checked_s0072 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0072 = .ok () := by
  simp only [s0072, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get103, Lz4Contract.Frames.F16.get101, Lz4Contract.Frames.F16.get102, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0073 : Stmt := (.seq (.seq (.assign "$lhs88" (.local "$eagerPredicateArgument87")) (.seq (.assign "$rhs89" (.lit (.bits .w8 48))) (.assign "$shortCircuitLeft90" (.binary .ge .unsigned (.local "$lhs88") (.local "$rhs89"))))) (.seq (.assign "$shortCircuitResult91" (.local "$shortCircuitLeft90")) (.seq (.ite .skip (.local "$shortCircuitLeft90") (.seq (.assign "$lhs92" (.local "$eagerPredicateArgument87")) (.seq (.assign "$rhs93" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult91" (.binary .le .unsigned (.local "$lhs92") (.local "$rhs93"))))) .skip) (.assign "$shortCircuitResult84" (.local "$shortCircuitResult91")))))
theorem checked_s0073 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0073 = .ok () := by
  simp only [s0073, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get103, Lz4Contract.Frames.F16.get104, Lz4Contract.Frames.F16.get108, Lz4Contract.Frames.F16.get105, Lz4Contract.Frames.F16.get109, Lz4Contract.Frames.F16.get106, Lz4Contract.Frames.F16.get100, Lz4Contract.Frames.F16.get107]; all_goals decide +kernel
def s0074 : Stmt := (.seq s0072 s0073)
theorem checked_s0074 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0074 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0072 s0073 checked_s0072 checked_s0073
def s0075 : Stmt := .skip
theorem checked_s0075 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0075 = .ok () := by
  simp only [s0075, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0076 : Stmt := (.ite s0071 (.local "$shortCircuitLeft83") s0074 s0075)
theorem shell_s0076 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft83") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get099]; all_goals decide +kernel
theorem checked_s0076 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0076 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0071 (.local "$shortCircuitLeft83") s0074 s0075 checked_s0071 checked_s0074 checked_s0075 shell_s0076
def s0077 : Stmt := (.seq s0070 s0076)
theorem checked_s0077 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0077 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0070 s0076 checked_s0070 checked_s0076
def s0078 : Stmt := (.seq s0069 s0077)
theorem checked_s0078 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0078 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0069 s0077 checked_s0069 checked_s0077
def s0079 : Stmt := (.seq s0068 s0078)
theorem checked_s0079 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0079 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0068 s0078 checked_s0068 checked_s0078
def s0080 : Stmt := (.seq (.seq (.assign "$compoundPlace94" (.local "i@1393")) (.assign "$assignmentRhs95" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace94") (.local "$assignmentRhs95") (0) (9007199254740991)) ⟨"lexer.lsr", 88, 9, []⟩ "E_OVERFLOW") (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace94") (.local "$assignmentRhs95")))))
theorem checked_s0080 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0080 = .ok () := by
  simp only [s0080, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get111, Lz4Contract.Frames.F16.get110, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0081 : Stmt := (.while s0079 (.local "$shortCircuitResult84") ⟨"while@1970", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 87, 36, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 87, 36, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 87, 7, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 87, 73, []⟩⟩], [], []⟩ s0080)
theorem shell_s0081 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.while .skip (.local "$shortCircuitResult84") ⟨"while@1970", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 87, 36, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 87, 36, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 87, 7, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 87, 73, []⟩⟩], [], []⟩ .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get100, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
theorem checked_s0081 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0081 = .ok () :=
  while_ok program Lz4Contract.Frames.F16.frame 1 s0079 (.local "$shortCircuitResult84") ⟨"while@1970", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 87, 36, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 87, 36, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 87, 7, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 87, 73, []⟩⟩], [], []⟩ s0080 checked_s0079 checked_s0080 shell_s0081
def s0082 : Stmt := (.seq (.seq (.assign "$lhs96" (.local "i@1393")) (.assign "$rhs97" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$lhs96") (.local "$rhs97") (0) (9007199254740991)) ⟨"lexer.lsr", 90, 10, []⟩ "E_OVERFLOW") (.seq (.assign "$lhs98" (.binary .add .unsigned (.local "$lhs96") (.local "$rhs97"))) (.assign "$rhs99" (.local "end@1289")))))
theorem checked_s0082 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0082 = .ok () := by
  simp only [s0082, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get112, Lz4Contract.Frames.F16.get114, Lz4Contract.Frames.F16.get113, Lz4Contract.Frames.F16.get115, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0083 : Stmt := (.seq (.assign "$shortCircuitLeft100" (.binary .lt .unsigned (.local "$lhs98") (.local "$rhs99"))) (.seq (.assign "$shortCircuitResult101" (.local "$shortCircuitLeft100")) (.ite .skip (.local "$shortCircuitLeft100") (.seq (.seq (.assign "$index102" (.local "i@1393")) (.seq (.guard (.binary .lt .unsigned (.local "$index102") (.len "b")) ⟨"lexer.lsr", 90, 25, []⟩ "E_INDEX_OUT_OF_RANGE") (.load "$loadField103" "b" (.local "$index102") "value" (.guard ⟨"lexer.lsr", 90, 25, []⟩ "E_INDEX_OUT_OF_RANGE")))) (.seq (.assign "$equalityLeft104" (.local "$loadField103")) (.seq (.assign "$equalityRight105" (.lit (.bits .w8 46))) (.assign "$shortCircuitResult101" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft104") (.local "$equalityRight105"))))))) .skip)))
theorem checked_s0083 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0083 = .ok () := by
  simp only [s0083, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get120, Lz4Contract.Frames.F16.get121, Lz4Contract.Frames.F16.get118, Lz4Contract.Frames.F16.get114, Lz4Contract.Frames.F16.get119, Lz4Contract.Frames.F16.get115, Lz4Contract.Frames.F16.get116, Lz4Contract.Frames.F16.get117, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0084 : Stmt := (.assign "$shortCircuitLeft106" (.local "$shortCircuitResult101"))
theorem checked_s0084 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0084 = .ok () := by
  simp only [s0084, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get122, Lz4Contract.Frames.F16.get117]; all_goals decide +kernel
def s0085 : Stmt := (.assign "$shortCircuitResult107" (.local "$shortCircuitLeft106"))
theorem checked_s0085 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0085 = .ok () := by
  simp only [s0085, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get122, Lz4Contract.Frames.F16.get123]; all_goals decide +kernel
def s0086 : Stmt := .skip
theorem checked_s0086 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0086 = .ok () := by
  simp only [s0086, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0087 : Stmt := (.seq (.seq (.assign "$lhs108" (.local "i@1393")) (.seq (.assign "$rhs109" (.lit (.bits .w64 1))) (.guard (.safe .add .unsigned (.local "$lhs108") (.local "$rhs109") (0) (9007199254740991)) ⟨"lexer.lsr", 90, 47, []⟩ "E_OVERFLOW"))) (.seq (.seq (.assign "$index110" (.binary .add .unsigned (.local "$lhs108") (.local "$rhs109"))) (.guard (.binary .lt .unsigned (.local "$index110") (.len "b")) ⟨"lexer.lsr", 90, 45, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField111" "b" (.local "$index110") "value" (.guard ⟨"lexer.lsr", 90, 45, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$eagerPredicateArgument112" (.local "$loadField111")))))
theorem checked_s0087 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0087 = .ok () := by
  simp only [s0087, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get128, Lz4Contract.Frames.F16.get126, Lz4Contract.Frames.F16.get124, Lz4Contract.Frames.F16.get127, Lz4Contract.Frames.F16.get125, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0088 : Stmt := (.seq (.seq (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["digit at ⟨\"lexer.lsr\", 90, 39, []⟩"]⟩⟩) (.seq (.assign "$lhs113" (.local "$eagerPredicateArgument112")) (.assign "$rhs114" (.lit (.bits .w8 48))))) (.seq (.seq (.assign "$shortCircuitLeft115" (.binary .ge .unsigned (.local "$lhs113") (.local "$rhs114"))) (.assign "$shortCircuitResult116" (.local "$shortCircuitLeft115"))) (.seq (.ite .skip (.local "$shortCircuitLeft115") (.seq (.assign "$lhs117" (.local "$eagerPredicateArgument112")) (.seq (.assign "$rhs118" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult116" (.binary .le .unsigned (.local "$lhs117") (.local "$rhs118"))))) .skip) (.assign "$shortCircuitResult107" (.local "$shortCircuitResult116")))))
theorem checked_s0088 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0088 = .ok () := by
  simp only [s0088, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get128, Lz4Contract.Frames.F16.get129, Lz4Contract.Frames.F16.get133, Lz4Contract.Frames.F16.get130, Lz4Contract.Frames.F16.get134, Lz4Contract.Frames.F16.get131, Lz4Contract.Frames.F16.get123, Lz4Contract.Frames.F16.get132]; all_goals decide +kernel
def s0089 : Stmt := (.seq s0087 s0088)
theorem checked_s0089 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0089 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0087 s0088 checked_s0087 checked_s0088
def s0090 : Stmt := .skip
theorem checked_s0090 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0090 = .ok () := by
  simp only [s0090, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0091 : Stmt := (.ite s0086 (.local "$shortCircuitLeft106") s0089 s0090)
theorem shell_s0091 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft106") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get122]; all_goals decide +kernel
theorem checked_s0091 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0091 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0086 (.local "$shortCircuitLeft106") s0089 s0090 checked_s0086 checked_s0089 checked_s0090 shell_s0091
def s0092 : Stmt := (.seq s0085 s0091)
theorem checked_s0092 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0092 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0085 s0091 checked_s0085 checked_s0091
def s0093 : Stmt := (.seq s0084 s0092)
theorem checked_s0093 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0093 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0084 s0092 checked_s0084 checked_s0092
def s0094 : Stmt := (.seq s0083 s0093)
theorem checked_s0094 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0094 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0083 s0093 checked_s0083 checked_s0093
def s0095 : Stmt := (.seq s0082 s0094)
theorem checked_s0095 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0095 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0082 s0094 checked_s0082 checked_s0094
def s0096 : Stmt := (.seq (.assign "$compoundPlace119" (.local "i@1393")) (.assign "$assignmentRhs120" (.lit (.bits .w64 1))))
theorem checked_s0096 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0096 = .ok () := by
  simp only [s0096, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get136, Lz4Contract.Frames.F16.get135, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0097 : Stmt := (.guard (.safe .add .unsigned (.local "$compoundPlace119") (.local "$assignmentRhs120") (0) (9007199254740991)) ⟨"lexer.lsr", 91, 9, []⟩ "E_OVERFLOW")
theorem checked_s0097 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0097 = .ok () := by
  simp only [s0097, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get136, Lz4Contract.Frames.F16.get135]; all_goals decide +kernel
def s0098 : Stmt := (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace119") (.local "$assignmentRhs120")))
theorem checked_s0098 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0098 = .ok () := by
  simp only [s0098, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get136, Lz4Contract.Frames.F16.get135, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0099 : Stmt := (.seq (.assign "$lhs121" (.local "i@1393")) (.assign "$rhs122" (.local "end@1289")))
theorem checked_s0099 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0099 = .ok () := by
  simp only [s0099, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get137, Lz4Contract.Frames.F16.get138, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0100 : Stmt := (.assign "$shortCircuitLeft123" (.binary .lt .unsigned (.local "$lhs121") (.local "$rhs122")))
theorem checked_s0100 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0100 = .ok () := by
  simp only [s0100, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get137, Lz4Contract.Frames.F16.get138, Lz4Contract.Frames.F16.get139]; all_goals decide +kernel
def s0101 : Stmt := (.assign "$shortCircuitResult124" (.local "$shortCircuitLeft123"))
theorem checked_s0101 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0101 = .ok () := by
  simp only [s0101, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get139, Lz4Contract.Frames.F16.get140]; all_goals decide +kernel
def s0102 : Stmt := .skip
theorem checked_s0102 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0102 = .ok () := by
  simp only [s0102, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0103 : Stmt := (.seq (.seq (.assign "$index125" (.local "i@1393")) (.guard (.binary .lt .unsigned (.local "$index125") (.len "b")) ⟨"lexer.lsr", 92, 32, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField126" "b" (.local "$index125") "value" (.guard ⟨"lexer.lsr", 92, 32, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.assign "$eagerPredicateArgument127" (.local "$loadField126")) (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["digit at ⟨\"lexer.lsr\", 92, 26, []⟩"]⟩⟩))))
theorem checked_s0103 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0103 = .ok () := by
  simp only [s0103, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get143, Lz4Contract.Frames.F16.get141, Lz4Contract.Frames.F16.get142, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0104 : Stmt := (.seq (.seq (.assign "$lhs128" (.local "$eagerPredicateArgument127")) (.seq (.assign "$rhs129" (.lit (.bits .w8 48))) (.assign "$shortCircuitLeft130" (.binary .ge .unsigned (.local "$lhs128") (.local "$rhs129"))))) (.seq (.assign "$shortCircuitResult131" (.local "$shortCircuitLeft130")) (.seq (.ite .skip (.local "$shortCircuitLeft130") (.seq (.assign "$lhs132" (.local "$eagerPredicateArgument127")) (.seq (.assign "$rhs133" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult131" (.binary .le .unsigned (.local "$lhs132") (.local "$rhs133"))))) .skip) (.assign "$shortCircuitResult124" (.local "$shortCircuitResult131")))))
theorem checked_s0104 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0104 = .ok () := by
  simp only [s0104, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get143, Lz4Contract.Frames.F16.get144, Lz4Contract.Frames.F16.get148, Lz4Contract.Frames.F16.get145, Lz4Contract.Frames.F16.get149, Lz4Contract.Frames.F16.get146, Lz4Contract.Frames.F16.get140, Lz4Contract.Frames.F16.get147]; all_goals decide +kernel
def s0105 : Stmt := (.seq s0103 s0104)
theorem checked_s0105 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0105 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0103 s0104 checked_s0103 checked_s0104
def s0106 : Stmt := .skip
theorem checked_s0106 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0106 = .ok () := by
  simp only [s0106, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0107 : Stmt := (.ite s0102 (.local "$shortCircuitLeft123") s0105 s0106)
theorem shell_s0107 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft123") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get139]; all_goals decide +kernel
theorem checked_s0107 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0107 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0102 (.local "$shortCircuitLeft123") s0105 s0106 checked_s0102 checked_s0105 checked_s0106 shell_s0107
def s0108 : Stmt := (.seq s0101 s0107)
theorem checked_s0108 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0108 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0101 s0107 checked_s0101 checked_s0107
def s0109 : Stmt := (.seq s0100 s0108)
theorem checked_s0109 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0109 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0100 s0108 checked_s0100 checked_s0108
def s0110 : Stmt := (.seq s0099 s0109)
theorem checked_s0110 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0110 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0099 s0109 checked_s0099 checked_s0109
def s0111 : Stmt := (.seq (.seq (.assign "$compoundPlace134" (.local "i@1393")) (.assign "$assignmentRhs135" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace134") (.local "$assignmentRhs135") (0) (9007199254740991)) ⟨"lexer.lsr", 93, 11, []⟩ "E_OVERFLOW") (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace134") (.local "$assignmentRhs135")))))
theorem checked_s0111 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0111 = .ok () := by
  simp only [s0111, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get151, Lz4Contract.Frames.F16.get150, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0112 : Stmt := (.while s0110 (.local "$shortCircuitResult124") ⟨"while@2158", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 92, 38, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 92, 38, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 92, 9, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 92, 75, []⟩⟩], [], []⟩ s0111)
theorem shell_s0112 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.while .skip (.local "$shortCircuitResult124") ⟨"while@2158", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 92, 38, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 92, 38, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 92, 9, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 92, 75, []⟩⟩], [], []⟩ .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get140, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
theorem checked_s0112 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0112 = .ok () :=
  while_ok program Lz4Contract.Frames.F16.frame 1 s0110 (.local "$shortCircuitResult124") ⟨"while@2158", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 92, 38, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 92, 38, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 92, 9, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 92, 75, []⟩⟩], [], []⟩ s0111 checked_s0110 checked_s0111 shell_s0112
def s0113 : Stmt := (.seq s0098 s0112)
theorem checked_s0113 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0113 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0098 s0112 checked_s0098 checked_s0112
def s0114 : Stmt := (.seq s0097 s0113)
theorem checked_s0114 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0114 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0097 s0113 checked_s0097 checked_s0113
def s0115 : Stmt := (.seq s0096 s0114)
theorem checked_s0115 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0115 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0096 s0114 checked_s0096 checked_s0114
def s0116 : Stmt := .skip
theorem checked_s0116 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0116 = .ok () := by
  simp only [s0116, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0117 : Stmt := (.ite s0095 (.local "$shortCircuitResult107") s0115 s0116)
theorem shell_s0117 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult107") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get123]; all_goals decide +kernel
theorem checked_s0117 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0117 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0095 (.local "$shortCircuitResult107") s0115 s0116 checked_s0095 checked_s0115 checked_s0116 shell_s0117
def s0118 : Stmt := (.seq s0081 s0117)
theorem checked_s0118 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0118 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0081 s0117 checked_s0081 checked_s0117
def s0119 : Stmt := (.seq (.assign "$initializer136" (.lit (.bool false))) (.assign "exponent@2293" (.local "$initializer136")))
theorem checked_s0119 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0119 = .ok () := by
  simp only [s0119, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get152, Lz4Contract.Frames.F16.get153]; all_goals decide +kernel
def s0120 : Stmt := (.seq s0118 s0119)
theorem checked_s0120 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0120 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0118 s0119 checked_s0118 checked_s0119
def s0121 : Stmt := (.seq (.assign "$lhs137" (.local "i@1393")) (.assign "$rhs138" (.local "end@1289")))
theorem checked_s0121 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0121 = .ok () := by
  simp only [s0121, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get154, Lz4Contract.Frames.F16.get155, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0122 : Stmt := (.assign "$shortCircuitLeft139" (.binary .lt .unsigned (.local "$lhs137") (.local "$rhs138")))
theorem checked_s0122 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0122 = .ok () := by
  simp only [s0122, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get154, Lz4Contract.Frames.F16.get155, Lz4Contract.Frames.F16.get156]; all_goals decide +kernel
def s0123 : Stmt := (.assign "$shortCircuitResult140" (.local "$shortCircuitLeft139"))
theorem checked_s0123 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0123 = .ok () := by
  simp only [s0123, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get156, Lz4Contract.Frames.F16.get157]; all_goals decide +kernel
def s0124 : Stmt := .skip
theorem checked_s0124 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0124 = .ok () := by
  simp only [s0124, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0125 : Stmt := (.seq (.seq (.assign "$index141" (.local "i@1393")) (.guard (.binary .lt .unsigned (.local "$index141") (.len "b")) ⟨"lexer.lsr", 97, 22, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField142" "b" (.local "$index141") "value" (.guard ⟨"lexer.lsr", 97, 22, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$equalityLeft143" (.local "$loadField142"))))
theorem checked_s0125 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0125 = .ok () := by
  simp only [s0125, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get160, Lz4Contract.Frames.F16.get158, Lz4Contract.Frames.F16.get159, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0126 : Stmt := (.seq (.seq (.assign "$equalityRight144" (.lit (.bits .w8 101))) (.assign "$shortCircuitLeft145" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft143") (.local "$equalityRight144"))))) (.seq (.assign "$shortCircuitResult146" (.local "$shortCircuitLeft145")) (.seq (.ite .skip (.local "$shortCircuitLeft145") .skip (.seq (.seq (.assign "$index147" (.local "i@1393")) (.seq (.guard (.binary .lt .unsigned (.local "$index147") (.len "b")) ⟨"lexer.lsr", 97, 37, []⟩ "E_INDEX_OUT_OF_RANGE") (.load "$loadField148" "b" (.local "$index147") "value" (.guard ⟨"lexer.lsr", 97, 37, []⟩ "E_INDEX_OUT_OF_RANGE")))) (.seq (.assign "$equalityLeft149" (.local "$loadField148")) (.seq (.assign "$equalityRight150" (.lit (.bits .w8 69))) (.assign "$shortCircuitResult146" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft149") (.local "$equalityRight150")))))))) (.assign "$shortCircuitResult140" (.local "$shortCircuitResult146")))))
theorem checked_s0126 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0126 = .ok () := by
  simp only [s0126, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get160, Lz4Contract.Frames.F16.get166, Lz4Contract.Frames.F16.get161, Lz4Contract.Frames.F16.get167, Lz4Contract.Frames.F16.get164, Lz4Contract.Frames.F16.get165, Lz4Contract.Frames.F16.get162, Lz4Contract.Frames.F16.get157, Lz4Contract.Frames.F16.get163, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0127 : Stmt := (.seq s0125 s0126)
theorem checked_s0127 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0127 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0125 s0126 checked_s0125 checked_s0126
def s0128 : Stmt := .skip
theorem checked_s0128 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0128 = .ok () := by
  simp only [s0128, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0129 : Stmt := (.ite s0124 (.local "$shortCircuitLeft139") s0127 s0128)
theorem shell_s0129 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft139") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get156]; all_goals decide +kernel
theorem checked_s0129 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0129 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0124 (.local "$shortCircuitLeft139") s0127 s0128 checked_s0124 checked_s0127 checked_s0128 shell_s0129
def s0130 : Stmt := (.seq s0123 s0129)
theorem checked_s0130 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0130 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0123 s0129 checked_s0123 checked_s0129
def s0131 : Stmt := (.seq s0122 s0130)
theorem checked_s0131 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0131 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0122 s0130 checked_s0122 checked_s0130
def s0132 : Stmt := (.seq s0121 s0131)
theorem checked_s0132 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0132 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0121 s0131 checked_s0121 checked_s0131
def s0133 : Stmt := (.seq (.assign "$lhs151" (.local "i@1393")) (.seq (.assign "$rhs152" (.lit (.bits .w64 1))) (.guard (.safe .add .unsigned (.local "$lhs151") (.local "$rhs152") (0) (9007199254740991)) ⟨"lexer.lsr", 98, 21, []⟩ "E_OVERFLOW")))
theorem checked_s0133 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0133 = .ok () := by
  simp only [s0133, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get168, Lz4Contract.Frames.F16.get169, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0134 : Stmt := (.seq (.assign "$initializer153" (.binary .add .unsigned (.local "$lhs151") (.local "$rhs152"))) (.assign "j@2376" (.local "$initializer153")))
theorem checked_s0134 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0134 = .ok () := by
  simp only [s0134, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get170, Lz4Contract.Frames.F16.get168, Lz4Contract.Frames.F16.get169, Lz4Contract.Frames.F16.get171]; all_goals decide +kernel
def s0135 : Stmt := (.seq (.assign "$lhs154" (.local "j@2376")) (.assign "$rhs155" (.local "end@1289")))
theorem checked_s0135 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0135 = .ok () := by
  simp only [s0135, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get172, Lz4Contract.Frames.F16.get173, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get171]; all_goals decide +kernel
def s0136 : Stmt := (.assign "$shortCircuitLeft156" (.binary .lt .unsigned (.local "$lhs154") (.local "$rhs155")))
theorem checked_s0136 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0136 = .ok () := by
  simp only [s0136, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get172, Lz4Contract.Frames.F16.get173, Lz4Contract.Frames.F16.get174]; all_goals decide +kernel
def s0137 : Stmt := (.assign "$shortCircuitResult157" (.local "$shortCircuitLeft156"))
theorem checked_s0137 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0137 = .ok () := by
  simp only [s0137, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get174, Lz4Contract.Frames.F16.get175]; all_goals decide +kernel
def s0138 : Stmt := .skip
theorem checked_s0138 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0138 = .ok () := by
  simp only [s0138, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0139 : Stmt := (.seq (.seq (.assign "$index158" (.local "j@2376")) (.guard (.binary .lt .unsigned (.local "$index158") (.len "b")) ⟨"lexer.lsr", 99, 24, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField159" "b" (.local "$index158") "value" (.guard ⟨"lexer.lsr", 99, 24, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$equalityLeft160" (.local "$loadField159"))))
theorem checked_s0139 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0139 = .ok () := by
  simp only [s0139, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get178, Lz4Contract.Frames.F16.get176, Lz4Contract.Frames.F16.get177, Lz4Contract.Frames.F16.get171]; all_goals decide +kernel
def s0140 : Stmt := (.seq (.seq (.assign "$equalityRight161" (.lit (.bits .w8 43))) (.assign "$shortCircuitLeft162" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft160") (.local "$equalityRight161"))))) (.seq (.assign "$shortCircuitResult163" (.local "$shortCircuitLeft162")) (.seq (.ite .skip (.local "$shortCircuitLeft162") .skip (.seq (.seq (.assign "$index164" (.local "j@2376")) (.seq (.guard (.binary .lt .unsigned (.local "$index164") (.len "b")) ⟨"lexer.lsr", 99, 38, []⟩ "E_INDEX_OUT_OF_RANGE") (.load "$loadField165" "b" (.local "$index164") "value" (.guard ⟨"lexer.lsr", 99, 38, []⟩ "E_INDEX_OUT_OF_RANGE")))) (.seq (.assign "$equalityLeft166" (.local "$loadField165")) (.seq (.assign "$equalityRight167" (.lit (.bits .w8 45))) (.assign "$shortCircuitResult163" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft166") (.local "$equalityRight167")))))))) (.assign "$shortCircuitResult157" (.local "$shortCircuitResult163")))))
theorem checked_s0140 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0140 = .ok () := by
  simp only [s0140, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get178, Lz4Contract.Frames.F16.get184, Lz4Contract.Frames.F16.get179, Lz4Contract.Frames.F16.get185, Lz4Contract.Frames.F16.get182, Lz4Contract.Frames.F16.get183, Lz4Contract.Frames.F16.get180, Lz4Contract.Frames.F16.get175, Lz4Contract.Frames.F16.get181, Lz4Contract.Frames.F16.get171]; all_goals decide +kernel
def s0141 : Stmt := (.seq s0139 s0140)
theorem checked_s0141 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0141 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0139 s0140 checked_s0139 checked_s0140
def s0142 : Stmt := .skip
theorem checked_s0142 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0142 = .ok () := by
  simp only [s0142, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0143 : Stmt := (.ite s0138 (.local "$shortCircuitLeft156") s0141 s0142)
theorem shell_s0143 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft156") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get174]; all_goals decide +kernel
theorem checked_s0143 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0143 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0138 (.local "$shortCircuitLeft156") s0141 s0142 checked_s0138 checked_s0141 checked_s0142 shell_s0143
def s0144 : Stmt := (.seq s0137 s0143)
theorem checked_s0144 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0144 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0137 s0143 checked_s0137 checked_s0143
def s0145 : Stmt := (.seq s0136 s0144)
theorem checked_s0145 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0145 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0136 s0144 checked_s0136 checked_s0144
def s0146 : Stmt := (.seq s0135 s0145)
theorem checked_s0146 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0146 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0135 s0145 checked_s0135 checked_s0145
def s0147 : Stmt := (.seq (.seq (.assign "$compoundPlace168" (.local "j@2376")) (.assign "$assignmentRhs169" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace168") (.local "$assignmentRhs169") (0) (9007199254740991)) ⟨"lexer.lsr", 100, 11, []⟩ "E_OVERFLOW") (.assign "j@2376" (.binary .add .unsigned (.local "$compoundPlace168") (.local "$assignmentRhs169")))))
theorem checked_s0147 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0147 = .ok () := by
  simp only [s0147, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get187, Lz4Contract.Frames.F16.get186, Lz4Contract.Frames.F16.get171]; all_goals decide +kernel
def s0148 : Stmt := .skip
theorem checked_s0148 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0148 = .ok () := by
  simp only [s0148, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0149 : Stmt := (.ite s0146 (.local "$shortCircuitResult157") s0147 s0148)
theorem shell_s0149 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult157") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get175]; all_goals decide +kernel
theorem checked_s0149 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0149 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0146 (.local "$shortCircuitResult157") s0147 s0148 checked_s0146 checked_s0147 checked_s0148 shell_s0149
def s0150 : Stmt := (.seq (.assign "$lhs170" (.local "j@2376")) (.assign "$rhs171" (.local "end@1289")))
theorem checked_s0150 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0150 = .ok () := by
  simp only [s0150, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get188, Lz4Contract.Frames.F16.get189, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get171]; all_goals decide +kernel
def s0151 : Stmt := (.assign "$shortCircuitLeft172" (.binary .lt .unsigned (.local "$lhs170") (.local "$rhs171")))
theorem checked_s0151 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0151 = .ok () := by
  simp only [s0151, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get188, Lz4Contract.Frames.F16.get189, Lz4Contract.Frames.F16.get190]; all_goals decide +kernel
def s0152 : Stmt := (.assign "$shortCircuitResult173" (.local "$shortCircuitLeft172"))
theorem checked_s0152 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0152 = .ok () := by
  simp only [s0152, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get190, Lz4Contract.Frames.F16.get191]; all_goals decide +kernel
def s0153 : Stmt := .skip
theorem checked_s0153 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0153 = .ok () := by
  simp only [s0153, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0154 : Stmt := (.seq (.seq (.assign "$index174" (.local "j@2376")) (.guard (.binary .lt .unsigned (.local "$index174") (.len "b")) ⟨"lexer.lsr", 102, 29, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField175" "b" (.local "$index174") "value" (.guard ⟨"lexer.lsr", 102, 29, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.assign "$eagerPredicateArgument176" (.local "$loadField175")) (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["digit at ⟨\"lexer.lsr\", 102, 23, []⟩"]⟩⟩))))
theorem checked_s0154 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0154 = .ok () := by
  simp only [s0154, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get194, Lz4Contract.Frames.F16.get192, Lz4Contract.Frames.F16.get193, Lz4Contract.Frames.F16.get171]; all_goals decide +kernel
def s0155 : Stmt := (.seq (.seq (.assign "$lhs177" (.local "$eagerPredicateArgument176")) (.seq (.assign "$rhs178" (.lit (.bits .w8 48))) (.assign "$shortCircuitLeft179" (.binary .ge .unsigned (.local "$lhs177") (.local "$rhs178"))))) (.seq (.assign "$shortCircuitResult180" (.local "$shortCircuitLeft179")) (.seq (.ite .skip (.local "$shortCircuitLeft179") (.seq (.assign "$lhs181" (.local "$eagerPredicateArgument176")) (.seq (.assign "$rhs182" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult180" (.binary .le .unsigned (.local "$lhs181") (.local "$rhs182"))))) .skip) (.assign "$shortCircuitResult173" (.local "$shortCircuitResult180")))))
theorem checked_s0155 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0155 = .ok () := by
  simp only [s0155, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get194, Lz4Contract.Frames.F16.get195, Lz4Contract.Frames.F16.get199, Lz4Contract.Frames.F16.get196, Lz4Contract.Frames.F16.get200, Lz4Contract.Frames.F16.get197, Lz4Contract.Frames.F16.get191, Lz4Contract.Frames.F16.get198]; all_goals decide +kernel
def s0156 : Stmt := (.seq s0154 s0155)
theorem checked_s0156 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0156 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0154 s0155 checked_s0154 checked_s0155
def s0157 : Stmt := .skip
theorem checked_s0157 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0157 = .ok () := by
  simp only [s0157, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0158 : Stmt := (.ite s0153 (.local "$shortCircuitLeft172") s0156 s0157)
theorem shell_s0158 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft172") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get190]; all_goals decide +kernel
theorem checked_s0158 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0158 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0153 (.local "$shortCircuitLeft172") s0156 s0157 checked_s0153 checked_s0156 checked_s0157 shell_s0158
def s0159 : Stmt := (.seq s0152 s0158)
theorem checked_s0159 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0159 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0152 s0158 checked_s0152 checked_s0158
def s0160 : Stmt := (.seq s0151 s0159)
theorem checked_s0160 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0160 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0151 s0159 checked_s0151 checked_s0159
def s0161 : Stmt := (.seq s0150 s0160)
theorem checked_s0161 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0161 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0150 s0160 checked_s0150 checked_s0160
def s0162 : Stmt := (.seq (.seq (.assign "$assignmentRhs183" (.lit (.bool true))) (.assign "exponent@2293" (.local "$assignmentRhs183"))) (.seq (.assign "$lhs184" (.local "j@2376")) (.assign "$rhs185" (.lit (.bits .w64 1)))))
theorem checked_s0162 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0162 = .ok () := by
  simp only [s0162, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get201, Lz4Contract.Frames.F16.get202, Lz4Contract.Frames.F16.get203, Lz4Contract.Frames.F16.get153, Lz4Contract.Frames.F16.get171]; all_goals decide +kernel
def s0163 : Stmt := (.seq (.guard (.safe .add .unsigned (.local "$lhs184") (.local "$rhs185") (0) (9007199254740991)) ⟨"lexer.lsr", 104, 15, []⟩ "E_OVERFLOW") (.assign "$assignmentRhs186" (.binary .add .unsigned (.local "$lhs184") (.local "$rhs185"))))
theorem checked_s0163 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0163 = .ok () := by
  simp only [s0163, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get204, Lz4Contract.Frames.F16.get202, Lz4Contract.Frames.F16.get203]; all_goals decide +kernel
def s0164 : Stmt := (.assign "i@1393" (.local "$assignmentRhs186"))
theorem checked_s0164 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0164 = .ok () := by
  simp only [s0164, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get204, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0165 : Stmt := (.seq (.assign "$lhs187" (.local "i@1393")) (.assign "$rhs188" (.local "end@1289")))
theorem checked_s0165 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0165 = .ok () := by
  simp only [s0165, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get205, Lz4Contract.Frames.F16.get206, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0166 : Stmt := (.assign "$shortCircuitLeft189" (.binary .lt .unsigned (.local "$lhs187") (.local "$rhs188")))
theorem checked_s0166 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0166 = .ok () := by
  simp only [s0166, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get205, Lz4Contract.Frames.F16.get206, Lz4Contract.Frames.F16.get207]; all_goals decide +kernel
def s0167 : Stmt := (.assign "$shortCircuitResult190" (.local "$shortCircuitLeft189"))
theorem checked_s0167 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0167 = .ok () := by
  simp only [s0167, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get207, Lz4Contract.Frames.F16.get208]; all_goals decide +kernel
def s0168 : Stmt := .skip
theorem checked_s0168 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0168 = .ok () := by
  simp only [s0168, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0169 : Stmt := (.seq (.seq (.assign "$index191" (.local "i@1393")) (.guard (.binary .lt .unsigned (.local "$index191") (.len "b")) ⟨"lexer.lsr", 105, 34, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField192" "b" (.local "$index191") "value" (.guard ⟨"lexer.lsr", 105, 34, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.assign "$eagerPredicateArgument193" (.local "$loadField192")) (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["digit at ⟨\"lexer.lsr\", 105, 28, []⟩"]⟩⟩))))
theorem checked_s0169 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0169 = .ok () := by
  simp only [s0169, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get211, Lz4Contract.Frames.F16.get209, Lz4Contract.Frames.F16.get210, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0170 : Stmt := (.seq (.seq (.assign "$lhs194" (.local "$eagerPredicateArgument193")) (.seq (.assign "$rhs195" (.lit (.bits .w8 48))) (.assign "$shortCircuitLeft196" (.binary .ge .unsigned (.local "$lhs194") (.local "$rhs195"))))) (.seq (.assign "$shortCircuitResult197" (.local "$shortCircuitLeft196")) (.seq (.ite .skip (.local "$shortCircuitLeft196") (.seq (.assign "$lhs198" (.local "$eagerPredicateArgument193")) (.seq (.assign "$rhs199" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult197" (.binary .le .unsigned (.local "$lhs198") (.local "$rhs199"))))) .skip) (.assign "$shortCircuitResult190" (.local "$shortCircuitResult197")))))
theorem checked_s0170 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0170 = .ok () := by
  simp only [s0170, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get211, Lz4Contract.Frames.F16.get212, Lz4Contract.Frames.F16.get216, Lz4Contract.Frames.F16.get213, Lz4Contract.Frames.F16.get217, Lz4Contract.Frames.F16.get214, Lz4Contract.Frames.F16.get208, Lz4Contract.Frames.F16.get215]; all_goals decide +kernel
def s0171 : Stmt := (.seq s0169 s0170)
theorem checked_s0171 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0171 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0169 s0170 checked_s0169 checked_s0170
def s0172 : Stmt := .skip
theorem checked_s0172 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0172 = .ok () := by
  simp only [s0172, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0173 : Stmt := (.ite s0168 (.local "$shortCircuitLeft189") s0171 s0172)
theorem shell_s0173 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft189") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get207]; all_goals decide +kernel
theorem checked_s0173 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0173 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0168 (.local "$shortCircuitLeft189") s0171 s0172 checked_s0168 checked_s0171 checked_s0172 shell_s0173
def s0174 : Stmt := (.seq s0167 s0173)
theorem checked_s0174 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0174 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0167 s0173 checked_s0167 checked_s0173
def s0175 : Stmt := (.seq s0166 s0174)
theorem checked_s0175 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0175 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0166 s0174 checked_s0166 checked_s0174
def s0176 : Stmt := (.seq s0165 s0175)
theorem checked_s0176 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0176 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0165 s0175 checked_s0165 checked_s0175
def s0177 : Stmt := (.seq (.seq (.assign "$compoundPlace200" (.local "i@1393")) (.assign "$assignmentRhs201" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace200") (.local "$assignmentRhs201") (0) (9007199254740991)) ⟨"lexer.lsr", 106, 13, []⟩ "E_OVERFLOW") (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace200") (.local "$assignmentRhs201")))))
theorem checked_s0177 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0177 = .ok () := by
  simp only [s0177, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get219, Lz4Contract.Frames.F16.get218, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0178 : Stmt := (.while s0176 (.local "$shortCircuitResult190") ⟨"while@2556", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 105, 40, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 105, 40, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 105, 11, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 105, 77, []⟩⟩], [], []⟩ s0177)
theorem shell_s0178 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.while .skip (.local "$shortCircuitResult190") ⟨"while@2556", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 105, 40, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 105, 40, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 105, 11, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 105, 77, []⟩⟩], [], []⟩ .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get208, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
theorem checked_s0178 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0178 = .ok () :=
  while_ok program Lz4Contract.Frames.F16.frame 1 s0176 (.local "$shortCircuitResult190") ⟨"while@2556", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 105, 40, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 105, 40, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 105, 11, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 105, 77, []⟩⟩], [], []⟩ s0177 checked_s0176 checked_s0177 shell_s0178
def s0179 : Stmt := (.seq s0164 s0178)
theorem checked_s0179 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0179 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0164 s0178 checked_s0164 checked_s0178
def s0180 : Stmt := (.seq s0163 s0179)
theorem checked_s0180 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0180 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0163 s0179 checked_s0163 checked_s0179
def s0181 : Stmt := (.seq s0162 s0180)
theorem checked_s0181 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0181 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0162 s0180 checked_s0162 checked_s0180
def s0182 : Stmt := .skip
theorem checked_s0182 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0182 = .ok () := by
  simp only [s0182, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0183 : Stmt := (.ite s0161 (.local "$shortCircuitResult173") s0181 s0182)
theorem shell_s0183 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult173") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get191]; all_goals decide +kernel
theorem checked_s0183 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0183 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0161 (.local "$shortCircuitResult173") s0181 s0182 checked_s0161 checked_s0181 checked_s0182 shell_s0183
def s0184 : Stmt := (.seq s0149 s0183)
theorem checked_s0184 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0184 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0149 s0183 checked_s0149 checked_s0183
def s0185 : Stmt := (.seq s0134 s0184)
theorem checked_s0185 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0185 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0134 s0184 checked_s0134 checked_s0184
def s0186 : Stmt := (.seq s0133 s0185)
theorem checked_s0186 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0186 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0133 s0185 checked_s0133 checked_s0185
def s0187 : Stmt := .skip
theorem checked_s0187 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0187 = .ok () := by
  simp only [s0187, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0188 : Stmt := (.ite s0132 (.local "$shortCircuitResult140") s0186 s0187)
theorem shell_s0188 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult140") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get157]; all_goals decide +kernel
theorem checked_s0188 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0188 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0132 (.local "$shortCircuitResult140") s0186 s0187 checked_s0132 checked_s0186 checked_s0187 shell_s0188
def s0189 : Stmt := (.assign "$shortCircuitLeft202" (.local "exponent@2293"))
theorem checked_s0189 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0189 = .ok () := by
  simp only [s0189, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get220, Lz4Contract.Frames.F16.get153]; all_goals decide +kernel
def s0190 : Stmt := (.assign "$shortCircuitResult203" (.local "$shortCircuitLeft202"))
theorem checked_s0190 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0190 = .ok () := by
  simp only [s0190, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get220, Lz4Contract.Frames.F16.get221]; all_goals decide +kernel
def s0191 : Stmt := .skip
theorem checked_s0191 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0191 = .ok () := by
  simp only [s0191, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0192 : Stmt := (.seq (.assign "$callArgument204" (.local "begin@1610")) (.assign "$callArgument205" (.local "i@1393")))
theorem checked_s0192 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0192 = .ok () := by
  simp only [s0192, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get222, Lz4Contract.Frames.F16.get223, Lz4Contract.Frames.F16.get039, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0193 : Stmt := (.call ["$callResult206"] "number_overflows" [(.buffer "b"), (.value (.local "$callArgument204")), (.value (.local "$callArgument205"))] ⟨"lexer.lsr", 110, 22, []⟩)
theorem tail_s0193 : callTail Lz4Contract.Frames.F16.frame fn_938 Lz4Contract.Frames.F11.frame ["$callResult206"] [(.buffer "b"), (.value (.local "$callArgument204")), (.value (.local "$callArgument205"))] = .ok () := by decide +kernel
theorem checked_s0193 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0193 = .ok () :=
  (call_eq program Lz4Contract.Frames.F16.frame 1 ["$callResult206"] "number_overflows" [(.buffer "b"), (.value (.local "$callArgument204")), (.value (.local "$callArgument205"))] ⟨"lexer.lsr", 110, 22, []⟩ fn_938 Lz4Contract.Frames.F11.frame Lz4Contract.Frames.F11.lookup Lz4Contract.Frames.F11.frame_eq).trans tail_s0193
def s0194 : Stmt := (.assign "$shortCircuitResult203" (.local "$callResult206"))
theorem checked_s0194 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0194 = .ok () := by
  simp only [s0194, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get224, Lz4Contract.Frames.F16.get221]; all_goals decide +kernel
def s0195 : Stmt := (.seq s0193 s0194)
theorem checked_s0195 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0195 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0193 s0194 checked_s0193 checked_s0194
def s0196 : Stmt := (.seq s0192 s0195)
theorem checked_s0196 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0196 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0192 s0195 checked_s0192 checked_s0195
def s0197 : Stmt := .skip
theorem checked_s0197 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0197 = .ok () := by
  simp only [s0197, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0198 : Stmt := (.ite s0191 (.local "$shortCircuitLeft202") s0196 s0197)
theorem shell_s0198 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft202") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get220]; all_goals decide +kernel
theorem checked_s0198 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0198 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0191 (.local "$shortCircuitLeft202") s0196 s0197 checked_s0191 checked_s0196 checked_s0197 shell_s0198
def s0199 : Stmt := (.seq s0190 s0198)
theorem checked_s0199 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0199 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0190 s0198 checked_s0190 checked_s0198
def s0200 : Stmt := (.seq s0189 s0199)
theorem checked_s0200 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0200 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0189 s0199 checked_s0189 checked_s0199
def s0201 : Stmt := (.ret [(.lit (.bits .w32 3))])
theorem checked_s0201 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0201 = .ok () := by
  simp only [s0201, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0202 : Stmt := .skip
theorem checked_s0202 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0202 = .ok () := by
  simp only [s0202, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0203 : Stmt := (.ite s0200 (.local "$shortCircuitResult203") s0201 s0202)
theorem shell_s0203 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult203") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get221]; all_goals decide +kernel
theorem checked_s0203 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0203 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0200 (.local "$shortCircuitResult203") s0201 s0202 checked_s0200 checked_s0201 checked_s0202 shell_s0203
def s0204 : Stmt := (.seq s0188 s0203)
theorem checked_s0204 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0204 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0188 s0203 checked_s0188 checked_s0203
def s0205 : Stmt := (.seq (.assign "$assignmentRhs207" (.lit (.bits .w32 2))) (.assign "kind@1773" (.local "$assignmentRhs207")))
theorem checked_s0205 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0205 = .ok () := by
  simp only [s0205, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get225, Lz4Contract.Frames.F16.get058]; all_goals decide +kernel
def s0206 : Stmt := (.seq s0204 s0205)
theorem checked_s0206 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0206 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0204 s0205 checked_s0204 checked_s0205
def s0207 : Stmt := (.seq s0120 s0206)
theorem checked_s0207 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0207 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0120 s0206 checked_s0120 checked_s0206
def s0208 : Stmt := (.seq (.assign "$equalityLeft208" (.local "c@1484")) (.assign "$equalityRight209" (.lit (.bits .w8 34))))
theorem checked_s0208 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0208 = .ok () := by
  simp only [s0208, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get226, Lz4Contract.Frames.F16.get227, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0209 : Stmt := (.seq (.seq (.assign "$compoundPlace210" (.local "i@1393")) (.assign "$assignmentRhs211" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace210") (.local "$assignmentRhs211") (0) (9007199254740991)) ⟨"lexer.lsr", 115, 7, []⟩ "E_OVERFLOW") (.seq (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace210") (.local "$assignmentRhs211"))) (.assign "$initializer212" (.lit (.bool false))))))
theorem checked_s0209 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0209 = .ok () := by
  simp only [s0209, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get229, Lz4Contract.Frames.F16.get228, Lz4Contract.Frames.F16.get230, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0210 : Stmt := (.assign "closed@2835" (.local "$initializer212"))
theorem checked_s0210 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0210 = .ok () := by
  simp only [s0210, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get230, Lz4Contract.Frames.F16.get231]; all_goals decide +kernel
def s0211 : Stmt := (.seq (.assign "$lhs213" (.local "i@1393")) (.assign "$rhs214" (.local "end@1289")))
theorem checked_s0211 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0211 = .ok () := by
  simp only [s0211, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get232, Lz4Contract.Frames.F16.get233, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0212 : Stmt := (.seq (.seq (.assign "$index215" (.local "i@1393")) (.guard (.binary .lt .unsigned (.local "$index215") (.len "b")) ⟨"lexer.lsr", 118, 18, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField216" "b" (.local "$index215") "value" (.guard ⟨"lexer.lsr", 118, 18, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.assign "$initializer217" (.local "$loadField216")) (.assign "ch@2939" (.local "$initializer217")))))
theorem checked_s0212 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0212 = .ok () := by
  simp only [s0212, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get234, Lz4Contract.Frames.F16.get236, Lz4Contract.Frames.F16.get235, Lz4Contract.Frames.F16.get237, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0213 : Stmt := (.seq (.assign "$compoundPlace218" (.local "i@1393")) (.seq (.assign "$assignmentRhs219" (.lit (.bits .w64 1))) (.guard (.safe .add .unsigned (.local "$compoundPlace218") (.local "$assignmentRhs219") (0) (9007199254740991)) ⟨"lexer.lsr", 119, 9, []⟩ "E_OVERFLOW")))
theorem checked_s0213 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0213 = .ok () := by
  simp only [s0213, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get239, Lz4Contract.Frames.F16.get238, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0214 : Stmt := (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace218") (.local "$assignmentRhs219")))
theorem checked_s0214 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0214 = .ok () := by
  simp only [s0214, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get239, Lz4Contract.Frames.F16.get238, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0215 : Stmt := (.ite (.seq (.assign "$equalityLeft220" (.local "ch@2939")) (.assign "$equalityRight221" (.lit (.bits .w8 34)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft220") (.local "$equalityRight221"))) (.seq (.assign "$assignmentRhs222" (.lit (.bool true))) (.seq (.assign "closed@2835" (.local "$assignmentRhs222")) .breakLoop)) .skip)
theorem checked_s0215 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0215 = .ok () := by
  simp only [s0215, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get242, Lz4Contract.Frames.F16.get240, Lz4Contract.Frames.F16.get241, Lz4Contract.Frames.F16.get237, Lz4Contract.Frames.F16.get231]; all_goals decide +kernel
def s0216 : Stmt := (.seq (.assign "$equalityLeft223" (.local "ch@2939")) (.assign "$equalityRight224" (.lit (.bits .w8 92))))
theorem checked_s0216 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0216 = .ok () := by
  simp only [s0216, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get243, Lz4Contract.Frames.F16.get244, Lz4Contract.Frames.F16.get237]; all_goals decide +kernel
def s0217 : Stmt := (.seq (.seq (.ite (.seq (.assign "$equalityLeft225" (.local "i@1393")) (.assign "$equalityRight226" (.local "end@1289"))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft225") (.local "$equalityRight226"))) (.ret [(.lit (.bits .w32 4))]) .skip) (.assign "$index227" (.local "i@1393"))) (.seq (.guard (.binary .lt .unsigned (.local "$index227") (.len "b")) ⟨"lexer.lsr", 128, 25, []⟩ "E_INDEX_OUT_OF_RANGE") (.seq (.load "$loadField228" "b" (.local "$index227") "value" (.guard ⟨"lexer.lsr", 128, 25, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$initializer229" (.local "$loadField228")))))
theorem checked_s0217 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0217 = .ok () := by
  simp only [s0217, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get245, Lz4Contract.Frames.F16.get246, Lz4Contract.Frames.F16.get247, Lz4Contract.Frames.F16.get249, Lz4Contract.Frames.F16.get248, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0218 : Stmt := (.seq (.assign "escaped@3129" (.local "$initializer229")) (.seq (.assign "$compoundPlace230" (.local "i@1393")) (.assign "$assignmentRhs231" (.lit (.bits .w64 1)))))
theorem checked_s0218 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0218 = .ok () := by
  simp only [s0218, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get252, Lz4Contract.Frames.F16.get251, Lz4Contract.Frames.F16.get249, Lz4Contract.Frames.F16.get250, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0219 : Stmt := (.guard (.safe .add .unsigned (.local "$compoundPlace230") (.local "$assignmentRhs231") (0) (9007199254740991)) ⟨"lexer.lsr", 129, 11, []⟩ "E_OVERFLOW")
theorem checked_s0219 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0219 = .ok () := by
  simp only [s0219, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get252, Lz4Contract.Frames.F16.get251]; all_goals decide +kernel
def s0220 : Stmt := (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace230") (.local "$assignmentRhs231")))
theorem checked_s0220 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0220 = .ok () := by
  simp only [s0220, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get252, Lz4Contract.Frames.F16.get251, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0221 : Stmt := (.seq (.seq (.assign "$equalityLeft232" (.local "escaped@3129")) (.assign "$equalityRight233" (.lit (.bits .w8 110)))) (.seq (.assign "$shortCircuitLeft234" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft232") (.local "$equalityRight233"))))) (.assign "$shortCircuitResult235" (.local "$shortCircuitLeft234"))))
theorem checked_s0221 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0221 = .ok () := by
  simp only [s0221, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get253, Lz4Contract.Frames.F16.get254, Lz4Contract.Frames.F16.get255, Lz4Contract.Frames.F16.get256, Lz4Contract.Frames.F16.get250]; all_goals decide +kernel
def s0222 : Stmt := (.seq (.seq (.ite .skip (.local "$shortCircuitLeft234") (.seq (.assign "$equalityLeft236" (.local "escaped@3129")) (.seq (.assign "$equalityRight237" (.lit (.bits .w8 116))) (.assign "$shortCircuitResult235" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft236") (.local "$equalityRight237"))))))) .skip) (.assign "$shortCircuitLeft238" (.local "$shortCircuitResult235"))) (.seq (.assign "$shortCircuitResult239" (.local "$shortCircuitLeft238")) (.ite .skip (.local "$shortCircuitLeft238") (.seq (.assign "$equalityLeft240" (.local "escaped@3129")) (.seq (.assign "$equalityRight241" (.lit (.bits .w8 34))) (.assign "$shortCircuitResult239" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft240") (.local "$equalityRight241"))))))) .skip)))
theorem checked_s0222 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0222 = .ok () := by
  simp only [s0222, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get257, Lz4Contract.Frames.F16.get261, Lz4Contract.Frames.F16.get258, Lz4Contract.Frames.F16.get262, Lz4Contract.Frames.F16.get255, Lz4Contract.Frames.F16.get259, Lz4Contract.Frames.F16.get256, Lz4Contract.Frames.F16.get260, Lz4Contract.Frames.F16.get250]; all_goals decide +kernel
def s0223 : Stmt := (.seq s0221 s0222)
theorem checked_s0223 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0223 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0221 s0222 checked_s0221 checked_s0222
def s0224 : Stmt := (.seq (.seq (.assign "$shortCircuitLeft242" (.local "$shortCircuitResult239")) (.assign "$shortCircuitResult243" (.local "$shortCircuitLeft242"))) (.seq (.ite .skip (.local "$shortCircuitLeft242") (.seq (.assign "$equalityLeft244" (.local "escaped@3129")) (.seq (.assign "$equalityRight245" (.lit (.bits .w8 92))) (.assign "$shortCircuitResult243" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft244") (.local "$equalityRight245"))))))) .skip) (.assign "$shortCircuitLeft246" (.local "$shortCircuitResult243"))))
theorem checked_s0224 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0224 = .ok () := by
  simp only [s0224, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get265, Lz4Contract.Frames.F16.get266, Lz4Contract.Frames.F16.get263, Lz4Contract.Frames.F16.get267, Lz4Contract.Frames.F16.get260, Lz4Contract.Frames.F16.get264, Lz4Contract.Frames.F16.get250]; all_goals decide +kernel
def s0225 : Stmt := (.seq (.seq (.assign "$shortCircuitResult247" (.local "$shortCircuitLeft246")) (.ite .skip (.local "$shortCircuitLeft246") (.seq (.assign "$equalityLeft248" (.local "escaped@3129")) (.seq (.assign "$equalityRight249" (.lit (.bits .w8 96))) (.assign "$shortCircuitResult247" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft248") (.local "$equalityRight249"))))))) .skip)) (.seq (.assign "$shortCircuitLeft250" (.local "$shortCircuitResult247")) (.seq (.assign "$shortCircuitResult251" (.local "$shortCircuitLeft250")) (.ite .skip (.local "$shortCircuitLeft250") (.seq (.assign "$equalityLeft252" (.local "escaped@3129")) (.seq (.assign "$equalityRight253" (.lit (.bits .w8 36))) (.assign "$shortCircuitResult251" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft252") (.local "$equalityRight253"))))))) .skip))))
theorem checked_s0225 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0225 = .ok () := by
  simp only [s0225, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get269, Lz4Contract.Frames.F16.get273, Lz4Contract.Frames.F16.get270, Lz4Contract.Frames.F16.get274, Lz4Contract.Frames.F16.get267, Lz4Contract.Frames.F16.get271, Lz4Contract.Frames.F16.get268, Lz4Contract.Frames.F16.get272, Lz4Contract.Frames.F16.get250]; all_goals decide +kernel
def s0226 : Stmt := (.seq s0224 s0225)
theorem checked_s0226 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0226 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0224 s0225 checked_s0224 checked_s0225
def s0227 : Stmt := (.seq s0223 s0226)
theorem checked_s0227 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0227 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0223 s0226 checked_s0223 checked_s0226
def s0228 : Stmt := (.ret [(.lit (.bits .w32 4))])
theorem checked_s0228 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0228 = .ok () := by
  simp only [s0228, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0229 : Stmt := .skip
theorem checked_s0229 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0229 = .ok () := by
  simp only [s0229, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0230 : Stmt := (.ite s0227 (.local "$shortCircuitResult251") s0228 s0229)
theorem shell_s0230 : checkStmt program Lz4Contract.Frames.F16.frame 2 (.ite .skip (.local "$shortCircuitResult251") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get272]; all_goals decide +kernel
theorem checked_s0230 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0230 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 2 s0227 (.local "$shortCircuitResult251") s0228 s0229 checked_s0227 checked_s0228 checked_s0229 shell_s0230
def s0231 : Stmt := (.seq s0220 s0230)
theorem checked_s0231 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0231 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0220 s0230 checked_s0220 checked_s0230
def s0232 : Stmt := (.seq s0219 s0231)
theorem checked_s0232 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0232 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0219 s0231 checked_s0219 checked_s0231
def s0233 : Stmt := (.seq s0218 s0232)
theorem checked_s0233 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0233 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0218 s0232 checked_s0218 checked_s0232
def s0234 : Stmt := (.seq s0217 s0233)
theorem checked_s0234 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0234 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0217 s0233 checked_s0217 checked_s0233
def s0235 : Stmt := .skip
theorem checked_s0235 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0235 = .ok () := by
  simp only [s0235, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0236 : Stmt := (.ite s0216 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft223") (.local "$equalityRight224"))) s0234 s0235)
theorem shell_s0236 : checkStmt program Lz4Contract.Frames.F16.frame 2 (.ite .skip (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft223") (.local "$equalityRight224"))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get243, Lz4Contract.Frames.F16.get244]; all_goals decide +kernel
theorem checked_s0236 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0236 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 2 s0216 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft223") (.local "$equalityRight224"))) s0234 s0235 checked_s0216 checked_s0234 checked_s0235 shell_s0236
def s0237 : Stmt := (.seq s0215 s0236)
theorem checked_s0237 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0237 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0215 s0236 checked_s0215 checked_s0236
def s0238 : Stmt := (.seq s0214 s0237)
theorem checked_s0238 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0238 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0214 s0237 checked_s0214 checked_s0237
def s0239 : Stmt := (.seq s0213 s0238)
theorem checked_s0239 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0239 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0213 s0238 checked_s0213 checked_s0238
def s0240 : Stmt := (.seq s0212 s0239)
theorem checked_s0240 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0240 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 2 s0212 s0239 checked_s0212 checked_s0239
def s0241 : Stmt := (.while s0211 (.binary .lt .unsigned (.local "$lhs213") (.local "$rhs214")) ⟨"while@2856", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 117, 21, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 117, 21, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 117, 7, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 117, 58, []⟩⟩], [], []⟩ s0240)
theorem shell_s0241 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.while .skip (.binary .lt .unsigned (.local "$lhs213") (.local "$rhs214")) ⟨"while@2856", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 117, 21, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 117, 21, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 117, 7, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 117, 58, []⟩⟩], [], []⟩ .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get232, Lz4Contract.Frames.F16.get233, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
theorem checked_s0241 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0241 = .ok () :=
  while_ok program Lz4Contract.Frames.F16.frame 1 s0211 (.binary .lt .unsigned (.local "$lhs213") (.local "$rhs214")) ⟨"while@2856", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 117, 21, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 117, 21, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 117, 7, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 117, 58, []⟩⟩], [], []⟩ s0240 checked_s0211 checked_s0240 shell_s0241
def s0242 : Stmt := (.seq s0210 s0241)
theorem checked_s0242 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0242 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0210 s0241 checked_s0210 checked_s0241
def s0243 : Stmt := (.seq (.ite .skip (.boolNot (.local "closed@2835")) (.ret [(.lit (.bits .w32 5))]) .skip) (.seq (.assign "$assignmentRhs254" (.lit (.bits .w32 3))) (.assign "kind@1773" (.local "$assignmentRhs254"))))
theorem checked_s0243 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0243 = .ok () := by
  simp only [s0243, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get275, Lz4Contract.Frames.F16.get231, Lz4Contract.Frames.F16.get058]; all_goals decide +kernel
def s0244 : Stmt := (.seq s0242 s0243)
theorem checked_s0244 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0244 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0242 s0243 checked_s0242 checked_s0243
def s0245 : Stmt := (.seq s0209 s0244)
theorem checked_s0245 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0245 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0209 s0244 checked_s0209 checked_s0244
def s0246 : Stmt := (.seq (.assign "$equalityLeft255" (.local "c@1484")) (.assign "$equalityRight256" (.lit (.bits .w8 96))))
theorem checked_s0246 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0246 = .ok () := by
  simp only [s0246, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get276, Lz4Contract.Frames.F16.get277, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0247 : Stmt := (.seq (.seq (.assign "$initializer257" (.local "s@1319.ntok")) (.assign "scratch_start@3421" (.local "$initializer257"))) (.seq (.assign "$callArgument258" (.local "i@1393")) (.assign "$callArgument259" (.local "end@1289"))))
theorem checked_s0247 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0247 = .ok () := by
  simp only [s0247, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get280, Lz4Contract.Frames.F16.get281, Lz4Contract.Frames.F16.get278, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012, Lz4Contract.Frames.F16.get002, Lz4Contract.Frames.F16.get279]; all_goals decide +kernel
def s0248 : Stmt := (.assign "$callArgument260" (.local "scratch_start@3421"))
theorem checked_s0248 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0248 = .ok () := by
  simp only [s0248, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get282, Lz4Contract.Frames.F16.get279]; all_goals decide +kernel
def s0249 : Stmt := (.call ["$callResult261", "$callResult262"] "template_end" [(.buffer "b"), (.value (.local "$callArgument258")), (.value (.local "$callArgument259")), (.value (.local "$callArgument260")), (.buffer "toks")] ⟨"lexer.lsr", 141, 22, []⟩)
theorem tail_s0249 : callTail Lz4Contract.Frames.F16.frame fn_947 Lz4Contract.Frames.F13.frame ["$callResult261", "$callResult262"] [(.buffer "b"), (.value (.local "$callArgument258")), (.value (.local "$callArgument259")), (.value (.local "$callArgument260")), (.buffer "toks")] = .ok () := by decide +kernel
theorem checked_s0249 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0249 = .ok () :=
  (call_eq program Lz4Contract.Frames.F16.frame 1 ["$callResult261", "$callResult262"] "template_end" [(.buffer "b"), (.value (.local "$callArgument258")), (.value (.local "$callArgument259")), (.value (.local "$callArgument260")), (.buffer "toks")] ⟨"lexer.lsr", 141, 22, []⟩ fn_947 Lz4Contract.Frames.F13.frame Lz4Contract.Frames.F13.lookup Lz4Contract.Frames.F13.frame_eq).trans tail_s0249
def s0250 : Stmt := (.seq s0248 s0249)
theorem checked_s0250 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0250 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0248 s0249 checked_s0248 checked_s0249
def s0251 : Stmt := (.seq (.assign "$initializer263" (.local "$callResult261")) (.seq (.assign "$initializer264" (.local "$callResult262")) (.assign "template@3454.tag" (.local "$initializer263"))))
theorem checked_s0251 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0251 = .ok () := by
  simp only [s0251, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get283, Lz4Contract.Frames.F16.get284, Lz4Contract.Frames.F16.get285, Lz4Contract.Frames.F16.get286, Lz4Contract.Frames.F16.get287]; all_goals decide +kernel
def s0252 : Stmt := (.seq s0250 s0251)
theorem checked_s0252 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0252 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0250 s0251 checked_s0250 checked_s0251
def s0253 : Stmt := (.seq s0247 s0252)
theorem checked_s0253 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0253 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0247 s0252 checked_s0247 checked_s0252
def s0254 : Stmt := (.seq (.seq (.seq (.assign "template@3454.payload" (.local "$initializer264")) (.ite (.seq (.assign "$receiver265" (.local "template@3454.tag")) (.assign "$receiver266" (.local "template@3454.payload"))) (.boolNot (.local "$receiver265")) (.ret [(.lit (.bits .w32 6))]) .skip)) (.seq (.assign "$receiver267" (.local "template@3454.tag")) (.assign "$receiver268" (.local "template@3454.payload")))) (.seq (.seq (.guard (.local "$receiver267") ⟨"lexer.lsr", 145, 11, []⟩ "E_UNWRAP_NONE") (.assign "$assignmentRhs269" (.local "$receiver268"))) (.seq (.assign "i@1393" (.local "$assignmentRhs269")) (.seq (.assign "$assignmentRhs270" (.lit (.bits .w32 4))) (.assign "kind@1773" (.local "$assignmentRhs270"))))))
theorem checked_s0254 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0254 = .ok () := by
  simp only [s0254, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get293, Lz4Contract.Frames.F16.get294, Lz4Contract.Frames.F16.get286, Lz4Contract.Frames.F16.get289, Lz4Contract.Frames.F16.get290, Lz4Contract.Frames.F16.get291, Lz4Contract.Frames.F16.get292, Lz4Contract.Frames.F16.get012, Lz4Contract.Frames.F16.get058, Lz4Contract.Frames.F16.get288, Lz4Contract.Frames.F16.get287]; all_goals decide +kernel
def s0255 : Stmt := (.seq s0253 s0254)
theorem checked_s0255 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0255 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0253 s0254 checked_s0253 checked_s0254
def s0256 : Stmt := (.seq (.assign "$equalityLeft271" (.local "c@1484")) (.assign "$equalityRight272" (.lit (.bits .w8 35))))
theorem checked_s0256 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0256 = .ok () := by
  simp only [s0256, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get295, Lz4Contract.Frames.F16.get296, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0257 : Stmt := (.seq (.seq (.assign "$compoundPlace273" (.local "i@1393")) (.assign "$assignmentRhs274" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace273") (.local "$assignmentRhs274") (0) (9007199254740991)) ⟨"lexer.lsr", 148, 7, []⟩ "E_OVERFLOW") (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace273") (.local "$assignmentRhs274")))))
theorem checked_s0257 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0257 = .ok () := by
  simp only [s0257, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get298, Lz4Contract.Frames.F16.get297, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0258 : Stmt := (.seq (.assign "$lhs275" (.local "i@1393")) (.assign "$rhs276" (.local "end@1289")))
theorem checked_s0258 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0258 = .ok () := by
  simp only [s0258, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get299, Lz4Contract.Frames.F16.get300, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0259 : Stmt := (.assign "$shortCircuitLeft277" (.binary .lt .unsigned (.local "$lhs275") (.local "$rhs276")))
theorem checked_s0259 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0259 = .ok () := by
  simp only [s0259, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get299, Lz4Contract.Frames.F16.get300, Lz4Contract.Frames.F16.get301]; all_goals decide +kernel
def s0260 : Stmt := (.assign "$shortCircuitResult278" (.local "$shortCircuitLeft277"))
theorem checked_s0260 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0260 = .ok () := by
  simp only [s0260, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get301, Lz4Contract.Frames.F16.get302]; all_goals decide +kernel
def s0261 : Stmt := .skip
theorem checked_s0261 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0261 = .ok () := by
  simp only [s0261, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0262 : Stmt := (.seq (.seq (.seq (.assign "$index279" (.local "i@1393")) (.guard (.binary .lt .unsigned (.local "$index279") (.len "b")) ⟨"lexer.lsr", 149, 28, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField280" "b" (.local "$index279") "value" (.guard ⟨"lexer.lsr", 149, 28, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$eagerPredicateArgument281" (.local "$loadField280")))) (.seq (.seq (.fact ⟨"eager predicate expansion: f065771e86ab", (.lit (.bool true)), .source, ⟨"scan.lsr", 15, 4, ["hex at ⟨\"lexer.lsr\", 149, 24, []⟩"]⟩⟩) (.assign "$eagerPredicateArgument282" (.local "$eagerPredicateArgument281"))) (.seq (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["hex at ⟨\"lexer.lsr\", 149, 24, []⟩", "digit at ⟨\"scan.lsr\", 16, 3, [\"hex at ⟨\\\"lexer.lsr\\\", 149, 24, []⟩\"]⟩"]⟩⟩) (.seq (.assign "$lhs283" (.local "$eagerPredicateArgument282")) (.assign "$rhs284" (.lit (.bits .w8 48)))))))
theorem checked_s0262 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0262 = .ok () := by
  simp only [s0262, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get305, Lz4Contract.Frames.F16.get306, Lz4Contract.Frames.F16.get303, Lz4Contract.Frames.F16.get307, Lz4Contract.Frames.F16.get304, Lz4Contract.Frames.F16.get308, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0263 : Stmt := (.seq (.seq (.assign "$shortCircuitLeft285" (.binary .ge .unsigned (.local "$lhs283") (.local "$rhs284"))) (.assign "$shortCircuitResult286" (.local "$shortCircuitLeft285"))) (.seq (.ite .skip (.local "$shortCircuitLeft285") (.seq (.assign "$lhs287" (.local "$eagerPredicateArgument282")) (.seq (.assign "$rhs288" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult286" (.binary .le .unsigned (.local "$lhs287") (.local "$rhs288"))))) .skip) (.seq (.assign "$shortCircuitLeft289" (.local "$shortCircuitResult286")) (.assign "$shortCircuitResult290" (.local "$shortCircuitLeft289")))))
theorem checked_s0263 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0263 = .ok () := by
  simp only [s0263, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get306, Lz4Contract.Frames.F16.get307, Lz4Contract.Frames.F16.get311, Lz4Contract.Frames.F16.get308, Lz4Contract.Frames.F16.get312, Lz4Contract.Frames.F16.get309, Lz4Contract.Frames.F16.get313, Lz4Contract.Frames.F16.get310, Lz4Contract.Frames.F16.get314]; all_goals decide +kernel
def s0264 : Stmt := (.seq (.ite .skip (.local "$shortCircuitLeft289") .skip (.seq (.seq (.assign "$lhs291" (.local "$eagerPredicateArgument281")) (.seq (.assign "$rhs292" (.lit (.bits .w8 65))) (.assign "$shortCircuitLeft293" (.binary .ge .unsigned (.local "$lhs291") (.local "$rhs292"))))) (.seq (.assign "$shortCircuitResult294" (.local "$shortCircuitLeft293")) (.seq (.ite .skip (.local "$shortCircuitLeft293") (.seq (.assign "$lhs295" (.local "$eagerPredicateArgument281")) (.seq (.assign "$rhs296" (.lit (.bits .w8 70))) (.assign "$shortCircuitResult294" (.binary .le .unsigned (.local "$lhs295") (.local "$rhs296"))))) .skip) (.assign "$shortCircuitResult290" (.local "$shortCircuitResult294")))))) (.assign "$shortCircuitLeft297" (.local "$shortCircuitResult290")))
theorem checked_s0264 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0264 = .ok () := by
  simp only [s0264, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get305, Lz4Contract.Frames.F16.get315, Lz4Contract.Frames.F16.get319, Lz4Contract.Frames.F16.get316, Lz4Contract.Frames.F16.get320, Lz4Contract.Frames.F16.get313, Lz4Contract.Frames.F16.get317, Lz4Contract.Frames.F16.get321, Lz4Contract.Frames.F16.get314, Lz4Contract.Frames.F16.get318]; all_goals decide +kernel
def s0265 : Stmt := (.seq (.assign "$shortCircuitResult298" (.local "$shortCircuitLeft297")) (.seq (.ite .skip (.local "$shortCircuitLeft297") .skip (.seq (.seq (.assign "$lhs299" (.local "$eagerPredicateArgument281")) (.seq (.assign "$rhs300" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft301" (.binary .ge .unsigned (.local "$lhs299") (.local "$rhs300"))))) (.seq (.assign "$shortCircuitResult302" (.local "$shortCircuitLeft301")) (.seq (.ite .skip (.local "$shortCircuitLeft301") (.seq (.assign "$lhs303" (.local "$eagerPredicateArgument281")) (.seq (.assign "$rhs304" (.lit (.bits .w8 102))) (.assign "$shortCircuitResult302" (.binary .le .unsigned (.local "$lhs303") (.local "$rhs304"))))) .skip) (.assign "$shortCircuitResult298" (.local "$shortCircuitResult302")))))) (.assign "$shortCircuitResult278" (.local "$shortCircuitResult298"))))
theorem checked_s0265 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0265 = .ok () := by
  simp only [s0265, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get305, Lz4Contract.Frames.F16.get323, Lz4Contract.Frames.F16.get327, Lz4Contract.Frames.F16.get324, Lz4Contract.Frames.F16.get328, Lz4Contract.Frames.F16.get321, Lz4Contract.Frames.F16.get325, Lz4Contract.Frames.F16.get302, Lz4Contract.Frames.F16.get322, Lz4Contract.Frames.F16.get326]; all_goals decide +kernel
def s0266 : Stmt := (.seq s0264 s0265)
theorem checked_s0266 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0266 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0264 s0265 checked_s0264 checked_s0265
def s0267 : Stmt := (.seq s0263 s0266)
theorem checked_s0267 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0267 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0263 s0266 checked_s0263 checked_s0266
def s0268 : Stmt := (.seq s0262 s0267)
theorem checked_s0268 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0268 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0262 s0267 checked_s0262 checked_s0267
def s0269 : Stmt := .skip
theorem checked_s0269 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0269 = .ok () := by
  simp only [s0269, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0270 : Stmt := (.ite s0261 (.local "$shortCircuitLeft277") s0268 s0269)
theorem shell_s0270 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft277") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get301]; all_goals decide +kernel
theorem checked_s0270 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0270 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0261 (.local "$shortCircuitLeft277") s0268 s0269 checked_s0261 checked_s0268 checked_s0269 shell_s0270
def s0271 : Stmt := (.seq s0260 s0270)
theorem checked_s0271 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0271 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0260 s0270 checked_s0260 checked_s0270
def s0272 : Stmt := (.seq s0259 s0271)
theorem checked_s0272 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0272 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0259 s0271 checked_s0259 checked_s0271
def s0273 : Stmt := (.seq s0258 s0272)
theorem checked_s0273 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0273 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0258 s0272 checked_s0258 checked_s0272
def s0274 : Stmt := (.seq (.seq (.assign "$compoundPlace305" (.local "i@1393")) (.assign "$assignmentRhs306" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace305") (.local "$assignmentRhs306") (0) (9007199254740991)) ⟨"lexer.lsr", 150, 9, []⟩ "E_OVERFLOW") (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace305") (.local "$assignmentRhs306")))))
theorem checked_s0274 : checkStmt program Lz4Contract.Frames.F16.frame 2 s0274 = .ok () := by
  simp only [s0274, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get330, Lz4Contract.Frames.F16.get329, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0275 : Stmt := (.while s0273 (.local "$shortCircuitResult278") ⟨"while@3651", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 149, 34, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 149, 34, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 149, 7, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 149, 71, []⟩⟩], [], []⟩ s0274)
theorem shell_s0275 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.while .skip (.local "$shortCircuitResult278") ⟨"while@3651", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 149, 34, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 149, 34, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 149, 7, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 149, 71, []⟩⟩], [], []⟩ .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get302, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
theorem checked_s0275 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0275 = .ok () :=
  while_ok program Lz4Contract.Frames.F16.frame 1 s0273 (.local "$shortCircuitResult278") ⟨"while@3651", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 149, 34, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 149, 34, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 149, 7, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 149, 71, []⟩⟩], [], []⟩ s0274 checked_s0273 checked_s0274 shell_s0275
def s0276 : Stmt := (.assign "$lhs307" (.local "i@1393"))
theorem checked_s0276 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0276 = .ok () := by
  simp only [s0276, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get331, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0277 : Stmt := (.seq s0275 s0276)
theorem checked_s0277 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0277 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0275 s0276 checked_s0275 checked_s0276
def s0278 : Stmt := (.seq (.assign "$rhs308" (.local "begin@1610")) (.guard (.safe .sub .unsigned (.local "$lhs307") (.local "$rhs308") (0) (9007199254740991)) ⟨"lexer.lsr", 152, 19, []⟩ "E_OVERFLOW"))
theorem checked_s0278 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0278 = .ok () := by
  simp only [s0278, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get331, Lz4Contract.Frames.F16.get332, Lz4Contract.Frames.F16.get039]; all_goals decide +kernel
def s0279 : Stmt := (.seq s0277 s0278)
theorem checked_s0279 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0279 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0277 s0278 checked_s0277 checked_s0278
def s0280 : Stmt := (.seq s0257 s0279)
theorem checked_s0280 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0280 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0257 s0279 checked_s0257 checked_s0279
def s0281 : Stmt := (.seq (.seq (.assign "$lhs309" (.binary .sub .unsigned (.local "$lhs307") (.local "$rhs308"))) (.assign "$rhs310" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .sub .unsigned (.local "$lhs309") (.local "$rhs310") (0) (9007199254740991)) ⟨"lexer.lsr", 152, 19, []⟩ "E_OVERFLOW") (.assign "$initializer311" (.binary .sub .unsigned (.local "$lhs309") (.local "$rhs310")))))
theorem checked_s0281 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0281 = .ok () := by
  simp only [s0281, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get335, Lz4Contract.Frames.F16.get331, Lz4Contract.Frames.F16.get333, Lz4Contract.Frames.F16.get332, Lz4Contract.Frames.F16.get334]; all_goals decide +kernel
def s0282 : Stmt := (.assign "count@3768" (.local "$initializer311"))
theorem checked_s0282 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0282 = .ok () := by
  simp only [s0282, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get335, Lz4Contract.Frames.F16.get336]; all_goals decide +kernel
def s0283 : Stmt := (.seq (.seq (.assign "$equalityLeft312" (.local "count@3768")) (.assign "$equalityRight313" (.lit (.bits .w64 3)))) (.seq (.assign "$shortCircuitLeft314" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft312") (.local "$equalityRight313")))) (.assign "$shortCircuitResult315" (.local "$shortCircuitLeft314"))))
theorem checked_s0283 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0283 = .ok () := by
  simp only [s0283, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get337, Lz4Contract.Frames.F16.get338, Lz4Contract.Frames.F16.get339, Lz4Contract.Frames.F16.get340, Lz4Contract.Frames.F16.get336]; all_goals decide +kernel
def s0284 : Stmt := (.seq (.seq (.ite .skip (.local "$shortCircuitLeft314") .skip (.seq (.assign "$equalityLeft316" (.local "count@3768")) (.seq (.assign "$equalityRight317" (.lit (.bits .w64 4))) (.assign "$shortCircuitResult315" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft316") (.local "$equalityRight317"))))))) (.assign "$shortCircuitLeft318" (.local "$shortCircuitResult315"))) (.seq (.assign "$shortCircuitResult319" (.local "$shortCircuitLeft318")) (.ite .skip (.local "$shortCircuitLeft318") .skip (.seq (.assign "$equalityLeft320" (.local "count@3768")) (.seq (.assign "$equalityRight321" (.lit (.bits .w64 6))) (.assign "$shortCircuitResult319" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft320") (.local "$equalityRight321")))))))))
theorem checked_s0284 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0284 = .ok () := by
  simp only [s0284, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get341, Lz4Contract.Frames.F16.get345, Lz4Contract.Frames.F16.get342, Lz4Contract.Frames.F16.get346, Lz4Contract.Frames.F16.get339, Lz4Contract.Frames.F16.get343, Lz4Contract.Frames.F16.get340, Lz4Contract.Frames.F16.get344, Lz4Contract.Frames.F16.get336]; all_goals decide +kernel
def s0285 : Stmt := (.seq s0283 s0284)
theorem checked_s0285 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0285 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0283 s0284 checked_s0283 checked_s0284
def s0286 : Stmt := (.seq (.seq (.assign "$shortCircuitLeft322" (.local "$shortCircuitResult319")) (.assign "$shortCircuitResult323" (.local "$shortCircuitLeft322"))) (.seq (.ite .skip (.local "$shortCircuitLeft322") .skip (.seq (.assign "$equalityLeft324" (.local "count@3768")) (.seq (.assign "$equalityRight325" (.lit (.bits .w64 8))) (.assign "$shortCircuitResult323" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft324") (.local "$equalityRight325"))))))) (.assign "$shortCircuitLeft326" (.local "$shortCircuitResult323"))))
theorem checked_s0286 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0286 = .ok () := by
  simp only [s0286, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get349, Lz4Contract.Frames.F16.get350, Lz4Contract.Frames.F16.get347, Lz4Contract.Frames.F16.get351, Lz4Contract.Frames.F16.get344, Lz4Contract.Frames.F16.get348, Lz4Contract.Frames.F16.get336]; all_goals decide +kernel
def s0287 : Stmt := (.assign "$shortCircuitResult327" (.local "$shortCircuitLeft326"))
theorem checked_s0287 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0287 = .ok () := by
  simp only [s0287, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get351, Lz4Contract.Frames.F16.get352]; all_goals decide +kernel
def s0288 : Stmt := .skip
theorem checked_s0288 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0288 = .ok () := by
  simp only [s0288, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0289 : Stmt := (.assign "$callArgument328" (.local "i@1393"))
theorem checked_s0289 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0289 = .ok () := by
  simp only [s0289, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get353, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0290 : Stmt := (.call ["$callResult329"] "at" [(.buffer "b"), (.value (.local "$callArgument328"))] ⟨"lexer.lsr", 153, 76, []⟩)
theorem tail_s0290 : callTail Lz4Contract.Frames.F16.frame fn_944 Lz4Contract.Frames.F02.frame ["$callResult329"] [(.buffer "b"), (.value (.local "$callArgument328"))] = .ok () := by decide +kernel
theorem checked_s0290 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0290 = .ok () :=
  (call_eq program Lz4Contract.Frames.F16.frame 1 ["$callResult329"] "at" [(.buffer "b"), (.value (.local "$callArgument328"))] ⟨"lexer.lsr", 153, 76, []⟩ fn_944 Lz4Contract.Frames.F02.frame Lz4Contract.Frames.F02.lookup Lz4Contract.Frames.F02.frame_eq).trans tail_s0290
def s0291 : Stmt := (.seq s0289 s0290)
theorem checked_s0291 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0291 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0289 s0290 checked_s0289 checked_s0290
def s0292 : Stmt := (.seq (.assign "$eagerPredicateArgument330" (.local "$callResult329")) (.seq (.fact ⟨"eager predicate expansion: b0abd71ed059", (.lit (.bool true)), .source, ⟨"scan.lsr", 25, 4, ["word at ⟨\"lexer.lsr\", 153, 71, []⟩"]⟩⟩) (.assign "$eagerPredicateArgument331" (.local "$eagerPredicateArgument330"))))
theorem checked_s0292 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0292 = .ok () := by
  simp only [s0292, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get354, Lz4Contract.Frames.F16.get355, Lz4Contract.Frames.F16.get356]; all_goals decide +kernel
def s0293 : Stmt := (.seq s0291 s0292)
theorem checked_s0293 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0293 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0291 s0292 checked_s0291 checked_s0292
def s0294 : Stmt := (.seq (.seq (.fact ⟨"eager predicate expansion: a3fc2b4958a8", (.lit (.bool true)), .source, ⟨"scan.lsr", 5, 4, ["word at ⟨\"lexer.lsr\", 153, 71, []⟩", "letter at ⟨\"scan.lsr\", 26, 3, [\"word at ⟨\\\"lexer.lsr\\\", 153, 71, []⟩\"]⟩"]⟩⟩) (.assign "$lhs332" (.local "$eagerPredicateArgument331"))) (.seq (.assign "$rhs333" (.lit (.bits .w8 65))) (.seq (.assign "$shortCircuitLeft334" (.binary .ge .unsigned (.local "$lhs332") (.local "$rhs333"))) (.assign "$shortCircuitResult335" (.local "$shortCircuitLeft334")))))
theorem checked_s0294 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0294 = .ok () := by
  simp only [s0294, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get356, Lz4Contract.Frames.F16.get357, Lz4Contract.Frames.F16.get358, Lz4Contract.Frames.F16.get359, Lz4Contract.Frames.F16.get360]; all_goals decide +kernel
def s0295 : Stmt := (.seq s0293 s0294)
theorem checked_s0295 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0295 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0293 s0294 checked_s0293 checked_s0294
def s0296 : Stmt := (.seq (.ite .skip (.local "$shortCircuitLeft334") (.seq (.assign "$lhs336" (.local "$eagerPredicateArgument331")) (.seq (.assign "$rhs337" (.lit (.bits .w8 90))) (.assign "$shortCircuitResult335" (.binary .le .unsigned (.local "$lhs336") (.local "$rhs337"))))) .skip) (.assign "$shortCircuitLeft338" (.local "$shortCircuitResult335")))
theorem checked_s0296 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0296 = .ok () := by
  simp only [s0296, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get356, Lz4Contract.Frames.F16.get361, Lz4Contract.Frames.F16.get362, Lz4Contract.Frames.F16.get359, Lz4Contract.Frames.F16.get363, Lz4Contract.Frames.F16.get360]; all_goals decide +kernel
def s0297 : Stmt := (.seq (.assign "$shortCircuitResult339" (.local "$shortCircuitLeft338")) (.seq (.ite .skip (.local "$shortCircuitLeft338") .skip (.seq (.seq (.assign "$lhs340" (.local "$eagerPredicateArgument331")) (.seq (.assign "$rhs341" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft342" (.binary .ge .unsigned (.local "$lhs340") (.local "$rhs341"))))) (.seq (.assign "$shortCircuitResult343" (.local "$shortCircuitLeft342")) (.seq (.ite .skip (.local "$shortCircuitLeft342") (.seq (.assign "$lhs344" (.local "$eagerPredicateArgument331")) (.seq (.assign "$rhs345" (.lit (.bits .w8 122))) (.assign "$shortCircuitResult343" (.binary .le .unsigned (.local "$lhs344") (.local "$rhs345"))))) .skip) (.assign "$shortCircuitResult339" (.local "$shortCircuitResult343")))))) (.assign "$shortCircuitLeft346" (.local "$shortCircuitResult339"))))
theorem checked_s0297 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0297 = .ok () := by
  simp only [s0297, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get356, Lz4Contract.Frames.F16.get365, Lz4Contract.Frames.F16.get369, Lz4Contract.Frames.F16.get366, Lz4Contract.Frames.F16.get370, Lz4Contract.Frames.F16.get363, Lz4Contract.Frames.F16.get367, Lz4Contract.Frames.F16.get371, Lz4Contract.Frames.F16.get364, Lz4Contract.Frames.F16.get368]; all_goals decide +kernel
def s0298 : Stmt := (.seq s0296 s0297)
theorem checked_s0298 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0298 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0296 s0297 checked_s0296 checked_s0297
def s0299 : Stmt := (.assign "$shortCircuitResult347" (.local "$shortCircuitLeft346"))
theorem checked_s0299 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0299 = .ok () := by
  simp only [s0299, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get371, Lz4Contract.Frames.F16.get372]; all_goals decide +kernel
def s0300 : Stmt := (.ite .skip (.local "$shortCircuitLeft346") .skip (.seq (.seq (.seq (.assign "$eagerPredicateArgument348" (.local "$eagerPredicateArgument330")) (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["word at ⟨\"lexer.lsr\", 153, 71, []⟩", "digit at ⟨\"scan.lsr\", 26, 16, [\"word at ⟨\\\"lexer.lsr\\\", 153, 71, []⟩\"]⟩"]⟩⟩)) (.seq (.assign "$lhs349" (.local "$eagerPredicateArgument348")) (.assign "$rhs350" (.lit (.bits .w8 48))))) (.seq (.seq (.assign "$shortCircuitLeft351" (.binary .ge .unsigned (.local "$lhs349") (.local "$rhs350"))) (.assign "$shortCircuitResult352" (.local "$shortCircuitLeft351"))) (.seq (.ite .skip (.local "$shortCircuitLeft351") (.seq (.assign "$lhs353" (.local "$eagerPredicateArgument348")) (.seq (.assign "$rhs354" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult352" (.binary .le .unsigned (.local "$lhs353") (.local "$rhs354"))))) .skip) (.assign "$shortCircuitResult347" (.local "$shortCircuitResult352"))))))
theorem checked_s0300 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0300 = .ok () := by
  simp only [s0300, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get355, Lz4Contract.Frames.F16.get373, Lz4Contract.Frames.F16.get374, Lz4Contract.Frames.F16.get378, Lz4Contract.Frames.F16.get375, Lz4Contract.Frames.F16.get379, Lz4Contract.Frames.F16.get371, Lz4Contract.Frames.F16.get376, Lz4Contract.Frames.F16.get372, Lz4Contract.Frames.F16.get377]; all_goals decide +kernel
def s0301 : Stmt := (.assign "$shortCircuitLeft355" (.local "$shortCircuitResult347"))
theorem checked_s0301 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0301 = .ok () := by
  simp only [s0301, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get380, Lz4Contract.Frames.F16.get372]; all_goals decide +kernel
def s0302 : Stmt := (.seq s0300 s0301)
theorem checked_s0302 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0302 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0300 s0301 checked_s0300 checked_s0301
def s0303 : Stmt := (.seq s0299 s0302)
theorem checked_s0303 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0303 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0299 s0302 checked_s0299 checked_s0302
def s0304 : Stmt := (.seq (.assign "$shortCircuitResult356" (.local "$shortCircuitLeft355")) (.seq (.ite .skip (.local "$shortCircuitLeft355") .skip (.seq (.assign "$equalityLeft357" (.local "$eagerPredicateArgument330")) (.seq (.assign "$equalityRight358" (.lit (.bits .w8 95))) (.assign "$shortCircuitResult356" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft357") (.local "$equalityRight358"))))))) (.assign "$shortCircuitResult327" (.boolNot (.local "$shortCircuitResult356")))))
theorem checked_s0304 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0304 = .ok () := by
  simp only [s0304, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get355, Lz4Contract.Frames.F16.get382, Lz4Contract.Frames.F16.get383, Lz4Contract.Frames.F16.get380, Lz4Contract.Frames.F16.get352, Lz4Contract.Frames.F16.get381]; all_goals decide +kernel
def s0305 : Stmt := (.seq s0303 s0304)
theorem checked_s0305 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0305 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0303 s0304 checked_s0303 checked_s0304
def s0306 : Stmt := (.seq s0298 s0305)
theorem checked_s0306 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0306 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0298 s0305 checked_s0298 checked_s0305
def s0307 : Stmt := (.seq s0295 s0306)
theorem checked_s0307 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0307 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0295 s0306 checked_s0295 checked_s0306
def s0308 : Stmt := .skip
theorem checked_s0308 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0308 = .ok () := by
  simp only [s0308, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0309 : Stmt := (.ite s0288 (.local "$shortCircuitLeft326") s0307 s0308)
theorem shell_s0309 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft326") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get351]; all_goals decide +kernel
theorem checked_s0309 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0309 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0288 (.local "$shortCircuitLeft326") s0307 s0308 checked_s0288 checked_s0307 checked_s0308 shell_s0309
def s0310 : Stmt := (.seq s0287 s0309)
theorem checked_s0310 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0310 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0287 s0309 checked_s0287 checked_s0309
def s0311 : Stmt := (.assign "$shortCircuitLeft359" (.local "$shortCircuitResult327"))
theorem checked_s0311 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0311 = .ok () := by
  simp only [s0311, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get384, Lz4Contract.Frames.F16.get352]; all_goals decide +kernel
def s0312 : Stmt := (.assign "$shortCircuitResult360" (.local "$shortCircuitLeft359"))
theorem checked_s0312 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0312 = .ok () := by
  simp only [s0312, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get384, Lz4Contract.Frames.F16.get385]; all_goals decide +kernel
def s0313 : Stmt := .skip
theorem checked_s0313 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0313 = .ok () := by
  simp only [s0313, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0314 : Stmt := (.assign "$callArgument361" (.local "i@1393"))
theorem checked_s0314 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0314 = .ok () := by
  simp only [s0314, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get386, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0315 : Stmt := (.call ["$callResult362"] "at" [(.buffer "b"), (.value (.local "$callArgument361"))] ⟨"lexer.lsr", 153, 89, []⟩)
theorem tail_s0315 : callTail Lz4Contract.Frames.F16.frame fn_944 Lz4Contract.Frames.F02.frame ["$callResult362"] [(.buffer "b"), (.value (.local "$callArgument361"))] = .ok () := by decide +kernel
theorem checked_s0315 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0315 = .ok () :=
  (call_eq program Lz4Contract.Frames.F16.frame 1 ["$callResult362"] "at" [(.buffer "b"), (.value (.local "$callArgument361"))] ⟨"lexer.lsr", 153, 89, []⟩ fn_944 Lz4Contract.Frames.F02.frame Lz4Contract.Frames.F02.lookup Lz4Contract.Frames.F02.frame_eq).trans tail_s0315
def s0316 : Stmt := (.seq s0314 s0315)
theorem checked_s0316 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0316 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0314 s0315 checked_s0314 checked_s0315
def s0317 : Stmt := (.seq (.assign "$equalityLeft363" (.local "$callResult362")) (.seq (.assign "$equalityRight364" (.lit (.bits .w8 45))) (.assign "$shortCircuitResult360" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft363") (.local "$equalityRight364")))))))
theorem checked_s0317 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0317 = .ok () := by
  simp only [s0317, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get387, Lz4Contract.Frames.F16.get388, Lz4Contract.Frames.F16.get389, Lz4Contract.Frames.F16.get385]; all_goals decide +kernel
def s0318 : Stmt := (.seq s0316 s0317)
theorem checked_s0318 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0318 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0316 s0317 checked_s0316 checked_s0317
def s0319 : Stmt := .skip
theorem checked_s0319 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0319 = .ok () := by
  simp only [s0319, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0320 : Stmt := (.ite s0313 (.local "$shortCircuitLeft359") s0318 s0319)
theorem shell_s0320 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitLeft359") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get384]; all_goals decide +kernel
theorem checked_s0320 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0320 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0313 (.local "$shortCircuitLeft359") s0318 s0319 checked_s0313 checked_s0318 checked_s0319 shell_s0320
def s0321 : Stmt := (.seq s0312 s0320)
theorem checked_s0321 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0321 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0312 s0320 checked_s0312 checked_s0320
def s0322 : Stmt := (.seq s0311 s0321)
theorem checked_s0322 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0322 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0311 s0321 checked_s0311 checked_s0321
def s0323 : Stmt := (.seq s0310 s0322)
theorem checked_s0323 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0323 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0310 s0322 checked_s0310 checked_s0322
def s0324 : Stmt := (.seq s0286 s0323)
theorem checked_s0324 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0324 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0286 s0323 checked_s0286 checked_s0323
def s0325 : Stmt := (.seq s0285 s0324)
theorem checked_s0325 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0325 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0285 s0324 checked_s0285 checked_s0324
def s0326 : Stmt := (.ret [(.lit (.bits .w32 7))])
theorem checked_s0326 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0326 = .ok () := by
  simp only [s0326, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0327 : Stmt := .skip
theorem checked_s0327 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0327 = .ok () := by
  simp only [s0327, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0328 : Stmt := (.ite s0325 (.boolNot (.local "$shortCircuitResult360")) s0326 s0327)
theorem shell_s0328 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.boolNot (.local "$shortCircuitResult360")) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get385]; all_goals decide +kernel
theorem checked_s0328 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0328 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0325 (.boolNot (.local "$shortCircuitResult360")) s0326 s0327 checked_s0325 checked_s0326 checked_s0327 shell_s0328
def s0329 : Stmt := (.seq s0282 s0328)
theorem checked_s0329 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0329 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0282 s0328 checked_s0282 checked_s0328
def s0330 : Stmt := (.seq (.assign "$assignmentRhs365" (.lit (.bits .w32 5))) (.assign "kind@1773" (.local "$assignmentRhs365")))
theorem checked_s0330 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0330 = .ok () := by
  simp only [s0330, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get390, Lz4Contract.Frames.F16.get058]; all_goals decide +kernel
def s0331 : Stmt := (.seq s0329 s0330)
theorem checked_s0331 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0331 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0329 s0330 checked_s0329 checked_s0330
def s0332 : Stmt := (.seq s0281 s0331)
theorem checked_s0332 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0332 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0281 s0331 checked_s0281 checked_s0331
def s0333 : Stmt := (.seq s0280 s0332)
theorem checked_s0333 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0333 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0280 s0332 checked_s0280 checked_s0332
def s0334 : Stmt := (.assign "$callArgument366" (.local "c@1484"))
theorem checked_s0334 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0334 = .ok () := by
  simp only [s0334, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get391, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0335 : Stmt := (.ite (.seq (.seq (.assign "$lhs368" (.local "i@1393")) (.assign "$rhs369" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$lhs368") (.local "$rhs369") (0) (9007199254740991)) ⟨"lexer.lsr", 158, 26, []⟩ "E_OVERFLOW") (.seq (.assign "$lhs370" (.binary .add .unsigned (.local "$lhs368") (.local "$rhs369"))) (.assign "$rhs371" (.local "end@1289"))))) (.binary .lt .unsigned (.local "$lhs370") (.local "$rhs371")) (.seq (.seq (.assign "$lhs372" (.local "i@1393")) (.seq (.assign "$rhs373" (.lit (.bits .w64 1))) (.guard (.safe .add .unsigned (.local "$lhs372") (.local "$rhs373") (0) (9007199254740991)) ⟨"lexer.lsr", 159, 11, []⟩ "E_OVERFLOW"))) (.seq (.seq (.assign "$index374" (.binary .add .unsigned (.local "$lhs372") (.local "$rhs373"))) (.guard (.binary .lt .unsigned (.local "$index374") (.len "b")) ⟨"lexer.lsr", 159, 9, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.load "$loadField375" "b" (.local "$index374") "value" (.guard ⟨"lexer.lsr", 159, 9, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$ifResult367" (.local "$loadField375"))))) (.assign "$ifResult367" (.lit (.bits .w8 0))))
theorem checked_s0335 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0335 = .ok () := by
  simp only [s0335, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get392, Lz4Contract.Frames.F16.get399, Lz4Contract.Frames.F16.get393, Lz4Contract.Frames.F16.get395, Lz4Contract.Frames.F16.get397, Lz4Contract.Frames.F16.get400, Lz4Contract.Frames.F16.get394, Lz4Contract.Frames.F16.get396, Lz4Contract.Frames.F16.get398, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0336 : Stmt := (.assign "$callArgument376" (.local "$ifResult367"))
theorem checked_s0336 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0336 = .ok () := by
  simp only [s0336, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get401, Lz4Contract.Frames.F16.get392]; all_goals decide +kernel
def s0337 : Stmt := (.seq s0335 s0336)
theorem checked_s0337 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0337 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0335 s0336 checked_s0335 checked_s0336
def s0338 : Stmt := (.seq s0334 s0337)
theorem checked_s0338 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0338 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0334 s0337 checked_s0334 checked_s0337
def s0339 : Stmt := (.call ["$callResult377"] "punct" [(.value (.local "$callArgument366")), (.value (.local "$callArgument376"))] ⟨"lexer.lsr", 158, 14, []⟩)
theorem tail_s0339 : callTail Lz4Contract.Frames.F16.frame fn_951 Lz4Contract.Frames.F15.frame ["$callResult377"] [(.value (.local "$callArgument366")), (.value (.local "$callArgument376"))] = .ok () := by decide +kernel
theorem checked_s0339 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0339 = .ok () :=
  (call_eq program Lz4Contract.Frames.F16.frame 1 ["$callResult377"] "punct" [(.value (.local "$callArgument366")), (.value (.local "$callArgument376"))] ⟨"lexer.lsr", 158, 14, []⟩ fn_951 Lz4Contract.Frames.F15.frame Lz4Contract.Frames.F15.lookup Lz4Contract.Frames.F15.frame_eq).trans tail_s0339
def s0340 : Stmt := (.assign "$assignmentRhs378" (.local "$callResult377"))
theorem checked_s0340 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0340 = .ok () := by
  simp only [s0340, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get403, Lz4Contract.Frames.F16.get402]; all_goals decide +kernel
def s0341 : Stmt := (.seq s0339 s0340)
theorem checked_s0341 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0341 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0339 s0340 checked_s0339 checked_s0340
def s0342 : Stmt := (.seq (.assign "kind@1773" (.local "$assignmentRhs378")) (.ite (.seq (.assign "$equalityLeft379" (.local "kind@1773")) (.assign "$equalityRight380" (.lit (.bits .w32 0)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft379") (.local "$equalityRight380"))) (.ret [(.lit (.bits .w32 7))]) .skip))
theorem checked_s0342 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0342 = .ok () := by
  simp only [s0342, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get403, Lz4Contract.Frames.F16.get404, Lz4Contract.Frames.F16.get405, Lz4Contract.Frames.F16.get058]; all_goals decide +kernel
def s0343 : Stmt := (.seq s0341 s0342)
theorem checked_s0343 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0343 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0341 s0342 checked_s0341 checked_s0342
def s0344 : Stmt := (.seq s0338 s0343)
theorem checked_s0344 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0344 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0338 s0343 checked_s0338 checked_s0343
def s0345 : Stmt := (.seq (.assign "$compoundPlace381" (.local "i@1393")) (.seq (.ite (.seq (.assign "$lhs383" (.local "kind@1773")) (.assign "$rhs384" (.lit (.bits .w32 22)))) (.binary .le .unsigned (.local "$lhs383") (.local "$rhs384")) (.assign "$ifResult382" (.lit (.bits .w64 2))) (.assign "$ifResult382" (.lit (.bits .w64 1)))) (.assign "$assignmentRhs385" (.local "$ifResult382"))))
theorem checked_s0345 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0345 = .ok () := by
  simp only [s0345, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get410, Lz4Contract.Frames.F16.get406, Lz4Contract.Frames.F16.get407, Lz4Contract.Frames.F16.get408, Lz4Contract.Frames.F16.get409, Lz4Contract.Frames.F16.get012, Lz4Contract.Frames.F16.get058]; all_goals decide +kernel
def s0346 : Stmt := (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace381") (.local "$assignmentRhs385") (0) (9007199254740991)) ⟨"lexer.lsr", 166, 7, []⟩ "E_OVERFLOW") (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace381") (.local "$assignmentRhs385"))))
theorem checked_s0346 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0346 = .ok () := by
  simp only [s0346, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get410, Lz4Contract.Frames.F16.get406, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
def s0347 : Stmt := (.seq (.seq (.assign "$equalityLeft386" (.local "c@1484")) (.assign "$equalityRight387" (.lit (.bits .w8 40)))) (.seq (.assign "$shortCircuitLeft388" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft386") (.local "$equalityRight387")))) (.assign "$shortCircuitResult389" (.local "$shortCircuitLeft388"))))
theorem checked_s0347 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0347 = .ok () := by
  simp only [s0347, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get411, Lz4Contract.Frames.F16.get412, Lz4Contract.Frames.F16.get413, Lz4Contract.Frames.F16.get414, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0348 : Stmt := (.seq (.seq (.ite .skip (.local "$shortCircuitLeft388") .skip (.seq (.assign "$equalityLeft390" (.local "c@1484")) (.seq (.assign "$equalityRight391" (.lit (.bits .w8 91))) (.assign "$shortCircuitResult389" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft390") (.local "$equalityRight391"))))))) (.assign "$shortCircuitLeft392" (.local "$shortCircuitResult389"))) (.seq (.assign "$shortCircuitResult393" (.local "$shortCircuitLeft392")) (.ite .skip (.local "$shortCircuitLeft392") .skip (.seq (.assign "$equalityLeft394" (.local "c@1484")) (.seq (.assign "$equalityRight395" (.lit (.bits .w8 123))) (.assign "$shortCircuitResult393" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft394") (.local "$equalityRight395")))))))))
theorem checked_s0348 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0348 = .ok () := by
  simp only [s0348, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get415, Lz4Contract.Frames.F16.get419, Lz4Contract.Frames.F16.get416, Lz4Contract.Frames.F16.get420, Lz4Contract.Frames.F16.get413, Lz4Contract.Frames.F16.get417, Lz4Contract.Frames.F16.get414, Lz4Contract.Frames.F16.get418, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0349 : Stmt := (.seq s0347 s0348)
theorem checked_s0349 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0349 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0347 s0348 checked_s0347 checked_s0348
def s0350 : Stmt := (.seq (.seq (.assign "$compoundPlace396" (.local "s@1319.depth")) (.assign "$assignmentRhs397" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace396") (.local "$assignmentRhs397") (0) (9007199254740991)) ⟨"lexer.lsr", 172, 9, []⟩ "E_OVERFLOW") (.assign "s@1319.depth" (.binary .add .unsigned (.local "$compoundPlace396") (.local "$assignmentRhs397")))))
theorem checked_s0350 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0350 = .ok () := by
  simp only [s0350, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get422, Lz4Contract.Frames.F16.get421, Lz4Contract.Frames.F16.get004]; all_goals decide +kernel
def s0351 : Stmt := .skip
theorem checked_s0351 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0351 = .ok () := by
  simp only [s0351, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0352 : Stmt := (.ite s0349 (.local "$shortCircuitResult393") s0350 s0351)
theorem shell_s0352 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult393") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get418]; all_goals decide +kernel
theorem checked_s0352 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0352 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0349 (.local "$shortCircuitResult393") s0350 s0351 checked_s0349 checked_s0350 checked_s0351 shell_s0352
def s0353 : Stmt := (.seq (.seq (.assign "$equalityLeft398" (.local "c@1484")) (.assign "$equalityRight399" (.lit (.bits .w8 41)))) (.seq (.assign "$shortCircuitLeft400" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft398") (.local "$equalityRight399")))) (.seq (.assign "$shortCircuitResult401" (.local "$shortCircuitLeft400")) (.ite .skip (.local "$shortCircuitLeft400") .skip (.seq (.assign "$equalityLeft402" (.local "c@1484")) (.seq (.assign "$equalityRight403" (.lit (.bits .w8 93))) (.assign "$shortCircuitResult401" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft402") (.local "$equalityRight403"))))))))))
theorem checked_s0353 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0353 = .ok () := by
  simp only [s0353, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get423, Lz4Contract.Frames.F16.get427, Lz4Contract.Frames.F16.get424, Lz4Contract.Frames.F16.get428, Lz4Contract.Frames.F16.get425, Lz4Contract.Frames.F16.get426, Lz4Contract.Frames.F16.get018]; all_goals decide +kernel
def s0354 : Stmt := (.seq (.seq (.assign "$shortCircuitLeft404" (.local "$shortCircuitResult401")) (.seq (.assign "$shortCircuitResult405" (.local "$shortCircuitLeft404")) (.ite .skip (.local "$shortCircuitLeft404") .skip (.seq (.assign "$equalityLeft406" (.local "c@1484")) (.seq (.assign "$equalityRight407" (.lit (.bits .w8 125))) (.assign "$shortCircuitResult405" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft406") (.local "$equalityRight407"))))))))) (.seq (.assign "$shortCircuitLeft408" (.local "$shortCircuitResult405")) (.seq (.assign "$shortCircuitResult409" (.local "$shortCircuitLeft408")) (.ite .skip (.local "$shortCircuitLeft408") (.seq (.assign "$lhs410" (.local "s@1319.depth")) (.seq (.assign "$rhs411" (.lit (.bits .w64 0))) (.assign "$shortCircuitResult409" (.binary .gt .unsigned (.local "$lhs410") (.local "$rhs411"))))) .skip))))
theorem checked_s0354 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0354 = .ok () := by
  simp only [s0354, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get431, Lz4Contract.Frames.F16.get432, Lz4Contract.Frames.F16.get435, Lz4Contract.Frames.F16.get436, Lz4Contract.Frames.F16.get429, Lz4Contract.Frames.F16.get433, Lz4Contract.Frames.F16.get426, Lz4Contract.Frames.F16.get430, Lz4Contract.Frames.F16.get434, Lz4Contract.Frames.F16.get018, Lz4Contract.Frames.F16.get004]; all_goals decide +kernel
def s0355 : Stmt := (.seq s0353 s0354)
theorem checked_s0355 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0355 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0353 s0354 checked_s0353 checked_s0354
def s0356 : Stmt := (.seq (.seq (.assign "$compoundPlace412" (.local "s@1319.depth")) (.assign "$assignmentRhs413" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace412") (.local "$assignmentRhs413") (0) (9007199254740991)) ⟨"lexer.lsr", 175, 9, []⟩ "E_OVERFLOW") (.assign "s@1319.depth" (.binary .sub .unsigned (.local "$compoundPlace412") (.local "$assignmentRhs413")))))
theorem checked_s0356 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0356 = .ok () := by
  simp only [s0356, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get438, Lz4Contract.Frames.F16.get437, Lz4Contract.Frames.F16.get004]; all_goals decide +kernel
def s0357 : Stmt := .skip
theorem checked_s0357 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0357 = .ok () := by
  simp only [s0357, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0358 : Stmt := (.ite s0355 (.local "$shortCircuitResult409") s0356 s0357)
theorem shell_s0358 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult409") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get434]; all_goals decide +kernel
theorem checked_s0358 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0358 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0355 (.local "$shortCircuitResult409") s0356 s0357 checked_s0355 checked_s0356 checked_s0357 shell_s0358
def s0359 : Stmt := (.seq s0352 s0358)
theorem checked_s0359 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0359 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0352 s0358 checked_s0352 checked_s0358
def s0360 : Stmt := (.seq s0346 s0359)
theorem checked_s0360 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0360 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0346 s0359 checked_s0346 checked_s0359
def s0361 : Stmt := (.seq s0345 s0360)
theorem checked_s0361 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0361 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0345 s0360 checked_s0345 checked_s0360
def s0362 : Stmt := (.seq s0344 s0361)
theorem checked_s0362 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0362 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0344 s0361 checked_s0344 checked_s0361
def s0363 : Stmt := (.ite s0256 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272"))) s0333 s0362)
theorem shell_s0363 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272"))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get295, Lz4Contract.Frames.F16.get296]; all_goals decide +kernel
theorem checked_s0363 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0363 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0256 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272"))) s0333 s0362 checked_s0256 checked_s0333 checked_s0362 shell_s0363
def s0364 : Stmt := (.ite s0246 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256"))) s0255 s0363)
theorem shell_s0364 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256"))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get276, Lz4Contract.Frames.F16.get277]; all_goals decide +kernel
theorem checked_s0364 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0364 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0246 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256"))) s0255 s0363 checked_s0246 checked_s0255 checked_s0363 shell_s0364
def s0365 : Stmt := (.ite s0208 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209"))) s0245 s0364)
theorem shell_s0365 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209"))) .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get226, Lz4Contract.Frames.F16.get227]; all_goals decide +kernel
theorem checked_s0365 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0365 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0208 (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209"))) s0245 s0364 checked_s0208 checked_s0245 checked_s0364 shell_s0365
def s0366 : Stmt := (.ite s0067 (.local "$shortCircuitResult78") s0207 s0365)
theorem shell_s0366 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult78") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get094]; all_goals decide +kernel
theorem checked_s0366 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0366 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0067 (.local "$shortCircuitResult78") s0207 s0365 checked_s0067 checked_s0207 checked_s0365 shell_s0366
def s0367 : Stmt := (.ite s0054 (.local "$shortCircuitResult63") s0066 s0366)
theorem shell_s0367 : checkStmt program Lz4Contract.Frames.F16.frame 1 (.ite .skip (.local "$shortCircuitResult63") .skip .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get079]; all_goals decide +kernel
theorem checked_s0367 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0367 = .ok () :=
  ite_ok program Lz4Contract.Frames.F16.frame 1 s0054 (.local "$shortCircuitResult63") s0066 s0366 checked_s0054 checked_s0066 checked_s0366 shell_s0367
def s0368 : Stmt := (.seq (.ite (.seq (.assign "$equalityLeft414" (.local "s@1319.seen")) (.assign "$equalityRight415" (.lit (.bits .w64 0)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft414") (.local "$equalityRight415"))) (.seq (.assign "$assignmentRhs416" (.local "kind@1773")) (.assign "s@1319.first" (.local "$assignmentRhs416"))) .skip) (.ite (.seq (.assign "$equalityLeft417" (.local "s@1319.seen")) (.assign "$equalityRight418" (.lit (.bits .w64 1)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft417") (.local "$equalityRight418"))) (.seq (.assign "$assignmentRhs419" (.local "kind@1773")) (.assign "s@1319.second" (.local "$assignmentRhs419"))) .skip))
theorem checked_s0368 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0368 = .ok () := by
  simp only [s0368, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get441, Lz4Contract.Frames.F16.get444, Lz4Contract.Frames.F16.get439, Lz4Contract.Frames.F16.get442, Lz4Contract.Frames.F16.get440, Lz4Contract.Frames.F16.get443, Lz4Contract.Frames.F16.get058, Lz4Contract.Frames.F16.get008, Lz4Contract.Frames.F16.get009, Lz4Contract.Frames.F16.get007]; all_goals decide +kernel
def s0369 : Stmt := (.seq s0367 s0368)
theorem checked_s0369 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0369 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0367 s0368 checked_s0367 checked_s0368
def s0370 : Stmt := (.seq (.assign "$compoundPlace420" (.local "s@1319.seen")) (.seq (.assign "$assignmentRhs421" (.lit (.bits .w64 1))) (.guard (.safe .add .unsigned (.local "$compoundPlace420") (.local "$assignmentRhs421") (0) (9007199254740991)) ⟨"lexer.lsr", 184, 5, []⟩ "E_OVERFLOW")))
theorem checked_s0370 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0370 = .ok () := by
  simp only [s0370, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get446, Lz4Contract.Frames.F16.get445, Lz4Contract.Frames.F16.get007]; all_goals decide +kernel
def s0371 : Stmt := (.seq s0369 s0370)
theorem checked_s0371 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0371 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0369 s0370 checked_s0369 checked_s0370
def s0372 : Stmt := (.seq s0047 s0371)
theorem checked_s0372 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0372 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0047 s0371 checked_s0047 checked_s0371
def s0373 : Stmt := (.seq (.seq (.assign "s@1319.seen" (.binary .add .unsigned (.local "$compoundPlace420") (.local "$assignmentRhs421"))) (.seq (.assign "$callArgument422" (.local "kind@1773")) (.assign "$callArgument423" (.local "begin@1610")))) (.seq (.assign "$callArgument424" (.local "i@1393")) (.seq (.assign "$lhs425" (.local "begin@1610")) (.assign "$rhs426" (.local "s@1319.base")))))
theorem checked_s0373 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0373 = .ok () := by
  simp only [s0373, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get446, Lz4Contract.Frames.F16.get447, Lz4Contract.Frames.F16.get448, Lz4Contract.Frames.F16.get449, Lz4Contract.Frames.F16.get445, Lz4Contract.Frames.F16.get450, Lz4Contract.Frames.F16.get451, Lz4Contract.Frames.F16.get039, Lz4Contract.Frames.F16.get012, Lz4Contract.Frames.F16.get058, Lz4Contract.Frames.F16.get006, Lz4Contract.Frames.F16.get007]; all_goals decide +kernel
def s0374 : Stmt := (.seq (.guard (.safe .sub .unsigned (.local "$lhs425") (.local "$rhs426") (0) (9007199254740991)) ⟨"lexer.lsr", 185, 32, []⟩ "E_OVERFLOW") (.seq (.assign "$lhs427" (.binary .sub .unsigned (.local "$lhs425") (.local "$rhs426"))) (.assign "$rhs428" (.lit (.bits .w64 1)))))
theorem checked_s0374 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0374 = .ok () := by
  simp only [s0374, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get450, Lz4Contract.Frames.F16.get452, Lz4Contract.Frames.F16.get451, Lz4Contract.Frames.F16.get453]; all_goals decide +kernel
def s0375 : Stmt := (.guard (.safe .add .unsigned (.local "$lhs427") (.local "$rhs428") (0) (9007199254740991)) ⟨"lexer.lsr", 185, 32, []⟩ "E_OVERFLOW")
theorem checked_s0375 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0375 = .ok () := by
  simp only [s0375, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get452, Lz4Contract.Frames.F16.get453]; all_goals decide +kernel
def s0376 : Stmt := (.assign "$callArgument429" (.binary .add .unsigned (.local "$lhs427") (.local "$rhs428")))
theorem checked_s0376 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0376 = .ok () := by
  simp only [s0376, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get454, Lz4Contract.Frames.F16.get452, Lz4Contract.Frames.F16.get453]; all_goals decide +kernel
def s0377 : Stmt := (.call [] "emit" [(.buffer "toks"), (.value (.local "$callArgument422")), (.value (.local "$callArgument423")), (.value (.local "$callArgument424")), (.value (.local "$callArgument429")), (.inout ["s@1319.ntok", "s@1319.nref", "s@1319.depth", "s@1319.line", "s@1319.base", "s@1319.seen", "s@1319.first", "s@1319.second"])] ⟨"lexer.lsr", 185, 5, []⟩)
theorem tail_s0377 : callTail Lz4Contract.Frames.F16.frame fn_933 Lz4Contract.Frames.F06.frame [] [(.buffer "toks"), (.value (.local "$callArgument422")), (.value (.local "$callArgument423")), (.value (.local "$callArgument424")), (.value (.local "$callArgument429")), (.inout ["s@1319.ntok", "s@1319.nref", "s@1319.depth", "s@1319.line", "s@1319.base", "s@1319.seen", "s@1319.first", "s@1319.second"])] = .ok () := by decide +kernel
theorem checked_s0377 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0377 = .ok () :=
  (call_eq program Lz4Contract.Frames.F16.frame 1 [] "emit" [(.buffer "toks"), (.value (.local "$callArgument422")), (.value (.local "$callArgument423")), (.value (.local "$callArgument424")), (.value (.local "$callArgument429")), (.inout ["s@1319.ntok", "s@1319.nref", "s@1319.depth", "s@1319.line", "s@1319.base", "s@1319.seen", "s@1319.first", "s@1319.second"])] ⟨"lexer.lsr", 185, 5, []⟩ fn_933 Lz4Contract.Frames.F06.frame Lz4Contract.Frames.F06.lookup Lz4Contract.Frames.F06.frame_eq).trans tail_s0377
def s0378 : Stmt := (.seq s0376 s0377)
theorem checked_s0378 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0378 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0376 s0377 checked_s0376 checked_s0377
def s0379 : Stmt := (.seq s0375 s0378)
theorem checked_s0379 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0379 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0375 s0378 checked_s0375 checked_s0378
def s0380 : Stmt := (.seq s0374 s0379)
theorem checked_s0380 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0380 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0374 s0379 checked_s0374 checked_s0379
def s0381 : Stmt := (.seq s0373 s0380)
theorem checked_s0381 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0381 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0373 s0380 checked_s0373 checked_s0380
def s0382 : Stmt := (.seq s0372 s0381)
theorem checked_s0382 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0382 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0372 s0381 checked_s0372 checked_s0381
def s0383 : Stmt := (.seq s0035 s0382)
theorem checked_s0383 : checkStmt program Lz4Contract.Frames.F16.frame 1 s0383 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 1 s0035 s0382 checked_s0035 checked_s0382
def s0384 : Stmt := (.while s0001 (.binary .lt .unsigned (.local "$lhs1") (.local "$rhs2")) ⟨"while@1405", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 62, 17, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 62, 17, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 62, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 62, 54, []⟩⟩], [], []⟩ s0383)
theorem shell_s0384 : checkStmt program Lz4Contract.Frames.F16.frame 0 (.while .skip (.binary .lt .unsigned (.local "$lhs1") (.local "$rhs2")) ⟨"while@1405", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 62, 17, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 62, 17, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 62, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 62, 54, []⟩⟩], [], []⟩ .skip) = .ok () := by
  simp only [checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, Lz4Contract.Frames.F16.get013, Lz4Contract.Frames.F16.get014, Lz4Contract.Frames.F16.get000, Lz4Contract.Frames.F16.get012]; all_goals decide +kernel
theorem checked_s0384 : checkStmt program Lz4Contract.Frames.F16.frame 0 s0384 = .ok () :=
  while_ok program Lz4Contract.Frames.F16.frame 0 s0001 (.binary .lt .unsigned (.local "$lhs1") (.local "$rhs2")) ⟨"while@1405", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 62, 17, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289")) (.binary .le .unsigned (.local "end@1289") (.len "b"))), ⟨"lexer.lsr", 62, 17, []⟩⟩], (.binary .sub .unsigned (.local "end@1289") (.local "i@1393")), ⟨"lexer.lsr", 62, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") (0) (9007199254740991))), ⟨"lexer.lsr", 62, 54, []⟩⟩], [], []⟩ s0383 checked_s0001 checked_s0383 shell_s0384
def s0385 : Stmt := (.ret [(.lit (.bits .w32 0))])
theorem checked_s0385 : checkStmt program Lz4Contract.Frames.F16.frame 0 s0385 = .ok () := by
  simp only [s0385, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq]; all_goals decide +kernel
def s0386 : Stmt := (.seq s0384 s0385)
theorem checked_s0386 : checkStmt program Lz4Contract.Frames.F16.frame 0 s0386 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 0 s0384 s0385 checked_s0384 checked_s0385
def s0387 : Stmt := (.seq s0000 s0386)
theorem checked_s0387 : checkStmt program Lz4Contract.Frames.F16.frame 0 s0387 = .ok () :=
  seq_ok program Lz4Contract.Frames.F16.frame 0 s0000 s0386 checked_s0000 checked_s0386
theorem body_eq : fn_934.body = s0387 := by rfl
theorem stmt_ok : checkStmt program Lz4Contract.Frames.F16.frame 0 fn_934.body = .ok () := by
  rw [body_eq]; exact checked_s0387
theorem function_ok : oneFunction program fn_934 = .ok () :=
  oneFunction_ok program fn_934 Lz4Contract.Frames.F16.frame Lz4Contract.Frames.F16.frame_eq Lz4Contract.Frames.F16.preflight_ok stmt_ok Lz4Contract.Frames.F16.dag_ok
end Lz4Contract.Statements.F16
