import SClean.ReferenceCompletion

/-!
[inferred] The closed promotion headline supplies one matched IR/machine
observation at an admitted fresh placement. Preserve that exact witness so
pool relocation and machine cleanup use the same completed source run.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain actual shared completion witnesses across composition.
-/
namespace SClean.ReferenceWitness
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem paired (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    ∃ base, ReferenceEntry.Space a base target ∧ ∃ ir fuel result observation,
      entryStart lexerS3 (ReferenceEntry.input a base) (ReferenceEntry.state a base target).machine.mem = .ok ir ∧
      Showcase.FragmentV1.run lexerS3 fuel ir = result ∧ observeResult (ReferenceEntry.input a base) result = some observation ∧
      MachineCompletion SPromote.promotedImage (ReferenceEntry.input a base) (ReferenceEntry.state a base target) observation := by
  obtain ⟨base,space,ir,started,refined,abi⟩ := ReferenceCompletion.exists_reference a memory target contract machine entry
  rcases refined with ⟨_extent,_placed,irFuel,machineFuel,irResult,machineResult,observation,
    irRun,irObserved,machineRun,returned,machineObserved,_irSafe,_irImmutable,dataSafe,fetched,external,sp,link,immutable⟩
  have framed := abi machineFuel machineResult machineRun external
  exact ⟨base,space,ir,irFuel,irResult,observation,started,irRun,irObserved,machineFuel,machineResult,
    machineRun,returned,machineObserved,dataSafe,fetched,external,sp,link,immutable,framed.1,framed.2⟩

#print axioms paired
end SClean.ReferenceWitness
