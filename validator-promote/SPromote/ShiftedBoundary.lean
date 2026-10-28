import SPromote.ShiftedEntry
import SPromote.ShiftedRegions
import SPromote.OverlayRelation
import SPromote.InitialBoundary

/-!
[inferred] Real target entries start the checked promotion invariant against
an actual shifted source image, for arbitrary caller private bytes.
-- @ref LLP 0002.003#118-s4-the-route — discharge the initial placement, byte and ghost relation.
-/
namespace SPromote.ShiftedBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem extent (a : EntryInput) (target : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) : a.imageBytes = 4*9063 := by
  rw [entry.extent,DecodeFacts.word_count]

theorem initialized (a : EntryInput) (target : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) (address : Addr)
    (outside : ¬ (a.imageBase.toNat ≤ address.toNat ∧ address.toNat < a.imageBase.toNat+4*8985)) :
    (ShiftedEntry.state a target).initialized address = target.initialized address := by
  have initial : target.initialized = entryInitialized lexerS3 a := by rw [entry.canonical]; rfl
  change entryInitialized lexerS3 (ShiftedInput.source a) address = target.initialized address
  rw [initial]
  exact ShiftedRegions.initialized lexerS3 a (ShiftedEntry.target_no_wrap a target entry) (extent a target entry) address outside

theorem related (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) :
    Boundary.Related a.frames a.imageBase (target.machine.x 30) 0 0 (ShiftedEntry.state a target) target := by
  have nowrap := ShiftedEntry.target_no_wrap a target entry
  have extent := extent a target entry
  have targetPC := entry.pc
  change target.machine.pc = a.imageBase+(0 : Addr) at targetPC
  have targetPC : target.machine.pc = a.imageBase := targetPC.trans (BitVec.add_zero _)
  rcases machine with ⟨_,_,_,_,_,_,_,_,base⟩
  apply InitialBoundary.related a.frames a.imageBase (target.machine.x 30) (ShiftedEntry.state a target) target
    rfl targetPC rfl rfl base rfl rfl rfl
  · intro address domain
    exact OverlayRelation.data a target.machine.mem entry.placed nowrap address domain
  · intro address domain
    exact initialized a target entry address domain.2
  · intro offset bound
    exact OverlayRelation.outside_code a target.machine.mem entry.placed nowrap _
      (ShiftedRegions.frame_outside_code a memory contract extent offset bound)
  · intro offset bound before
    rw [←initialized a target entry _ (ShiftedRegions.frame_outside_code a memory contract extent offset bound)]
    exact before

theorem regions (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) :
    SafetyTransfer.Regions (ShiftedEntry.state a target) target := by
  have snapshot := PathCompletion.snapshot a target entry
  intro region member
  change region ∈ entryRegions lexerS3 (ShiftedInput.source a) at member
  obtain ⟨other,otherMember,nowrap,lower,upper,role,writable⟩ := ShiftedRegions.covers lexerS3 a memory contract
    (ShiftedEntry.target_no_wrap a target entry) (extent a target entry) region member
  exact ⟨other,by rw [snapshot.2.1]; exact otherMember,nowrap,lower,upper,role,writable⟩

#print axioms related
#print axioms regions
end SPromote.ShiftedBoundary
