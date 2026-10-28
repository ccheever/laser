import SClean.Split.Memory.ReplayOffset
import SClean.Split.Memory.ReplayBranches
import SClean.Split.Memory.ReplaySpecial
import SClean.Split.Memory.ReplayPureStep

/-!
[inferred] Every source instruction has a source-replay step while the source
path continues in code. This statement has no cleanup-row premise.
-- @ref LLP 0002.003#34-producers — assemble actual source instruction semantics before the prefix induction.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem advance (run : Run) (twin : SourceTwin run) (head : List Arm64.Instr)
    (sourceTail targetTail : List Arm64.Instr) (index next : Nat)
    (bound : index < 8985) (nextBound : next < 8985)
    (related : Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) index (stateAt run head) (stateAt (twin.copy.asRun run) head))
    (sourceSplit : run.instructions = head++Position.source index::sourceTail)
    (targetSplit : twin.copy.instructions = head++Position.source index::targetTail)
    (destination : (Word.exec (Position.source index) (stateAt run head)).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) next
      (Word.exec (Position.source index) (stateAt run head))
      (Word.exec (Position.source index) (stateAt (twin.copy.asRun run) head)) := by
  by_cases near : 4994 ≤ index ∧ index ≤ 5000
  · have instruction := corridor_instruction index near.1 near.2
    have casesIndex : index=4994 ∨ index=4995 ∨ index=4996 ∨ index=4997 ∨ index=4998 ∨ index=4999 ∨ index=5000 := by omega
    rcases casesIndex with rfl | rfl | rfl | rfl | rfl | rfl | rfl
    · exact adr_step run.a _ _ _ next _ _ nextBound related destination
    · exact pure_related run.a _ _ _ 4995 next _ _ bound nextBound related (by rw [instruction]; rfl) destination
    · exact offset_step run twin head sourceTail targetTail 4996 next bound nextBound related sourceSplit targetSplit
        true .b 0 0 0 instruction destination
    · exact pure_related run.a _ _ _ 4997 next _ _ bound nextBound related (by rw [instruction]; rfl) destination
    · exact noncall_step run _ 4998 next _ _ bound nextBound related (by rw [instruction]; exact .branch 4) destination
    · exact pure_related run.a _ _ _ 4999 next _ _ bound nextBound related (by rw [instruction]; rfl) destination
    · exact pure_related run.a _ _ _ 5000 next _ _ bound nextBound related (by rw [instruction]; rfl) destination
  · have checked := form_checked index bound
    simp only [form] at checked
    rw [if_neg near] at checked
    generalize actual : Position.source index = instruction at checked
    cases instruction with
    | memory load size rt rn mode =>
      rw [←actual]
      cases mode with
      | offset offset =>
        exact offset_step run twin head sourceTail targetTail index next bound nextBound related sourceSplit targetSplit
          load size rt rn offset actual destination
      | _ => contradiction
    | branch link offset =>
      rw [←actual]
      cases link with
      | true => exact call_step run.a _ _ _ index next _ _ bound related offset actual destination
      | false =>
        exact noncall_step run _ index next _ _ bound nextBound related
          (by rw [actual]; exact .branch offset) destination
    | branchCond condition offset =>
      rw [←actual]
      exact noncall_step run _ index next _ _ bound nextBound related
        (by rw [actual]; exact .condition condition offset) destination
    | compareBranch width nonzero register offset =>
      rw [←actual]
      exact noncall_step run _ index next _ _ bound nextBound related
        (by rw [actual]; exact .compare width nonzero register offset) destination
    | testBranch nonzero register bit offset =>
      rw [←actual]
      exact noncall_step run _ index next _ _ bound nextBound related
        (by rw [actual]; exact .test nonzero register bit offset) destination
    | branchReg register returned =>
      rw [←actual]
      obtain ⟨rfl,rfl⟩ : register=30 ∧ returned=true := of_decide_eq_true checked
      exact noncall_step run _ index next _ _ bound nextBound related (by rw [actual]; exact .returned) destination
    | _ =>
      rw [←actual]
      exact pure_related run.a _ _ _ index next _ _ bound nextBound related
        (by simpa only [actual] using checked) destination

#print axioms advance
end SClean.Split.Memory.Replay
