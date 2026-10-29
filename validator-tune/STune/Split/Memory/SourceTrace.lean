import STune.Split.Memory.State
import SClean.Split.Projection
import SClean.Split.Memory.Cleanup.Path

/-!
[inferred] Determinism identifies the clean trace in a tune Run with the
preceding layer's concrete projection. This adapter can transport that layer's
prefix invariants without importing any tune row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use actual located source execution rather than an arbitrary source completion.
-/
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

private theorem position_unique (base : Addr) (left right : Nat)
    (leftBound : left < 6027) (rightBound : right < 6027)
    (same : base+BitVec.ofNat 64 (4*left) = base+BitVec.ofNat 64 (4*right)) : left = right := by
  have cancel : BitVec.ofNat 64 (4*left) = BitVec.ofNat 64 (4*right) := by bv_omega
  have numeric := congrArg BitVec.toNat cancel
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega : 4*left < 2^64),
    Nat.mod_eq_of_lt (by omega : 4*right < 2^64)] at numeric
  omega

theorem located_unique (left right : List Arm64.Instr) (state : FragmentV1Machine.State) (host : Addr)
    (leftLocated : Word.Located SClean.cleanImage left state)
    (rightLocated : Word.Located SClean.cleanImage right state)
    (leftReturn : (Word.execute left state).machine.pc = host)
    (rightReturn : (Word.execute right state).machine.pc = host)
    (outside : ∀ index, index < 6027 → host ≠ state.entry.input.imageBase+BitVec.ofNat 64 (4*index)) :
    left = right := by
  induction left generalizing right state with
  | nil =>
    cases right with
    | nil => rfl
    | cons instruction rest =>
      obtain ⟨index,bound,_found,pc⟩ := rightLocated.1
      rw [SClean.DecodeFacts.instruction_count] at bound
      exact False.elim (outside index bound (leftReturn.symm.trans pc))
  | cons instruction rest ih =>
    cases right with
    | nil =>
      obtain ⟨index,bound,_found,pc⟩ := leftLocated.1
      rw [SClean.DecodeFacts.instruction_count] at bound
      exact False.elim (outside index bound (rightReturn.symm.trans pc))
    | cons other tail =>
      obtain ⟨leftIndex,leftBound,leftFound,leftPC⟩ := leftLocated.1
      obtain ⟨rightIndex,rightBound,rightFound,rightPC⟩ := rightLocated.1
      rw [SClean.DecodeFacts.instruction_count] at leftBound rightBound
      have same := position_unique state.entry.input.imageBase leftIndex rightIndex leftBound rightBound
        (leftPC.symm.trans rightPC)
      subst rightIndex
      have instructionEq : instruction = other := Option.some.inj (leftFound.symm.trans rightFound)
      subst other
      have tailEq := ih tail (Word.exec instruction state) leftLocated.2 rightLocated.2 leftReturn rightReturn outside
      exact congrArg (List.cons instruction) tailEq

theorem precedent (run : Run) : ∃ old : SClean.Split.Run,
    old.a = run.a ∧ old.target = Reference.state run.a run.target ∧ old.cleaned = run.instructions := by
  let source := Reference.state run.a run.target
  have admitted := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine run.a run.memory run.target run.machine
  have entry := Reference.artifact run.a run.target run.entry
  obtain ⟨old,a,_memory,target⟩ := SClean.Split.run_of_entry run.a source.machine.mem source admitted machine entry
  have control := SClean.Split.Control.proof old
  have located : Word.Located SClean.cleanImage old.cleaned source := by rw [←target]; exact control.1
  have returned : (Word.execute old.cleaned source).machine.pc = source.entry.machine.x 30 := by
    rw [←target]
    exact control.2
  have outside : ∀ index, index < 6027 → source.entry.machine.x 30 ≠ source.entry.input.imageBase+BitVec.ofNat 64 (4*index) := by
    intro index bound same
    apply entry.returnOutside
    have inside := Word.codePC_index lexerS3 SClean.cleanImage run.a SClean.clean_placement entry.aligned
      (by rw [←entry.extent]; exact entry.noWrap) index (by rw [SClean.DecodeFacts.instruction_count]; exact bound)
    have snapshot : source.entry.machine.x 30 = source.machine.x 30 := rfl
    rw [snapshot] at same
    rw [same]
    exact inside.2.1
  have instructions := located_unique old.cleaned run.instructions source (source.entry.machine.x 30)
    located run.located returned run.returned outside
  exact ⟨old,a,target,instructions⟩

#print axioms located_unique
#print axioms precedent
end STune.Split.Memory
