import SShape.Split.Memory.ADR
import SShape.Split.Memory.ControlData
import SShape.Split.Memory.SavedRules

-- @ref LLP 0002.003#34-producers — compose the ordinary actual ISA memory, scalar, control, and relocated-pointer rules.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ordinary_data (run : Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (target : FragmentV1Machine.State) (pair : Machine run i (Trace.stateAt run head) target) :
    DataStep run i (Trace.stateAt run head) target (Certificate.source i) (Checker.relocated i) := by
  by_cases pure : SPromote.PureSound.supported (Certificate.source i) = true
  · exact scalar_data run i bound outside normal _ target pair pure
  have form := (Demand.ordinary i bound outside normal).1
  cases source : Certificate.source i <;> rw [source] at form pure
  all_goals try exact False.elim (pure (STune.Split.Memory.ScalarStep.supported _ form))
  case memory load size rt rn mode =>
    by_cases saved : rt.toNat = 30
    · obtain ⟨rfl,rfl,offset,rfl,_⟩ := memory_link_form load size rt rn mode form saved
      have rtEq : rt = 30 := BitVec.eq_of_toNat_eq saved
      subst rt
      have result := saved_memory run head word tail split i bound outside normal target pair load offset source
      simpa only [DataStep,Checker.relocated,source] using result
    · have result := ordinary_memory run head word tail split i bound outside normal target pair load size rt rn mode source saved
      simpa only [DataStep,Checker.relocated,source] using result
  case adr page rd off =>
    cases page with
    | false => simpa only [source] using adr_data run i bound outside normal _ target pair rd off source
    | true => exact False.elim (pure (STune.Split.Memory.ScalarStep.supported _ form))
  case branch link off => simpa only [source] using control_data run i bound outside normal _ target pair (by rw [source]; rfl)
  case branchCond cond off => simpa only [source] using control_data run i bound outside normal _ target pair (by rw [source]; rfl)
  case compareBranch width nz rt off =>
    simpa only [source] using control_data run i bound outside normal _ target pair (by rw [source]; rfl)
  case branchReg rn ret => simpa only [source] using control_data run i bound outside normal _ target pair (by rw [source]; rfl)

end SShape.Split.Memory
