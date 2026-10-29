import SClean.ImagePlacement
import Validator.Lower.FragmentV1.Paths

/-!
[inferred] Any located safe path in the exact cleaned image gives a concrete
encoded completion, including safety, immutable bytes, external return and ABI.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close fetch and ghost obligations once the cleanup path is supplied.
-/
namespace SClean.PathCompletion
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem snapshot (a : EntryInput) (initial : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a initial) :
    initial.entry.input = a ∧ initial.entry.regions = entryRegions lexerS3 a ∧ initial.entry.machine = initial.machine := by
  rw [entry.canonical]
  exact ⟨rfl,rfl,rfl⟩

theorem complete (a : EntryInput) (initial : FragmentV1Machine.State) (instructions : List Arm64.Instr)
    (observation : Showcase.FragmentV1.Observation)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a initial)
    (contract : InputContract lexerS3 a initial.machine.mem)
    (located : Word.Located cleanImage instructions initial) (safe : Word.Safe instructions initial)
    (returned : (Word.execute instructions initial).machine.pc = initial.entry.machine.x 30)
    (observed : cleanImage.machine.observation a (Word.execute instructions initial) = some observation)
    (abi : ABIFrame initial.entry.machine (Word.execute instructions initial).machine) :
    MachineCompletion cleanImage a initial observation := by
  have snap := snapshot a initial entry
  have regions : initial.entry.regions = entryRegions lexerS3 initial.entry.input := by rw [snap.1]; exact snap.2.1
  have compatible : Word.CompatibleRegions initial := by
    rw [Word.CompatibleRegions,snap.2.1]
    exact contract.2.2.2.2.2.2.2.1
  have extent : initial.entry.input.imageBytes = 4*cleanImage.words.length := by rw [snap.1]; exact entry.extent
  have nowrap : initial.entry.input.imageBase.toNat+4*cleanImage.words.length ≤ 2^64 := by
    rw [snap.1,←entry.extent]
    exact entry.noWrap
  have fetched := Word.path_fetched lexerS3 cleanImage instructions initial clean_placement
    (by simpa only [snap.1] using entry.placed) compatible regions
    (by simpa only [snap.1] using entry.aligned) nowrap extent located safe
  apply Word.completion_of_path cleanImage a initial instructions observation fetched.1 safe fetched.2
    (fun instruction member => clean_placement.2.2.2.2.2.2.2.2.2.2.1 instruction
      (Word.located_member cleanImage instructions initial located instruction member))
    compatible snap.1 returned (by simpa only [snap.2.2] using entry.returnAligned) _ observed abi
  simpa only [snap.1,snap.2.2] using entry.returnOutside

#print axioms complete
end SClean.PathCompletion
