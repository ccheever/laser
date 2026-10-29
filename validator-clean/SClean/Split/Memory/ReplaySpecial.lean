import SClean.Split.Memory.ReplaySequential

/-!
[inferred] ADR creates the explicit pool pointer; calls create tagged LR.
Neither pointer is required to be numerically equal after relocation.
-- @ref LLP 0002.003#34-producers — interpret the two PC-relative scalar producers explicitly.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem adr_execution (state : Arm64.State) :
    Arm64.exec (.adr false 1 15964) state =
      {state.writeX (Recipe.reg 1) (state.pc+15964) with pc := state.pc+4} := rfl

theorem adr_step (a : EntryInput) (leftBase rightBase host : Addr) (next : Nat)
    (source target : FragmentV1Machine.State) (nextBound : next < 8985)
    (related : Related a leftBase rightBase host 4994 source target)
    (destination : (Word.exec (Position.source 4994) source).machine.pc = leftBase+BitVec.ofNat 64 (4*next)) :
    Related a leftBase rightBase host next
      (Word.exec (Position.source 4994) source) (Word.exec (Position.source 4994) target) := by
  have actual : Position.source 4994 = .adr false 1 15964 := corridor_instruction 4994 (by decide) (by decide)
  have sourceNext : source.machine.pc+4 = leftBase+BitVec.ofNat 64 (4*next) := by
    rw [actual] at destination
    exact destination
  have nextEq := sequential_index leftBase 4994 next source.machine (by decide) nextBound related.sourcePC sourceNext
  subst next
  apply related_next a leftBase rightBase host 4994 4995 source target (by decide) related destination
  · exact sequential_target leftBase rightBase 4994 4995 source.machine target.machine
      related.sourcePC related.targetPC _ (by rw [actual]; rfl) destination
  · change Registers _ (Arm64.exec _ _) (Arm64.exec _ _)
    rw [actual,adr_execution,adr_execution]
    apply registers_withPC
    apply assign_registers source.machine target.machine _ _ related.registers 1
    · intro tracked
      exact False.elim (tracked (Or.inr (Or.inl ⟨rfl,by decide,by decide⟩)))
    · intro r tracked _
      unfold ignored at *
      omega
  · change Tagged _ _ _ ((Arm64.exec _ _).x 30) ((Arm64.exec _ _).x 30)
    rw [actual,adr_execution,adr_execution]
    rw [Recipe.write_reg_other _ 1 30 _ (by decide),Recipe.write_reg_other _ 1 30 _ (by decide)]
    exact related.link
  · exact no_store_fields a leftBase rightBase host source target (related.memoryFields _ _ _ _ _ _ _)
      _ (by rw [actual]; rfl)

theorem call_far (index : Nat) (offset : Addr)
    (actual : Position.source index = .branch true offset) : ¬(4994 ≤ index ∧ index ≤ 5000) := by
  intro near
  have instruction := corridor_instruction index near.1 near.2
  rw [actual] at instruction
  have casesIndex : index=4994 ∨ index=4995 ∨ index=4996 ∨ index=4997 ∨ index=4998 ∨ index=4999 ∨ index=5000 := by omega
  rcases casesIndex with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> cases instruction

theorem call_step (a : EntryInput) (leftBase rightBase host : Addr) (index next : Nat)
    (source target : FragmentV1Machine.State) (bound : index < 8985)
    (related : Related a leftBase rightBase host index source target)
    (offset : Addr) (actual : Position.source index = .branch true offset)
    (destination : (Word.exec (Position.source index) source).machine.pc = leftBase+BitVec.ofNat 64 (4*next)) :
    Related a leftBase rightBase host next
      (Word.exec (Position.source index) source) (Word.exec (Position.source index) target) := by
  have far := call_far index offset actual
  apply related_next a leftBase rightBase host index next source target bound related destination
  · rw [actual] at destination ⊢
    exact translated_relative leftBase rightBase index next offset source.machine target.machine
      related.sourcePC related.targetPC destination
  · change Registers _ (Arm64.exec _ _) (Arm64.exec _ _)
    rw [actual]
    change Registers _ {source.machine.writeX (Recipe.reg 30) (source.machine.pc+4) with pc := source.machine.pc+offset}
      {target.machine.writeX (Recipe.reg 30) (target.machine.pc+4) with pc := target.machine.pc+offset}
    apply registers_withPC
    apply assign_registers source.machine target.machine _ _ related.registers 30
    · intro tracked
      exact False.elim (tracked (Or.inl rfl))
    · intro r tracked _
      unfold ignored at *
      omega
  · rw [actual]
    change Tagged leftBase rightBase host (source.machine.pc+4) (target.machine.pc+4)
    refine ⟨index+1,Or.inr ⟨index,bound,⟨offset,actual⟩,rfl⟩,?_,?_⟩
    · rw [related.sourcePC]
      simp only [ControlExecution.origin,show index+1 ≠ 0 by omega,↓reduceIte,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
      rfl
    · rw [related.targetPC]
      simp only [ControlExecution.origin,show index+1 ≠ 0 by omega,↓reduceIte,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
      rfl
  · exact no_store_fields a leftBase rightBase host source target (related.memoryFields _ _ _ _ _ _ _)
      _ (by rw [actual]; rfl)

#print axioms adr_step
#print axioms call_step
end SClean.Split.Memory.Replay
