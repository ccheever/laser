import SClean.Split.Memory.ReplayBranchMasks

/-!
[inferred] Source copies select the same actual branch, with translated
internal PCs and corresponding tagged return addresses.
-- @ref LLP 0002.003#34-producers — prove source replay control from actual predicates.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem translated_choice (leftBase rightBase : Addr) (index next : Nat) (offset : Addr)
    (source target : Arm64.State) (predicate : Bool)
    (sourcePC : source.pc = leftBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = rightBase+BitVec.ofNat 64 (4*index))
    (destination : (if predicate then source.pc+offset else source.pc+4) = leftBase+BitVec.ofNat 64 (4*next)) :
    (if predicate then target.pc+offset else target.pc+4) = rightBase+BitVec.ofNat 64 (4*next) := by
  cases predicate <;> exact translated_relative leftBase rightBase index next _ source target sourcePC targetPC destination

theorem noncall_targetPC (run : Run) (rightBase : Addr) (index next : Nat)
    (source target : FragmentV1Machine.State) (bound : index < 8985) (nextBound : next < 8985)
    (related : Related run.a (BitVec.ofNat 64 run.base) rightBase (run.target.machine.x 30) index source target)
    (control : ControlRows.NonCall (Position.source index))
    (destination : (Word.exec (Position.source index) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    (Word.exec (Position.source index) target).machine.pc = rightBase+BitVec.ofNat 64 (4*next) := by
  by_cases near : 4994 ≤ index ∧ index ≤ 5000
  · obtain ⟨_,instruction⟩ := near_control index near control
    rw [instruction] at destination ⊢
    exact translated_relative _ _ index next 4 source.machine target.machine
      related.sourcePC related.targetPC destination
  · have checked := form_checked index bound
    simp only [form] at checked
    rw [if_neg near] at checked
    generalize actual : Position.source index = instruction at control checked destination ⊢
    cases control with
    | branch offset =>
      exact translated_relative _ _ index next offset source.machine target.machine
        related.sourcePC related.targetPC destination
    | condition condition offset =>
      change (if Arm64.condition target.machine.flags condition then target.machine.pc+offset else target.machine.pc+4) = _
      rw [←related.registers.flags]
      exact translated_choice _ _ index next offset source.machine target.machine _
        related.sourcePC related.targetPC destination
    | compare width nonzero register offset =>
      have notLink : register ≠ 30 := of_decide_eq_true checked
      have same := control_readX run.a _ _ _ index source target related near register notLink
      have read : source.machine.read width register = target.machine.read width register :=
        congrArg (BitVec.setWidth width.bits) same
      change (if ((target.machine.read width register != 0) == nonzero) then target.machine.pc+offset else target.machine.pc+4) = _
      rw [←read]
      exact translated_choice _ _ index next offset source.machine target.machine _
        related.sourcePC related.targetPC destination
    | test nonzero register bit offset =>
      have notLink : register ≠ 30 := of_decide_eq_true checked
      have same := control_readX run.a _ _ _ index source target related near register notLink
      change (if ((target.machine.readX register).getLsbD bit == nonzero) then target.machine.pc+offset else target.machine.pc+4) = _
      rw [←same]
      exact translated_choice _ _ index next offset source.machine target.machine _
        related.sourcePC related.targetPC destination
    | returned =>
      exact tagged_return run rightBase _ _ related.link next nextBound destination

theorem noncall_step (run : Run) (rightBase : Addr) (index next : Nat)
    (source target : FragmentV1Machine.State) (bound : index < 8985) (nextBound : next < 8985)
    (related : Related run.a (BitVec.ofNat 64 run.base) rightBase (run.target.machine.x 30) index source target)
    (control : ControlRows.NonCall (Position.source index))
    (destination : (Word.exec (Position.source index) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    Related run.a (BitVec.ofNat 64 run.base) rightBase (run.target.machine.x 30) next
      (Word.exec (Position.source index) source) (Word.exec (Position.source index) target) :=
  noncall_related run.a _ _ _ index next source target related _ control destination
    (noncall_targetPC run rightBase index next source target bound nextBound related control destination)
    (noncall_carry _ index next source.machine bound nextBound related.sourcePC control destination)

#print axioms noncall_step
end SClean.Split.Memory.Replay
