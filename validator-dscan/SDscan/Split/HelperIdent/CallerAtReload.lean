import SDscan.Split.HelperIdent.CallerShared
import SDscan.Split.HelperIdent.CommonWords

/-! [inferred] The vendor reload block recovers all live registers from its
shared saves and byte-at's freshly initialized private result word.
-- @ref LLP 0002.003#34-producers — rejoin after the actual byte-at result.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def atReloadOutputs := callerRoots++[3]

theorem at_reload_inputs : ∀ q ∈ copyNeeds callerAtReloads atReloadOutputs,
    q ∈ [6,29]++callerSharedNames++[102288] := by decide +kernel
 theorem at_reload_loads : ∀ off ∈ copyLoads callerAtReloads, off ∈ callerSharedOffsets++[2288] := by decide +kernel

 theorem base_pointer_views (run : Run 0) (source target : FragmentV1Machine.State) (paired : GateMeta run source target)
    (q : Nat) (member : q ∈ [6,29]) :
    SPromote.WordView.view 3238 run.a.frames source.machine q = SPromote.WordView.view 3238 run.a.frames target.machine q := by
  simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  · exact (SPromote.WordView.register 3238 run.a.frames _ 6).trans ((paired.sourceBase.trans paired.targetBase.symm).trans (SPromote.WordView.register 3238 run.a.frames _ 6).symm)
  · exact (SPromote.WordView.register 3238 run.a.frames _ 29).trans (paired.framePointer.trans (SPromote.WordView.register 3238 run.a.frames _ 29).symm)

 theorem caller_at_reload (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source)
    (cell : CellPair run.a 2288 source target)
    (sourcePC : source.machine.pc = run.a.imageBase+(8640#64)) (targetPC : target.machine.pc = run.a.imageBase+(8640#64)) :
    ∃ rest, CallerCopiesResult run code source target callerAtReloads atReloadOutputs rest := by
  apply caller_copies_transfer run code source target paired tail callerAtReloads (by simp [callerBlocks]) atReloadOutputs 33 18 caller_copy_pins.2.1 (by decide)
    (by rw [paired.sourceInput run source target]; exact sourcePC) (by rw [paired.targetInput run source target]; exact targetPC)
  · intro q member
    have selected := at_reload_inputs q member
    simp only [List.mem_append,List.mem_singleton] at selected
    rcases selected with (base | shared) | rfl
    · exact base_pointer_views run source target paired q base
    · exact caller_shared_word run source target paired q shared
    · exact cell_word run.a source target 2288 (by decide) (by decide) cell
  · intro off member j jb
    have selected := at_reload_loads off member
    simp only [List.mem_append,List.mem_singleton] at selected
    rcases selected with shared | rfl
    · exact caller_shared_ghost run source target paired off shared j jb
    · exact cell.2 j jb

 theorem at_reload_roots (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State) (rest : List Instr)
    (result : CallerCopiesResult run code source target callerAtReloads atReloadOutputs rest) :
    RootsEqual run.a (Word.execute (callerAtReloads.map Copy.instruction) source) (Word.execute (callerAtReloads.map Copy.instruction) target) := by
  intro q member
  have value := result.values q.val (List.mem_append_left _ member)
  simpa only [SPromote.WordView.register] using value

#print axioms caller_at_reload
end SDscan.Split.HelperIdent.Contextual
