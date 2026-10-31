import SDscan.Split.HelperIdent.CallerAtReload

/-! [inferred] The final caller reloads recover the complete live join
interface from shared saves and the helper's fresh result cell.
-- @ref LLP 0002.003#34-producers — drop dead private scalar result homes.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

 theorem caller_after_inputs : ∀ q ∈ copyNeeds callerAfter callerRoots,
    q ∈ [6,29]++callerSharedNames++[108440] := by decide +kernel
 theorem caller_after_loads : ∀ off ∈ copyLoads callerAfter, off ∈ callerSharedOffsets++[8440] := by decide +kernel

 theorem caller_after (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source)
    (cell : CellPair run.a 8440 source target)
    (sourcePC : source.machine.pc = run.a.imageBase+(8912#64)) (targetPC : target.machine.pc = run.a.imageBase+(8912#64)) :
    ∃ rest, CallerCopiesResult run code source target callerAfter callerRoots rest := by
  apply caller_copies_transfer run code source target paired tail callerAfter (by simp [callerBlocks]) callerRoots 101 17 caller_copy_pins.2.2.2 (by decide)
    (by rw [paired.sourceInput run source target]; exact sourcePC) (by rw [paired.targetInput run source target]; exact targetPC)
  · intro q member
    have selected := caller_after_inputs q member
    simp only [List.mem_append,List.mem_singleton] at selected
    rcases selected with (base | shared) | rfl
    · exact base_pointer_views run source target paired q base
    · exact caller_shared_word run source target paired q shared
    · exact cell_word run.a source target 8440 (by decide) (by decide) cell
  · intro off member j jb
    have selected := caller_after_loads off member
    simp only [List.mem_append,List.mem_singleton] at selected
    rcases selected with shared | rfl
    · exact caller_shared_ghost run source target paired off shared j jb
    · exact cell.2 j jb

#print axioms caller_after
end SDscan.Split.HelperIdent.Contextual
