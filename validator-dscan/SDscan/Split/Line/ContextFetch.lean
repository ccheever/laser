import SDscan.Split.Line.SourceHead

/-! [inferred] Every actual predecessor instruction other than entry 76
is unchanged in the final image. The new line gap cannot be a source fetch.
-- @ref LLP 0002.003#34-producers — transport actual decoded words, excluding zero holes.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
private instance : Inhabited Instr := ⟨.branch false 0⟩

theorem source_line_holes : ∀ i : Fin 16, codeAt (4360+i.val) = none := by decide +kernel

theorem source_unchanged (index : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) (other : index ≠ 76) : changedAt 3 index = false := by
  by_cases gap : 4360 ≤ index ∧ index < 4376
  · have position : 4360+(index-4360) = index := by omega
    have hole := source_line_holes ⟨index-4360,by omega⟩
    rw [position,actual] at hole
    contradiction
  · change decide (index = 76 ∨ (4360 ≤ index ∧ index < 4376)) = false
    apply decide_eq_false_iff_not.mpr
    intro either
    exact either.elim other gap

theorem unchanged_word (index : Nat) (bound : index < 4423) (same : changedAt 3 index = false) :
    (after 3).words[index]! = (before 3).words[index]! := by
  have getter := WordTransport.unchanged 3 ⟨index/64,by omega⟩ ⟨index%64,by omega⟩
  have position : 64*(index/64)+index%64 = index := by omega
  simp only [position] at getter
  change (imageAt 4).words[index]! = (imageAt 3).words[index]!
  rw [word_getter 3 index (by omega),word_getter 4 index (by omega)]
  exact (getter same).symm

theorem unchanged_decode (state : FragmentV1Machine.State)
    (placed : Placed (after 3).words state.entry.input.imageBase state.machine.mem)
    (index : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) (other : index ≠ 76)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*index)) :
    Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some instruction := by
  have count : (after 3).words.length = 6105 := word_count 4
  have located := placed index (by omega)
  have same := unchanged_word index bound (source_unchanged index bound instruction actual other)
  rw [getElem!_pos (after 3).words index (by omega)] at same
  rw [pc,located,same]
  have checked := demand_checked index bound
  simp only [demandCheck,Bool.and_eq_true] at checked
  have decoded := of_decide_eq_true checked.1
  change Arm64.decode ((imageAt 3).words[index]!) = some instruction
  rw [word_getter 3 index (by omega)]
  exact decoded.symm.trans actual

theorem unchanged_codePC (base pc : Addr)
    (valid : CodePC (before 3).words (before 3).codeBitmap base pc) :
    CodePC (after 3).words (after 3).codeBitmap base pc := by
  have sourceCount : (before 3).words.length = 6105 := word_count 3
  have targetCount : (after 3).words.length = 6105 := word_count 4
  have bitmap : (before 3).codeBitmap = (after 3).codeBitmap := rfl
  simpa only [CodePC,InsideImage,sourceCount,targetCount,bitmap] using valid

#print axioms unchanged_decode
#print axioms unchanged_codePC
end SDscan.Split.Line
