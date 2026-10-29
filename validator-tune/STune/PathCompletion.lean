import STune.Placement
import SClean.ExecutablePath

/-! [inferred] Every safe located tuned path gives an encoded completion.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive fetch, immutable and reserved obligations from actual execution.
-/
namespace STune.PathCompletion
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem snapshot (a : EntryInput) (initial : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 tunedImage.toArtifact a initial) :
    initial.entry.input = a ∧ initial.entry.regions = entryRegions lexerS3 a ∧ initial.entry.machine = initial.machine := by
  rw [entry.canonical]
  exact ⟨rfl,rfl,rfl⟩

theorem complete (a : EntryInput) (initial : FragmentV1Machine.State) (instructions : List Arm64.Instr)
    (observation : Observation) (entry : ArtifactEntryFor lexerS3 tunedImage.toArtifact a initial)
    (contract : InputContract lexerS3 a initial.machine.mem)
    (located : Word.Located tunedImage instructions initial) (safe : Word.Safe instructions initial)
    (returned : (Word.execute instructions initial).machine.pc = initial.entry.machine.x 30)
    (observed : tunedImage.machine.observation a (Word.execute instructions initial) = some observation)
    (abi : ABIFrame initial.entry.machine (Word.execute instructions initial).machine) :
    MachineCompletion tunedImage a initial observation := by
  have snap := snapshot a initial entry
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 tunedImage a initial contract entry
  have fetched := Word.path_fetched lexerS3 tunedImage instructions initial tuned_placement
    runtime.placed runtime.compatible runtime.regions runtime.aligned runtime.nowrap runtime.extent located safe
  apply Word.completion_of_path tunedImage a initial instructions observation fetched.1 safe fetched.2
    (fun instruction member => tuned_placement.2.2.2.2.2.2.2.2.2.2.1 instruction
      (Word.located_member tunedImage instructions initial located instruction member))
    runtime.compatible snap.1 returned (by simpa only [snap.2.2] using entry.returnAligned) _ observed abi
  simpa only [snap.1,snap.2.2] using entry.returnOutside

#print axioms complete
end STune.PathCompletion
