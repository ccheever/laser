import SClean.InitialGhost
import SClean.HeapEntry
import SPromote.MemoryFrame

/-!
[inferred] Name the ordinary caller regions separately from both relocated
images. The public machine domain excludes private frames; its initial proof
also establishes the stronger ordinary-domain equality needed by initial live
frame-word interpretation. Reuse the existing memory/ghost equality relation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — state a feasible memory invariant for differently placed images and dead private values.
-/
namespace SClean.MachineMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev EqualOn := SPromote.MemoryFrame.EqualOn

def Ordinary (a : EntryInput) (address : Addr) : Prop := ∃ region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a, region.Contains address

def Visible (a : EntryInput) (address : Addr) : Prop :=
  ∃ region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a, region.role ≠ .frames ∧ region.Contains address

theorem ordinary_entry (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) (space : ReferenceEntry.Space a base target) :
    EqualOn (Ordinary a) (ReferenceEntry.state a base target) target := by
  have sourceContract := ReferenceContract.admitted a memory target contract machine entry space
  have initialized : target.initialized = entryInitialized lexerS3 a := machine.2.1
  intro address visible
  obtain ⟨region,member,inside⟩ := visible
  refine ⟨ReferenceEntry.preserve a base target space region member address inside,?_⟩
  change entryInitialized lexerS3 (ReferenceEntry.input a base) address = target.initialized address
  rw [initialized]
  exact InitialGhost.reference a base memory target contract sourceContract region member address inside

theorem visible_entry (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) (space : ReferenceEntry.Space a base target) :
    EqualOn (Visible a) (ReferenceEntry.state a base target) target := by
  intro address visible
  obtain ⟨region,member,_nonprivate,inside⟩ := visible
  exact ordinary_entry a base memory target contract machine entry space address ⟨region,member,inside⟩

#print axioms ordinary_entry
end SClean.MachineMemory
