import SClean.Split.Memory.ReplayStep

/-!
[inferred] Replaying prefixes in a disjoint admitted source image proves
that ordinary source loads access a real caller range. The copied execution
comes from the closed promotion theorem, without another split-row proof.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect local relocation steps to arbitrary frozen source prefixes.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem snoc_induction {α : Type} {motive : List α → Prop}
    (nil : motive []) (append_singleton : ∀ head value, motive head → motive (head++[value]))
    (head : List α) : motive head := by
  have reversed (items : List α) : motive items.reverse := by
    induction items with
    | nil => exact nil
    | cons value items ih =>
      simpa only [List.reverse_cons] using append_singleton items.reverse value ih
  simpa only [List.reverse_reverse] using reversed head.reverse

theorem matching_head (run : Run) (twin : SourceTwin run) (head remaining : List Arm64.Instr)
    (split : twin.copy.instructions = head++remaining) (index : Nat) (bound : index < 8985)
    (related : Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) index (stateAt run head) (stateAt (twin.copy.asRun run) head)) :
    ∃ tail, remaining = Position.source index::tail := by
  cases remaining with
  | nil =>
    have returned := twin.copy.returned
    rw [split,List.append_nil] at returned
    exact False.elim (host_not_code (twin.copy.asRun run) index bound (returned.symm.trans related.targetPC))
  | cons instruction tail =>
    have located := twin.copy.located
    rw [split,Word.located_append] at located
    have actual := located_source (stateAt (twin.copy.asRun run) head) instruction located.2.1
    have indexEq := prefix_index (twin.copy.asRun run) head index bound related.targetPC
    rw [indexEq] at actual
    exact ⟨tail,by rw [actual.2]⟩

theorem prefix_related (run : Run) (twin : SourceTwin run) (head : List Arm64.Instr)
    (instruction : Arm64.Instr) (tail : List Arm64.Instr)
    (split : run.instructions = head++instruction::tail) :
    ∃ targetTail index, index < 8985 ∧ instruction = Position.source index ∧
      twin.copy.instructions = head++instruction::targetTail ∧
      Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
        (run.target.machine.x 30) index (stateAt run head) (stateAt (twin.copy.asRun run) head) := by
  induction head using snoc_induction generalizing instruction tail with
  | nil =>
    have related := replay_initial run twin.copy.base twin.copy.space
    have located := run.located
    rw [split] at located
    have actual := located_source (ReferenceEntry.state run.a run.base run.target) instruction located.1
    have indexEq : sourceIndex (ReferenceEntry.state run.a run.base run.target) = 0 :=
      sourceIndex_of_pc _ 0 (by decide) (by simp [ReferenceEntry.state,ReferenceEntry.raw,ReferenceEntry.input,lift])
    rw [indexEq] at actual
    obtain ⟨targetTail,copyHead⟩ := matching_head run twin [] twin.copy.instructions rfl 0 (by decide) related
    refine ⟨targetTail,0,by decide,actual.2,?_,related⟩
    simpa only [List.nil_append,actual.2] using copyHead
  | @append_singleton head previous ih =>
    have oldSplit : run.instructions = head++previous::instruction::tail := by
      simpa only [List.append_assoc,List.singleton_append] using split
    obtain ⟨copyRest,index,bound,previousEq,copySplit,related⟩ := ih previous (instruction::tail) oldSplit
    have located := run.located
    rw [split,Word.located_append] at located
    obtain ⟨next,nextBound,actual,nextPC⟩ := Source.source_instruction (stateAt run (head++[previous])) instruction located.2.1
    have destination : (Word.exec (Position.source index) (stateAt run head)).machine.pc =
        BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next) := by
      rw [Word.execute_entry] at nextPC
      rw [stateAt_snoc,previousEq] at nextPC
      exact nextPC
    have advanced := advance run twin head (instruction::tail) copyRest index next bound nextBound related
      (by simpa only [←previousEq] using oldSplit) (by simpa only [←previousEq] using copySplit) destination
    have nextRelated : Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
        (run.target.machine.x 30) next (stateAt run (head++[previous])) (stateAt (twin.copy.asRun run) (head++[previous])) := by
      rw [stateAt_snoc,stateAt_snoc,previousEq]
      exact advanced
    have nextCopySplit : twin.copy.instructions = (head++[previous])++copyRest := by
      simpa only [List.append_assoc,List.singleton_append] using copySplit
    obtain ⟨targetTail,nextHead⟩ := matching_head run twin (head++[previous]) copyRest nextCopySplit next nextBound nextRelated
    refine ⟨targetTail,next,nextBound,actual.symm,?_,nextRelated⟩
    rw [nextHead,actual] at nextCopySplit
    exact nextCopySplit

#print axioms prefix_related
end SClean.Split.Memory.Replay
