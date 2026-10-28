import SPromote.ImagePlacement
import Validator.Lower.FragmentV1.Paths

/-!
[inferred] Raw artifact entries suffice to turn a located, safe promoted path
into encoded completion. No source compiler success or old home relation is
attached to the post-promotion image.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose actual fetch, safety, ABI and observation at raw entries.
-/
namespace SPromote.PathCompletion
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem snapshot (a : EntryInput) (initial : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a initial) :
    initial.entry.input = a ∧ initial.entry.regions = entryRegions lexerS3 a ∧ initial.entry.machine = initial.machine := by
  rw [entry.canonical]
  exact ⟨rfl,rfl,rfl⟩

theorem complete (a : EntryInput) (initial : FragmentV1Machine.State) (instructions : List Arm64.Instr)
    (observation : Showcase.FragmentV1.Observation)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a initial)
    (contract : InputContract lexerS3 a initial.machine.mem)
    (located : Word.Located promotedImage instructions initial) (safe : Word.Safe instructions initial)
    (returned : (Word.execute instructions initial).machine.pc = initial.entry.machine.x 30)
    (observed : promotedImage.machine.observation a (Word.execute instructions initial) = some observation)
    (abi : ABIFrame initial.entry.machine (Word.execute instructions initial).machine) :
    MachineCompletion promotedImage a initial observation := by
  have snap := snapshot a initial entry
  have regions : initial.entry.regions = entryRegions lexerS3 initial.entry.input := by rw [snap.1]; exact snap.2.1
  have compatible : Word.CompatibleRegions initial := by
    rw [Word.CompatibleRegions,snap.2.1]
    exact contract.2.2.2.2.2.2.2.1
  have extent : initial.entry.input.imageBytes = 4*promotedImage.words.length := by rw [snap.1]; exact entry.extent
  have nowrap : initial.entry.input.imageBase.toNat+4*promotedImage.words.length ≤ 2^64 := by
    rw [snap.1,←entry.extent]
    exact entry.noWrap
  have fetched := Word.path_fetched lexerS3 promotedImage instructions initial promoted_placement
    (by simpa only [snap.1] using entry.placed) compatible regions
    (by simpa only [snap.1] using entry.aligned) nowrap extent located safe
  apply Word.completion_of_path promotedImage a initial instructions observation fetched.1 safe fetched.2
    (fun instruction member => promoted_placement.2.2.2.2.2.2.2.2.2.2.1 instruction
      (Word.located_member promotedImage instructions initial located instruction member))
    compatible snap.1 returned (by simpa only [snap.2.2] using entry.returnAligned) _ observed abi
  simpa only [snap.1,snap.2.2] using entry.returnOutside

#print axioms complete
end SPromote.PathCompletion
