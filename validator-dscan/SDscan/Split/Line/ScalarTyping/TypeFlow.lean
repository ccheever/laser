/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeRegisters

/-! [inferred] Constant-home transfer for every constructor admitted by the
finite source checker, and register transfer along checked successor edges.
-- @ref LLP 0002.003#34-producers — compose the semantic interpretation of descriptor certificates.
-/
namespace SDscan.Split.Line.ScalarTyping.Typing
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem homes_step (env : Environment) (s : FragmentV1Machine.State) (homes : Homes env s)
    (nowrap : env.input.frames.toNat+25904 ≤ 2^64) (base : s.machine.x 6 = env.input.frames)
    (r : Row) (registers : Registers env r s.machine) (valid : ∀ pair ∈ r.regs, pair.1 < 31)
    (i : Instr) (form : memoryForm i = true) (checked : storeCheck i r = true)
    (scope : WriteScope.Primitive env.input.frames i s) : Homes env (Word.exec i s) := by
  cases i <;> try exact homes_no_stores env s homes _ rfl
  case memory load size rt rn mode =>
    cases load with
    | true => exact homes_no_stores env s homes _ rfl
    | false =>
      by_cases frame : rn = 6
      · subst rn
        cases mode <;> simp only [memoryForm] at form <;> try contradiction
        rename_i offset
        obtain ⟨rfl,aligned,bounded⟩ := of_decide_eq_true form
        exact homes_store env s homes nowrap base r registers valid rt offset (by simp [memoryForm,aligned,bounded]) checked
      · exact homes_indirect env s homes nowrap size rt rn mode frame scope
  case pair => contradiction

theorem carry_registers (env : Environment) (index point : Nat) (bound : index < 4359)
    (reached : (row index).reachable = true) (member : point ∈ (row index).next)
    (s : FragmentV1Machine.State)
    (typed : ∀ q : Fin 31, Tag env (afterType index (instruction index) (row index) q.val)
      ((Arm64.exec (instruction index) s.machine).x q)) :
    point < 4359 ∧ (row point).reachable = true ∧ Registers env (row point) (Word.exec (instruction index) s).machine := by
  have after := (row_checked index bound reached).2.2.2.2.2.2.2 point member
  refine ⟨after.1,after.2.1,?_⟩
  intro q
  by_cases zero : regType (row point) q.val = 0
  · rw [zero]; trivial
  · have found := reg_member (row point) q.val zero
    have equal := after.2.2 _ found
    change afterType index (instruction index) (row index) q.val = regType (row point) q.val at equal
    change Tag env (regType (row point) q.val) ((Arm64.exec (instruction index) s.machine).x q)
    rw [←equal]
    exact typed q

#print axioms homes_step
#print axioms carry_registers
end SDscan.Split.Line.ScalarTyping.Typing
