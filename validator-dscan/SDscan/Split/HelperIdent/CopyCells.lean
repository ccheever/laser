import SDscan.Split.HelperIdent.CopyPair
import SPromote.CopySafety

/-! [inferred] Actual caller spills initialize fresh private input/result
homes independently of their stale incoming payload and ghost contents.
-- @ref LLP 0002.003#34-producers — derive fresh callee homes from checked caller copies.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem fresh_copy_cell (a : EntryInput) (source target : FragmentV1Machine.State)
    (operations : List (Copy 3238)) (input : Fin 31) (slot : Fin 3238)
    (sourceBase : source.machine.x 6 = a.frames) (targetBase : target.machine.x 6 = a.frames)
    (baseSafe : ∀ op ∈ operations, op.baseSafe) (stored : Copy.store input slot ∈ operations)
    (value : SPromote.WordView.view 3238 a.frames (Word.execute (operations.map Copy.instruction) source).machine (SPromote.ScalarMachine.slotName slot) =
      SPromote.WordView.view 3238 a.frames (Word.execute (operations.map Copy.instruction) target).machine (SPromote.ScalarMachine.slotName slot)) :
    CellPair a (8*slot.val) (Word.execute (operations.map Copy.instruction) source) (Word.execute (operations.map Copy.instruction) target) := by
  have left := SPromote.CopySafety.spill_sequence_initializes a.frames source operations input slot baseSafe sourceBase stored
  have right := SPromote.CopySafety.spill_sequence_initializes a.frames target operations input slot baseSafe targetBase stored
  refine ⟨?_,?_⟩
  · simpa only [SPromote.ScalarMachine.slotName,SPromote.WordView.slot] using value
  · intro byte bound
    rw [left byte bound,right byte bound]

#print axioms fresh_copy_cell
end SDscan.Split.HelperIdent.Contextual
