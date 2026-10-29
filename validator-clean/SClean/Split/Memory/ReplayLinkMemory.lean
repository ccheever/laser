import SClean.Split.Memory.ReplayNormalMemory

/-!
[inferred] LR spill slots hold corresponding code origins. Their payloads
may differ while all ordinary bytes and every caller initialization ghost
remain related.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — isolate relocated saved-link payloads from ordinary data equality.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem link_memory_step (run : Run) (twin : SourceTwin run) (head : List Arm64.Instr)
    (sourceTail targetTail : List Arm64.Instr) (index next : Nat)
    (bound : index < 8985) (nextBound : next < 8985)
    (related : Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) index (stateAt run head) (stateAt (twin.copy.asRun run) head))
    (sourceSplit : run.instructions = head++Position.source index::sourceTail)
    (targetSplit : twin.copy.instructions = head++Position.source index::targetTail)
    (load : Bool) (slot : Fin 3238) (member : 8*slot.val ∈ SPromote.Context.links)
    (actual : Position.source index = .memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
    (destination : (Word.exec (Position.source index) (stateAt run head)).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) next
      (Word.exec (Position.source index) (stateAt run head))
      (Word.exec (Position.source index) (stateAt (twin.copy.asRun run) head)) := by
  have poolAfter := prefix_pool run twin (head++[Position.source index]) sourceTail targetTail
    (by simpa only [List.append_assoc,List.singleton_append] using sourceSplit)
    (by simpa only [List.append_assoc,List.singleton_append] using targetSplit)
  rw [stateAt_snoc,stateAt_snoc] at poolAfter
  apply memory_related run.a _ _ _ index next _ _ bound nextBound related load .x 30 6
    (BitVec.ofNat 64 (8*slot.val)) (by decide) actual destination
  · intro _ tracked
    exact False.elim (tracked (Or.inl rfl))
  · rw [actual]
    cases load with
    | true =>
      apply private_link_load run.a.frames _ _ _ _ _ slot related.sourceBase related.targetBase member related.words
      have safe := prefix_safe run head _ sourceTail sourceSplit
      rw [actual] at safe
      have allowed := safe ⟨true,(stateAt run head).machine.x 6+BitVec.ofNat 64 (8*slot.val),8⟩ (by
        simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
      obtain ⟨_,_,_,_,_,_,initialized⟩ := allowed
      change ∀ byte, byte < 8 →
        (stateAt run head).initialized ((stateAt run head).machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true at initialized
      have first := initialized 0 (by decide)
      rw [related.sourceBase] at first
      have zero : run.a.frames+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 0 =
          run.a.frames+BitVec.ofNat 64 (8*slot.val) := by bv_omega
      rw [zero] at first
      exact first
    | false =>
      dsimp only [Word.exec]
      rw [show (30 : Arm64.Reg) = Recipe.reg (30 : Fin 31) from rfl,
        show (6 : Arm64.Reg) = Recipe.reg (6 : Fin 31) from rfl,
        Recipe.store_offset _ .x 30 6 _ (by decide),Recipe.store_offset _ .x 30 6 _ (by decide)]
      exact related.link
  · rw [actual] at poolAfter ⊢
    cases load with
    | true => exact no_store_fields run.a _ _ _ _ _ (related.memoryFields _ _ _ _ _ _ _) _ rfl
    | false =>
      have sameBase : (stateAt run head).machine.x 6 = (stateAt (twin.copy.asRun run) head).machine.x 6 :=
        related.sourceBase.trans related.targetBase.symm
      refine ⟨?_,same_store_ghosts run.a _ _ related.ghosts .x 30 6 _ sameBase,
        private_link_store run.a.frames _ _ _ _ _ slot related.sourceBase related.targetBase
          (frame_nowrap run) related.words related.link,poolAfter⟩
      intro address ordinary
      have left := link_store_frame run.a _ slot member related.sourceBase address ordinary
      have right := link_store_frame run.a _ slot member related.targetBase address ordinary
      exact left.1.trans ((related.memory address ordinary).trans right.1.symm)

#print axioms link_memory_step
end SClean.Split.Memory.Replay
