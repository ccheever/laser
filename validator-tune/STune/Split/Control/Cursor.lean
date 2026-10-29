import STune.ValueSound
import STune.Split.Control.Replay

/-!
[inferred] A cursor records a successful blockPrefix of the checked block replay.
Its measure is the source offset, including erased target instructions.
-- @ref LLP 0002.003#34-producers — consume the checked block partition along the actual source trace.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] proposal

def blockRows (block : Block) : List Nat := replayRows block
def blockStep (block : Block) (values : Symbolic.Pair) (offset : Nat) : Option Symbolic.Pair :=
  replayStep block values offset

def blockPrefix (block : Block) (offset : Nat) : Option Symbolic.Pair :=
  ((blockRows block).take offset).foldlM (blockStep block) (replayInitial block)

structure Cursor where
  number : Nat
  bound : number < 964
  replayed : replayCheck (blockAt number) = true
  offset : Nat
  inside : offset < (blockAt number).stop-(blockAt number).start
  before : Symbolic.Pair
  reached : blockPrefix (blockAt number) offset = some before

def Cursor.block (cursor : Cursor) : Block := blockAt cursor.number
def Cursor.index (cursor : Cursor) : Nat := cursor.block.start+cursor.offset

theorem Cursor.accepted (cursor : Cursor) : Symbolic.check cursor.block = true :=
  (ValueSound.checked cursor.number cursor.bound).2

theorem Cursor.partition (cursor : Cursor) : Checker.block cursor.number = true :=
  (ValueSound.checked cursor.number cursor.bound).1

theorem Cursor.bounds (cursor : Cursor) : cursor.block.start ≤ cursor.index ∧
    cursor.index < cursor.block.stop ∧ cursor.index < 6027 := by
  have within : cursor.number < proposal.blocks.size := by rw [ValueSound.block_count]; exact cursor.bound
  have checked := cursor.partition
  unfold Checker.block at checked
  rw [Array.getElem?_eq_getElem within] at checked
  simp only [Option.getD_some,Bool.and_eq_true,decide_eq_true_eq] at checked
  have size := checked.1.1.1.1
  have size : cursor.block.start < cursor.block.stop ∧ cursor.block.stop ≤ 6027 := by
    simpa only [Cursor.block,blockAt,Array.getElem?_eq_getElem within,Option.getD_some] using size
  have inside := cursor.inside
  change cursor.offset < cursor.block.stop-cursor.block.start at inside
  dsimp only [Cursor.index]
  omega

theorem Cursor.execution (cursor : Cursor) : ∃ final,
    (blockRows cursor.block).foldlM (blockStep cursor.block) (replayInitial cursor.block) = some final ∧
    replayOutput cursor.block final = true := by
  have checked := cursor.replayed
  change replayCheck cursor.block = true at checked
  simp only [replayCheck,Bool.and_eq_true] at checked
  cases ran : replayExecute cursor.block with
  | none => simp only [ran,Bool.false_eq_true] at checked; exact False.elim checked.2
  | some final =>
    refine ⟨final,ran,?_⟩
    simpa only [ran] using checked.2

theorem Cursor.split_rows (cursor : Cursor) :
    blockRows cursor.block = (blockRows cursor.block).take cursor.offset ++
      cursor.offset::(blockRows cursor.block).drop (cursor.offset+1) := by
  have bound : cursor.offset < (blockRows cursor.block).length := by
    simpa only [Cursor.block,blockRows,replayRows,List.length_range] using cursor.inside
  have split := List.take_append_drop cursor.offset (blockRows cursor.block)
  rw [List.drop_eq_getElem_cons bound] at split
  simpa only [blockRows,replayRows,List.getElem_range] using split.symm

theorem Cursor.step (cursor : Cursor) : ∃ after,
    Symbolic.step cursor.index cursor.before = some after ∧
    blockPrefix cursor.block (cursor.offset+1) = some after ∧
    replayBranchRow cursor.index cursor.before = true := by
  have reached : blockPrefix cursor.block cursor.offset = some cursor.before := cursor.reached
  obtain ⟨final,ran,_output⟩ := cursor.execution
  rw [cursor.split_rows,List.foldlM_append] at ran
  change ((blockPrefix cursor.block cursor.offset).bind _) = some final at ran
  rw [reached] at ran
  dsimp only [Option.bind] at ran
  cases first : blockStep cursor.block cursor.before cursor.offset with
  | none => simp only [List.foldlM_cons,first,Bind.bind,Option.bind] at ran; contradiction
  | some after =>
    have success : replayBranchRow cursor.index cursor.before = true ∧
        Symbolic.step cursor.index cursor.before = some after := by
      unfold blockStep replayStep at first
      split at first
      · exact ⟨by assumption,first⟩
      · contradiction
    refine ⟨after,success.2,?_,success.1⟩
    have bound : cursor.offset < (blockRows cursor.block).length := by
      simpa only [Cursor.block,blockRows,replayRows,List.length_range] using cursor.inside
    unfold blockPrefix
    rw [List.take_succ_eq_append_getElem bound,List.foldlM_append]
    change ((blockPrefix cursor.block cursor.offset).bind _) = some after
    rw [reached]
    simp only [Option.bind,blockRows,replayRows,List.getElem_range,List.foldlM_cons,first,List.foldlM_nil]
    rfl

theorem Cursor.finished (cursor : Cursor) (last : cursor.offset+1 = cursor.block.stop-cursor.block.start)
    (after : Symbolic.Pair) (reached : blockPrefix cursor.block (cursor.offset+1) = some after) :
    replayOutput cursor.block after = true := by
  obtain ⟨final,ran,output⟩ := cursor.execution
  unfold blockPrefix at reached
  rw [last,show cursor.block.stop-cursor.block.start = (blockRows cursor.block).length by
    simp only [blockRows,replayRows,List.length_range],List.take_length] at reached
  have same := Option.some.inj (reached.symm.trans ran)
  rw [same]
  exact output

#print axioms Cursor.step
end STune.Split.Control
