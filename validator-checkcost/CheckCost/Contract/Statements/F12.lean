import CheckCost.Contract.Frames
import CheckCost.Contract.Expressions
set_option maxRecDepth 65536
set_option maxHeartbeats 0
set_option linter.unusedSimpArgs false
open Validator.Showcase.FragmentV1 LaserFragment
open CheckCost.Contract
namespace CheckCost.Contract.Statements.F12
def s0000 : Stmt := (.seq (.seq (.seq (.assign "$index0" (.local "at@1288")) (.guard (.binary .lt .unsigned (.local "$index0") (.len "toks")) ⟨"scan.lsr", 51, 3, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.checkAccess "toks" (.local "$index0") ["start"] true (.guard ⟨"scan.lsr", 51, 3, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.assign "$assignmentRhs1" (.local "depth@1298")) (.store "toks" (.local "$index0") "start" (.local "$assignmentRhs1") (.guard ⟨"scan.lsr", 51, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))))) (.seq (.seq (.assign "$index2" (.local "at@1288")) (.guard (.binary .lt .unsigned (.local "$index2") (.len "toks")) ⟨"scan.lsr", 52, 3, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.checkAccess "toks" (.local "$index2") ["end"] true (.guard ⟨"scan.lsr", 52, 3, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.assign "$assignmentRhs3" (.lit (.bits .w32 0))) (.store "toks" (.local "$index2") "end" (.local "$assignmentRhs3") (.guard ⟨"scan.lsr", 52, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))))))
theorem checked_s0000 : checkStmt program CheckCost.Contract.Frames.F12.frame 0 s0000 = .ok () := by
  simp only [s0000, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F12.get003, CheckCost.Contract.Frames.F12.get005, CheckCost.Contract.Frames.F12.get002, CheckCost.Contract.Frames.F12.get004, CheckCost.Contract.Frames.F12.get000, CheckCost.Contract.Frames.F12.get001]; all_goals decide +kernel
def s0001 : Stmt := (.seq (.seq (.seq (.assign "$index4" (.local "at@1288")) (.guard (.binary .lt .unsigned (.local "$index4") (.len "toks")) ⟨"scan.lsr", 53, 3, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.checkAccess "toks" (.local "$index4") ["line"] true (.guard ⟨"scan.lsr", 53, 3, []⟩ "E_INDEX_OUT_OF_RANGE")) (.seq (.assign "$assignmentRhs5" (.lit (.bits .w32 0))) (.store "toks" (.local "$index4") "line" (.local "$assignmentRhs5") (.guard ⟨"scan.lsr", 53, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))))) (.seq (.seq (.assign "$index6" (.local "at@1288")) (.seq (.guard (.binary .lt .unsigned (.local "$index6") (.len "toks")) ⟨"scan.lsr", 54, 3, []⟩ "E_INDEX_OUT_OF_RANGE") (.checkAccess "toks" (.local "$index6") ["col_kind"] true (.guard ⟨"scan.lsr", 54, 3, []⟩ "E_INDEX_OUT_OF_RANGE")))) (.seq (.assign "$assignmentRhs7" (.lit (.bits .w32 0))) (.seq (.store "toks" (.local "$index6") "col_kind" (.local "$assignmentRhs7") (.guard ⟨"scan.lsr", 54, 3, []⟩ "E_INDEX_OUT_OF_RANGE")) (.ret [])))))
theorem checked_s0001 : checkStmt program CheckCost.Contract.Frames.F12.frame 0 s0001 = .ok () := by
  simp only [s0001, checkStmt, infer_local_rule, infer_bool_rule, infer_bits_rule, infer_len_rule, infer_unary_rule, infer_binary_rule, infer_and_rule, infer_or_rule, infer_not_rule, infer_cast_rule, infer_range_rule, infer_safe_rule, infer_list_nil_rule, infer_list_cons_rule, List.forIn_cons, List.forIn_nil, ok_bind, pure_eq, CheckCost.Contract.Frames.F12.get007, CheckCost.Contract.Frames.F12.get009, CheckCost.Contract.Frames.F12.get006, CheckCost.Contract.Frames.F12.get008, CheckCost.Contract.Frames.F12.get000]; all_goals decide +kernel
def s0002 : Stmt := (.seq s0000 s0001)
theorem checked_s0002 : checkStmt program CheckCost.Contract.Frames.F12.frame 0 s0002 = .ok () :=
  seq_ok program CheckCost.Contract.Frames.F12.frame 0 s0000 s0001 checked_s0000 checked_s0001
theorem body_eq : fn_946.body = s0002 := by rfl
theorem stmt_ok : checkStmt program CheckCost.Contract.Frames.F12.frame 0 fn_946.body = .ok () := by
  rw [body_eq]; exact checked_s0002
theorem function_ok : oneFunction program fn_946 = .ok () :=
  oneFunction_ok program fn_946 CheckCost.Contract.Frames.F12.frame CheckCost.Contract.Frames.F12.frame_eq CheckCost.Contract.Frames.F12.preflight_ok stmt_ok CheckCost.Contract.Frames.F12.dag_ok
end CheckCost.Contract.Statements.F12
