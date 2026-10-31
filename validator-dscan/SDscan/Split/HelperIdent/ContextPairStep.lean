import SDscan.Split.HelperIdent.ContextInputs

/-! [inferred] Shared metadata for each unchanged physical step. The checked
image retains reserved registers independently of the live value relation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain one actual target path and canonical snapshots.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem target_input (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State) (pair : Pair run index source target) :
    target.entry.input = run.a := by
  rw [pair.targetEntry,run.entry.canonical]
  rfl

theorem source_input (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State) (pair : Pair run index source target) :
    source.entry.input = run.a := by
  rw [pair.sourceEntry]
  rfl

theorem ordinary_located (run : Run 0) (index : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target) :
    Word.Located localImage [Typing.instruction index] target := by
  refine ⟨⟨index,by rw [local_instruction_count]; exact bound,normal_literal index bound reached,?_⟩,trivial⟩
  rw [target_input run index source target pair]
  exact pair.targetPC

theorem step_pair (run : Run 0) (index point : Nat) (bound : index < 4359)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (pc : (Arm64.exec (Typing.instruction index) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*point))
    (pcSame : (Arm64.exec (Typing.instruction index) source.machine).pc = (Arm64.exec (Typing.instruction index) target.machine).pc)
    (memory : SPromote.MemoryFrame.EqualOn (Common run.a) (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target))
    (live : ∀ q ∈ (row point).live,
      SPromote.WordView.view 3238 run.a.frames (Arm64.exec (Typing.instruction index) source.machine) q =
        SPromote.WordView.view 3238 run.a.frames (Arm64.exec (Typing.instruction index) target.machine) q)
    (homes : ∀ offset ∈ (row point).homes, CellPair run.a offset
      (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target)) :
    Pair run point (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target) := by
  have frame := ordinary_reserved index bound
  refine ⟨pair.sourceEntry,pair.targetEntry,pc,pcSame.symm.trans pc,
    (frame source.machine).2.1.trans pair.sourceBase,(frame target.machine).2.1.trans pair.targetBase,
    (frame source.machine).1.trans (pair.stack.trans (frame target.machine).1.symm),memory,live,homes⟩

#print axioms step_pair
end SDscan.Split.HelperIdent.Contextual
