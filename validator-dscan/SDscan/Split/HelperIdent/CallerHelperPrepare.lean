import SDscan.Split.HelperIdent.CallerAtPrepare
import SDscan.Split.HelperIdent.HelperEntry

/-! [inferred] Fresh helper inputs and their initialization are produced by
the caller's exact save block, while descriptor values come from source typing.
-- @ref LLP 0002.003#34-producers — establish the independently callable scan contract.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def helperCopyOutputs : List Nat := [6,29,108384,108392,108424,108432]

 theorem helper_copy_cells (run : Run 0) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target)
    (values : ∀ q ∈ helperCopyOutputs,
      SPromote.WordView.view 3238 run.a.frames (Word.execute (callerHelperCopies.map Copy.instruction) source).machine q =
      SPromote.WordView.view 3238 run.a.frames (Word.execute (callerHelperCopies.map Copy.instruction) target).machine q) :
    ∀ off ∈ helperInputs, CellPair run.a off
      (Word.execute (callerHelperCopies.map Copy.instruction) source) (Word.execute (callerHelperCopies.map Copy.instruction) target) := by
  intro off member
  have baseSafe := (caller_blocks_checked callerHelperCopies (by simp [callerBlocks])).1
  simp only [helperInputs,List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl
  · exact fresh_copy_cell run.a source target callerHelperCopies 3 1048 paired.sourceBase paired.targetBase baseSafe (by decide +kernel) (values 108384 (by decide))
  · exact fresh_copy_cell run.a source target callerHelperCopies 4 1049 paired.sourceBase paired.targetBase baseSafe (by decide +kernel) (values 108392 (by decide))
  · exact fresh_copy_cell run.a source target callerHelperCopies 0 1053 paired.sourceBase paired.targetBase baseSafe (by decide +kernel) (values 108424 (by decide))
  · exact fresh_copy_cell run.a source target callerHelperCopies 0 1054 paired.sourceBase paired.targetBase baseSafe (by decide +kernel) (values 108432 (by decide))

 theorem helper_copy_initialized (run : Run 0) (source : FragmentV1Machine.State) (base : source.machine.x 6 = run.a.frames) :
    ∀ off ∈ helperInputs, SlotInitialized (Word.execute (callerHelperCopies.map Copy.instruction) source) (run.a.frames+BitVec.ofNat 64 off) := by
  have initialized := copies_initialized run.a source callerHelperCopies base (caller_blocks_checked callerHelperCopies (by simp [callerBlocks])).1
  have stored : ∀ off ∈ helperInputs, off ∈ copyStores callerHelperCopies := by decide +kernel
  exact fun off member => initialized off (stored off member)

 theorem caller_helper_prepare (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source)
    (roots : RootsEqual run.a source target)
    (scratch : ∀ q ∈ ([3,4] : List Nat), SPromote.WordView.view 3238 run.a.frames source.machine q = SPromote.WordView.view 3238 run.a.frames target.machine q)
    (sourcePC : source.machine.pc = run.a.imageBase+(8816#64)) (targetPC : target.machine.pc = run.a.imageBase+(8816#64)) :
    ∃ rest, CallerCopiesResult run code source target callerHelperCopies helperCopyOutputs rest := by
  apply caller_copies_transfer run code source target paired tail callerHelperCopies (by simp [callerBlocks]) helperCopyOutputs 77 23 caller_copy_pins.2.2.1 (by decide)
    (by rw [paired.sourceInput run source target]; exact sourcePC) (by rw [paired.targetInput run source target]; exact targetPC)
    (caller_copy_related run source target paired roots scratch callerHelperCopies helperCopyOutputs (by decide +kernel))
    (caller_foreign_ghosts run source target paired callerHelperCopies (by simp))

#print axioms caller_helper_prepare
end SDscan.Split.HelperIdent.Contextual
