import STune.Split.Control.Cursor

/-!
[inferred] The checked partition supplies a cursor at a discovered successor;
internal source instructions have exactly the next source coordinate.
-- @ref LLP 0002.003#34-producers — turn the finite replay into a decreasing trace cursor.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem block_bounds (number : Nat) (bound : number < 964) :
    (blockAt number).start < (blockAt number).stop ∧ (blockAt number).stop ≤ 6027 := by
  have within : number < proposal.blocks.size := by rw [ValueSound.block_count]; exact bound
  have checked := (ValueSound.checked number bound).1
  unfold Checker.block at checked
  rw [Array.getElem?_eq_getElem within] at checked
  simp only [Option.getD_some,Bool.and_eq_true,decide_eq_true_eq] at checked
  simpa only [blockAt,Array.getElem?_eq_getElem within,Option.getD_some] using checked.1.1.1.1

theorem cursor_at (verified : ∀ n, n < 964 → replayCheck (blockAt n) = true) (index : Nat) (block : Block)
    (found : proposal.blocks.find? (fun next => next.start == index) = some block) :
    ∃ cursor : Cursor, cursor.block = block ∧ cursor.index = index ∧ cursor.offset = 0 ∧
      cursor.before = replayInitial block := by
  obtain ⟨key,number,within,same,_prior⟩ := Array.find?_eq_some_iff_getElem.mp found
  have bound : number < 964 := by rw [←ValueSound.block_count]; exact within
  have chosen : blockAt number = block := by
    simp only [blockAt,Array.getElem?_eq_getElem within,Option.getD_some,same]
  have limits := block_bounds number bound
  let cursor : Cursor := {
    number := number, bound := bound, replayed := verified number bound, offset := 0,
    inside := by omega,
    before := replayInitial (blockAt number), reached := rfl }
  refine ⟨cursor,chosen,?_,rfl,by rw [←chosen]⟩
  change (blockAt number).start+0 = index
  rw [chosen,Nat.add_zero]
  exact beq_iff_eq.mp key

def Cursor.next (cursor : Cursor)
    (inside : cursor.offset+1 < cursor.block.stop-cursor.block.start)
    (after : Symbolic.Pair) (reached : blockPrefix cursor.block (cursor.offset+1) = some after) : Cursor :=
  {cursor with offset := cursor.offset+1,inside := inside,before := after,reached := reached}

theorem Cursor.internal (cursor : Cursor)
    (inside : cursor.offset+1 < cursor.block.stop-cursor.block.start) :
    Checker.internal (source cursor.index) = true := by
  have within : cursor.number < proposal.blocks.size := by rw [ValueSound.block_count]; exact cursor.bound
  have checked := cursor.partition
  unfold Checker.block at checked
  rw [Array.getElem?_eq_getElem within] at checked
  simp only [Option.getD_some,Bool.and_eq_true] at checked
  have checked : (List.range (cursor.block.stop-cursor.block.start-1)).all
      (fun offset => Checker.internal (source (cursor.block.start+offset))) = true := by
    simpa only [Cursor.block,blockAt,Array.getElem?_eq_getElem within,Option.getD_some] using checked.1.2
  exact List.all_eq_true.mp checked cursor.offset (List.mem_range.mpr (by omega))

theorem internal_next (index : Nat) (internal : Checker.internal (source index) = true) :
    realNext index = (if index+1 < 6027 then [index+1] else []) := by
  unfold realNext
  generalize actual : source index = instruction at internal ⊢
  cases instruction <;> first | rfl | contradiction

theorem Cursor.last_index (cursor : Cursor)
    (last : cursor.offset+1 = cursor.block.stop-cursor.block.start) : cursor.index = cursor.block.stop-1 := by
  have limits := cursor.bounds
  change cursor.block.start+cursor.offset = cursor.block.stop-1
  omega

theorem Cursor.output_successor (cursor : Cursor) (after : Symbolic.Pair)
    (last : cursor.offset+1 = cursor.block.stop-cursor.block.start)
    (reached : blockPrefix cursor.block (cursor.offset+1) = some after)
    (index : Nat) (member : index ∈ realNext cursor.index) :
    ∃ block, proposal.blocks.find? (fun next => next.start == index) = some block ∧ replayIncoming block after = true := by
  have output := cursor.finished last after reached
  unfold replayOutput at output
  rw [←cursor.last_index last] at output
  have edge := List.all_eq_true.mp output index member
  cases found : proposal.blocks.find? (fun next => next.start == index) with
  | none => simp only [found,Bool.false_eq_true] at edge
  | some block => exact ⟨block,rfl,by simpa only [found] using edge⟩

end STune.Split.Control
