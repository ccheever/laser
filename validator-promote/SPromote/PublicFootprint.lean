import SPromote.PublicCode
import SPromote.AccessClass

/-!
[inferred] Actual checked public IR accesses produce the byte footprint
needed by the encoded promotion simulation, including code exclusion.
-- @ref LLP 0002.003#118-s4-the-route — derive public access scope from source permission and concrete image placement.
-/
namespace SPromote.PublicFootprint
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem common (a : EntryInput) (region : Region)
    (member : region ∈ entryRegions lexerS3 (ShiftedInput.source a)) (name : region.name ≠ "$image") :
    region ∈ entryRegions lexerS3 a := by
  rcases ShiftedCompatibility.classify lexerS3 a region member with image | fixed
  · exact False.elim (name (congrArg Region.name image))
  · exact ShiftedCompatibility.common_member lexerS3 a region fixed

theorem byte (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target)
    (ir : Showcase.FragmentV1.State) (event : Showcase.FragmentV1.Access)
    (allowed : Showcase.FragmentV1.AccessAllowed lexerS3 (ShiftedInput.source a) ir event)
    (nonprivate : event.role ≠ .frames) (named : event.region ≠ "$image")
    (index : Nat) (bound : index < event.bytes) :
    Boundary.DataByte a.frames a.imageBase (event.addr+BitVec.ofNat 64 index) := by
  obtain ⟨region,member,name,role,nowrap,lower,upper,_permission⟩ := allowed
  have nonframe : region.role ≠ .frames := by simpa only [role] using nonprivate
  have regionName : region.name ≠ "$image" := by simpa only [name] using named
  have old := common a region member regionName
  have separate := privateFrameRegion_disjoint contract old nonframe
  have inside : region.Contains (event.addr+BitVec.ofNat 64 index) := by
    rw [Region.Contains,Lower.add_toNat _ _ (by dsimp [Region.NoWrap] at nowrap; omega)]
    omega
  refine ⟨?_,PublicCode.outside a memory target contract entry _ ⟨region,old,nonframe,regionName,inside⟩⟩
  simp only [Region.Disjoint,privateFrameRegion,FrameRuntime.extent] at separate
  change region.base.toNat ≤ (event.addr+BitVec.ofNat 64 index).toNat ∧
    (event.addr+BitVec.ofNat 64 index).toNat < region.base.toNat+region.bytes at inside
  omega

theorem classified (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target)
    (ir : Showcase.FragmentV1.State) (event : Showcase.FragmentV1.Access)
    (allowed : Showcase.FragmentV1.AccessAllowed lexerS3 (ShiftedInput.source a) ir event)
    (nonprivate : event.role ≠ .frames) (named : event.region ≠ "$image") :
    AccessClass.Classified a.frames a.imageBase Context.proposal.taken ⟨!event.write,event.addr,event.bytes⟩ :=
  Or.inl (byte a memory target contract entry ir event allowed nonprivate named)

#print axioms classified
end SPromote.PublicFootprint
