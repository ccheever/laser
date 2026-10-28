import SClean.Split.Memory.ReplayMemoryShape

/-!
[inferred] Non-link loads read equal caller bytes or corresponding pool
bytes; non-link stores write equal values at equal caller addresses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — combine actual permissions with source replay byte equality.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem stateAt_snoc (run : Run) (head : List Arm64.Instr) (instruction : Arm64.Instr) :
    stateAt run (head++[instruction]) = Word.exec instruction (stateAt run head) := by
  unfold stateAt
  rw [Word.execute_append]
  rfl

theorem normal_memory_step (run : Run) (twin : SourceTwin run) (head : List Arm64.Instr)
    (sourceTail targetTail : List Arm64.Instr) (index next : Nat)
    (bound : index < 8985) (nextBound : next < 8985)
    (related : Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) index (stateAt run head) (stateAt (twin.copy.asRun run) head))
    (sourceSplit : run.instructions = head++Position.source index::sourceTail)
    (targetSplit : twin.copy.instructions = head++Position.source index::targetTail)
    (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (actual : Position.source index = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (ordinary : input.val ≠ 30)
    (outside : SPromote.Scope.Outside run.a.frames SPromote.Context.links
      ((stateAt run head).machine.x base+offset) size.bytes)
    (destination : (Word.exec (Position.source index) (stateAt run head)).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) next
      (Word.exec (Position.source index) (stateAt run head))
      (Word.exec (Position.source index) (stateAt (twin.copy.asRun run) head)) := by
  have baseNotLink := memory_base_not_link index bound load size input base offset actual
  have poolAfter := prefix_pool run twin (head++[Position.source index]) sourceTail targetTail
    (by simpa only [List.append_assoc,List.singleton_append] using sourceSplit)
    (by simpa only [List.append_assoc,List.singleton_append] using targetSplit)
  rw [stateAt_snoc,stateAt_snoc] at poolAfter
  apply memory_related run.a _ _ _ index next _ _ bound nextBound related load size input base offset scalar actual destination
  · intro isLoad _
    subst load
    by_cases pool : index = 4996
    · subst index
      obtain ⟨_,rfl,rfl,rfl,rfl⟩ := memory_pool_form true size input base offset actual
      exact pool_read_prefix run twin head sourceTail targetTail related sourceSplit targetSplit
    · have same := memory_register run.a _ _ _ index _ _ related true size input base offset actual pool base baseNotLink
      have range := common_read_range run twin head sourceTail targetTail index bound related size input base offset
        actual pool baseNotLink sourceSplit targetSplit
      unfold LoadInterpretation.value
      rw [←same]
      congr 1
      apply Lower.readLE_congr
      intro byte byteBound
      exact related.memory _ ⟨caller_bytes run.a _ _ range byte byteBound,outside byte byteBound⟩
  · rw [actual]
    dsimp only [Word.exec]
    have avoids : load = true → input ≠ (30 : Fin 31) := by
      intro _ same
      exact ordinary (congrArg Fin.val same)
    rw [SPromote.MemoryResources.register _ load size input base 30 offset scalar avoids,
      SPromote.MemoryResources.register _ load size input base 30 offset scalar avoids]
    exact related.link
  · rw [actual] at poolAfter ⊢
    cases load with
    | true =>
      exact no_store_fields run.a _ _ _ _ _ (related.memoryFields _ _ _ _ _ _ _) _ rfl
    | false =>
      have far := store_far index size (Recipe.reg input) (Recipe.reg base) offset actual
      have notPool : index ≠ 4996 := by omega
      have sameAddress := memory_register run.a _ _ _ index _ _ related false size input base offset actual notPool base baseNotLink
      have sameValue := memory_register run.a _ _ _ index _ _ related false size input base offset actual notPool input ordinary
      refine ⟨common_store_memory run.a _ _ related.memory size input base offset scalar sameAddress sameValue,
        same_store_ghosts run.a _ _ related.ghosts size input base offset sameAddress,?_,poolAfter⟩
      apply link_pairs_outside run.a.frames _ _ _ _ _ _ _ related.words
      · intro address bytes stored
        simp only [Arm64.Conformance.stores,Arm64.address,Recipe.read_reg,List.mem_singleton,Prod.mk.injEq] at stored
        rcases stored with ⟨rfl,rfl⟩
        exact outside
      · intro address bytes stored
        simp only [Arm64.Conformance.stores,Arm64.address,Recipe.read_reg,List.mem_singleton,Prod.mk.injEq] at stored
        rcases stored with ⟨rfl,rfl⟩
        rw [←sameAddress]
        exact outside

#print axioms normal_memory_step
end SClean.Split.Memory.Replay
