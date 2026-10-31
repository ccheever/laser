import SDscan.Split.HelperIdent.CallerFront
import SDscan.Split.HelperIdent.CallerShared
import SDscan.Split.HelperIdent.CallerAtInvoke
import SDscan.Split.HelperIdent.CommonWords

/-! [inferred] Actual vendor saves freshly establish byte-at's three input
homes. No incoming private-home equality or initialization is assumed.
-- @ref LLP 0002.003#34-producers — derive the helper call context from predecessor copies.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def atCopyOutputs : List Nat := [6,29,102224,102272,102280]

 theorem at_copy_cells (run : Run 0) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target)
    (values : ∀ q ∈ atCopyOutputs,
      SPromote.WordView.view 3238 run.a.frames (Word.execute (callerAtCopies.map Copy.instruction) source).machine q =
      SPromote.WordView.view 3238 run.a.frames (Word.execute (callerAtCopies.map Copy.instruction) target).machine q) :
    ∀ off ∈ [2224,2272,2280], CellPair run.a off
      (Word.execute (callerAtCopies.map Copy.instruction) source) (Word.execute (callerAtCopies.map Copy.instruction) target) := by
  intro off member
  have baseSafe := (caller_blocks_checked callerAtCopies (by simp [callerBlocks])).1
  simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl
  · exact fresh_copy_cell run.a source target callerAtCopies 3 278 paired.sourceBase paired.targetBase baseSafe (by decide +kernel) (values 102224 (by decide))
  · exact fresh_copy_cell run.a source target callerAtCopies 0 284 paired.sourceBase paired.targetBase baseSafe (by decide +kernel) (values 102272 (by decide))
  · exact fresh_copy_cell run.a source target callerAtCopies 0 285 paired.sourceBase paired.targetBase baseSafe (by decide +kernel) (values 102280 (by decide))

 theorem caller_at_prepare (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source)
    (roots : RootsEqual run.a source target) (scratch : ∀ q ∈ ([3,4] : List Nat), SPromote.WordView.view 3238 run.a.frames source.machine q = SPromote.WordView.view 3238 run.a.frames target.machine q)
    (sourcePC : source.machine.pc = run.a.imageBase+(8548#64)) (targetPC : target.machine.pc = run.a.imageBase+(8548#64)) :
    ∃ rest, CallerCopiesResult run code source target callerAtCopies atCopyOutputs rest := by
  apply caller_copies_transfer run code source target paired tail callerAtCopies (by simp [callerBlocks]) atCopyOutputs 10 22 caller_copy_pins.1 (by decide)
    (by rw [paired.sourceInput run source target]; exact sourcePC) (by rw [paired.targetInput run source target]; exact targetPC)
    (caller_copy_related run source target paired roots scratch callerAtCopies atCopyOutputs (by decide +kernel))
    (caller_foreign_ghosts run source target paired callerAtCopies (by simp))

 theorem at_copies_pc (s : FragmentV1Machine.State) :
    (Word.execute (callerAtCopies.map Copy.instruction) s).machine.pc = s.machine.pc+(88#64) := by
  rw [Word.execute_machine]
  exact Recipe.linear_pc _ _ (caller_blocks_checked callerAtCopies (by simp [callerBlocks])).2.2.2

#print axioms caller_at_prepare
end SDscan.Split.HelperIdent.Contextual
