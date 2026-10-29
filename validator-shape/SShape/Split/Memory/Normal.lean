import SShape.Split.Memory.Conditional
import SShape.Split.Memory.StepData

-- @ref LLP 0002.003#34-producers — close one actual ordinary source step and its fixed target emission.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ordinary_control (run : Run) (i j : Nat) (bound : i < 4419) (nextBound : j < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (actual : (Arm64.exec (Certificate.source i) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    (Arm64.exec (Checker.relocated i) target.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) ∧
    j ∈ (Demand.row i).next := by
  by_cases internal : STune.Checker.internal (Certificate.source i) = true
  · exact internal_next run i j bound nextBound outside normal source target pair internal actual
  have form := (Demand.ordinary i bound outside normal).1
  cases word : Certificate.source i <;> rw [word] at internal form
  all_goals try exact False.elim (internal rfl)
  case branch link off => exact branch_next run i j bound nextBound outside normal source target pair link off word actual
  case branchCond cond off => exact conditional_next run i j bound nextBound outside normal source target pair cond off word actual
  case compareBranch width nz rt off =>
    cases width with
    | x64 => exact compare_next run i j bound nextBound outside normal source target pair nz rt off word actual
    | w32 =>
      have pure := STune.Split.Memory.ScalarStep.supported (.compareBranch .w32 nz rt off) form
      exact False.elim (internal (STune.Split.Memory.Semantic.pure_internal (.compareBranch .w32 nz rt off) pure))
  case branchReg r ret =>
    change decide (r = 30 ∧ ret = true) = true at form
    obtain ⟨rfl,rfl⟩ := of_decide_eq_true form
    exact return_next run i j bound nextBound outside normal source target pair word actual
  case testBranch nz rt bit off =>
    have pure := STune.Split.Memory.ScalarStep.supported (.testBranch nz rt bit off) form
    exact False.elim (internal (STune.Split.Memory.Semantic.pure_internal (.testBranch nz rt bit off) pure))

theorem ordinary_machine (run : Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (i j : Nat) (bound : i < 4419) (nextBound : j < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (target : FragmentV1Machine.State) (pair : Machine run i (Trace.stateAt run head) target)
    (actual : (Word.exec (Certificate.source i) (Trace.stateAt run head)).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    Machine run j (Word.exec (Certificate.source i) (Trace.stateAt run head)) (Word.exec (Checker.relocated i) target) ∧
      Demand.interior j = false := by
  have data := ordinary_data run head word tail split i bound outside normal target pair
  have control := ordinary_control run i j bound nextBound outside normal _ target pair actual
  have reserved := Machine.reserved run i bound _ target pair
  have emitted := (Demand.ordinary i bound outside normal).2.2
  rw [emitted] at reserved
  change _ ∧ (Word.exec (Checker.relocated i) target).machine.x 6 = _ ∧
    (Word.exec (Certificate.source i) (Trace.stateAt run head)).machine.sp = (Word.exec (Checker.relocated i) target).machine.sp at reserved
  exact ⟨⟨actual,control.1,reserved.1,reserved.2.1,reserved.2.2,data.1,data.2.1,
    after_shared i j bound control.2 _ _ data.2.2⟩,Demand.next_boundary i bound outside j control.2⟩

end SShape.Split.Memory
