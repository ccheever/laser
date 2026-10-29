import SClean.Split.Memory.ReplayLinkMemory

/-!
[inferred] Source memory classification separates saved-link slots from
ordinary data and the guarded pool read. Every case consumes its real safe
prefix and retained frame-base invariant.
-- @ref LLP 0002.003#34-producers — discharge actual source memory rows from their checked instruction shape.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem offset_step (run : Run) (twin : SourceTwin run) (head : List Arm64.Instr)
    (sourceTail targetTail : List Arm64.Instr) (index next : Nat)
    (bound : index < 8985) (nextBound : next < 8985)
    (related : Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) index (stateAt run head) (stateAt (twin.copy.asRun run) head))
    (sourceSplit : run.instructions = head++Position.source index::sourceTail)
    (targetSplit : twin.copy.instructions = head++Position.source index::targetTail)
    (load : Bool) (size : Arm64.Size) (rt rn : Arm64.Reg) (offset : Addr)
    (actual : Position.source index = .memory load size rt rn (.offset offset))
    (destination : (Word.exec (Position.source index) (stateAt run head)).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) next
      (Word.exec (Position.source index) (stateAt run head))
      (Word.exec (Position.source index) (stateAt (twin.copy.asRun run) head)) := by
  have form := Source.source_origin_form index bound
  rw [actual] at form
  simp only [Source.sourceOriginForm,Bool.and_eq_true,decide_eq_true_eq] at form
  obtain ⟨_frameKept,⟨rtBound,rnBound,scalar⟩,addressForm⟩ := form
  let input : Fin 31 := ⟨rt.toNat,rtBound⟩
  let addressBase : Fin 31 := ⟨rn.toNat,rnBound⟩
  have inputEq : rt = Recipe.reg input := SPromote.PrivateForm.register rt rtBound
  have addressEq : rn = Recipe.reg addressBase := SPromote.PrivateForm.register rn rnBound
  by_cases direct : rn = 6
  · rw [if_pos direct] at addressForm
    simp only [Bool.and_eq_true,decide_eq_true_eq] at addressForm
    obtain ⟨⟨rfl,aligned,bounded⟩,linkForm⟩ := addressForm
    let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
    have slotEq : 8*slot.val = offset.toNat := by dsimp [slot]; omega
    have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by
      rw [slotEq,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    by_cases linkSlot : offset.toNat ∈ SPromote.Context.links
    · rw [if_pos linkSlot] at linkForm
      have rtEq : rt = 30 := of_decide_eq_true linkForm
      exact link_memory_step run twin head sourceTail targetTail index next bound nextBound related
        sourceSplit targetSplit load slot (slotEq ▸ linkSlot)
        (by rw [actual,direct,rtEq,offsetEq]) destination
    · rw [if_neg linkSlot] at linkForm
      have notLink : rt ≠ 30 := of_decide_eq_true linkForm
      have ordinary : input.val ≠ 30 := by
        intro equal
        apply notLink
        apply BitVec.eq_of_toNat_eq
        exact equal
      apply normal_memory_step run twin head sourceTail targetTail index next bound nextBound related
        sourceSplit targetSplit load .x input 6 offset (by decide)
        (by rw [actual,inputEq,direct]; rfl) ordinary ?_ destination
      rw [related.sourceBase,offsetEq]
      apply SPromote.Scope.direct_slot run.a.frames 3238 SPromote.Context.links (frame_nowrap run)
        (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
        (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) slot
      simpa only [slotEq] using linkSlot
  · rw [if_neg direct] at addressForm
    have notLink : rt ≠ 30 := of_decide_eq_true addressForm
    have ordinary : input.val ≠ 30 := by
      intro equal
      apply notLink
      apply BitVec.eq_of_toNat_eq
      exact equal
    have nonframe : addressBase.val ≠ 6 := by
      intro equal
      apply direct
      apply BitVec.eq_of_toNat_eq
      exact equal
    have canonical : Position.source index = .memory load size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset) := by
      rw [actual,inputEq,addressEq]
    apply normal_memory_step run twin head sourceTail targetTail index next bound nextBound related
      sourceSplit targetSplit load size input addressBase offset scalar canonical ordinary ?_ destination
    have scope := prefix_scope run head _ sourceTail sourceSplit
    rw [canonical] at scope
    exact SPromote.ProtectedMemory.classified run.a.frames (BitVec.ofNat 64 run.base) _ (frame_nowrap run)
      (SPromote.PrimitiveMemory.classified run.a.frames (BitVec.ofNat 64 run.base)
        SPromote.Context.proposal.taken (stateAt run head) load size input addressBase offset nonframe scope)

#print axioms offset_step
end SClean.Split.Memory.Replay
