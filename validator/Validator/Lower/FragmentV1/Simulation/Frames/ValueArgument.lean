import Validator.Lower.FragmentV1.Simulation.Frames.ExpressionProtection
import Validator.Lower.FragmentV1.Simulation.Frames.PrivateStore
import Validator.Lower.FragmentV1.Simulation.Frames.Resolution

/-!
[inferred] A value argument evaluates its actual expression, fills the exact
callee slot, and leaves every earlier prepared slot unchanged. Expression
correctness is the shared hypothesis; the following store is independently
proved from its encoded instructions and the allocation footprint.
-- @ref LLP 0002.003#34-producers — compose expression and parameter-store segments without a statement oracle.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem expression_end_aligned (image : Image) (ctx : Certificate.Context) (depth : Nat) (expr : Expr)
    (startByte endByte : Nat) (slice : ExpressionSlice image ctx depth expr startByte endByte) :
    endByte % 4 = 0 := by
  obtain ⟨_, output, labels, all, instructions, _, gathered, _, resolved, aligned, _, _⟩ := slice
  have endAt := gatherLabels_bytes output.items.reverse startByte {} labels endByte gathered
  have bytes := resolveItems_length output.items.reverse startByte labels all instructions resolved
  rw [← bytes] at endAt
  rw [endAt, Nat.add_mod, aligned]
  simp

theorem slotSame_trans (s m t : FragmentV1Machine.State) (addr : Addr)
    (first : SlotSame s m addr) (second : SlotSame m t addr) : SlotSame s t addr :=
  ⟨second.1.trans first.1, fun j hj => (second.2 j hj).trans (first.2 j hj)⟩

theorem encoded_value_argument (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State) (ctx : Certificate.Context)
    (expr : Expr) (startByte endByte : Nat) (value : Value)
    (context : ContextAt p image ir ctx) (data : DataRel p image a ir s)
    (slice : ExpressionSlice image ctx 0 expr startByte endByte)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 startByte)
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots)
    (storeSlice : ∀ j, j < (compactMemoryAt false .x 0 6 (callee.offset + offset)).length →
      image.intentions[endByte / 4 + j]? = (compactMemoryAt false .x 0 6 (callee.offset + offset))[j]?) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64
        (endByte + 4 * (compactMemoryAt false .x 0 6 (callee.offset + offset)).length) ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = valueBits value ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) ∧
      ∀ previous ∈ callee.slots, previous ≠ offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := by
  obtain ⟨evaluatedState, expressionSegment, endPC, valueAt, evaluatedData, preserved⟩ :=
    expression_preserves_prepared p candidate image static expressions a ir s ctx 0 expr startByte endByte value
      context data slice pc evaluated callee member (fresh ir.frame (by simp))
  have aligned := expression_end_aligned image ctx 0 expr startByte endByte slice
  obtain ⟨oldPC, original⟩ := data
  have base : evaluatedState.machine.x 6 = a.frames := by
    obtain ⟨_, related⟩ := evaluatedData
    exact related.frameBase
  let code := compactMemoryAt false .x 0 6 (callee.offset + offset)
  have located : Word.Located image code evaluatedState := by
    apply Word.located_of_linear_slice image code evaluatedState (endByte / 4)
      (compactMemoryAt_linear _ _ _ _ _) storeSlice
    have snapshot : evaluatedState.entry.input = a := by
      obtain ⟨_, related⟩ := evaluatedData
      exact related.snapshot.1
    rw [snapshot]
    have index : 4 * (endByte / 4) = endByte := by omega
    rw [index]
    exact endPC
  obtain ⟨t, same, storeSegment, storedData, stored, initialized⟩ :=
    encoded_argument_store p candidate image static a ir evaluatedState evaluatedData callee member fresh offset slot located
  refine ⟨t, expressionSegment.trans storeSegment, storedData, ?_, stored.trans valueAt, initialized, ?_⟩
  · rw [same, Word.execute_machine, linear_pc code evaluatedState.machine (compactMemoryAt_linear _ _ _ _ _), endPC]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  · intro previous hp different
    have before : SlotSame s evaluatedState (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := preserved previous hp
    have after : SlotSame evaluatedState t (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := by
      rw [same]
      exact store_slotSame a evaluatedState 0 _ _ base (by decide)
        (allocation_local_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
          callee member previous offset hp slot different)
    exact slotSame_trans s evaluatedState t _ before after

#print axioms expression_end_aligned
#print axioms encoded_value_argument

end Validator.Lower.FragmentV1.Simulation.Frames
