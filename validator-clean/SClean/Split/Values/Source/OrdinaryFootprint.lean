import SClean.Split.Values.Source.PublicScope
import SPromote.PublicFootprint
import SPromote.NoImageBuffer

/-!
[inferred] A nonconstant public IR buffer belongs to a fixed caller region.
Its bytes avoid the entire fresh source image, including the constant pool.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain named read provenance across source placement.
-/
namespace SClean.Split.Values.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SPromote
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem pool_region_role (p : Program) (a : EntryInput) (region : Region)
    (member : region ∈ poolRegions p a) : region.role = .constant := by
  obtain ⟨pool,present,matched⟩ := List.mem_filterMap.mp member
  cases found : a.pools.find? (·.name == pool.name) with
  | none => simp only [found,Option.map_none] at matched; contradiction
  | some placement =>
    have same : (⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩ : Region) = region :=
      Option.some.inj (by simpa only [found,Option.map_some] using matched)
    rw [←same]

theorem ordinary_field_bytes (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (entry : ArtifactEntryFor lexerS3 SPromote.promotedImage.toArtifact a target)
    (ir : Config) (_regions : BufferProvenance.ConfigRegions (· ≠ "$image") ir)
    (name : Name) (buffer : Buffer) (field : Field) (address : Addr) (write : Bool) (site : Site)
    (_lookup : ir.frame.buffer name = .ok buffer) (nonprivate : buffer.role ≠ .frames)
    (allowed : Showcase.FragmentV1.AccessAllowed SInline.inlineProgram (ShiftedInput.source a) ir.state
      ⟨buffer.region,buffer.role,write,address,field.ty.bytes,site⟩)
    (nonconstant : buffer.role ≠ .constant) :
    ∀ byte, byte < field.ty.bytes → Byte a.frames a.imageBase (address+BitVec.ofNat 64 byte) := by
  have allowed : Showcase.FragmentV1.AccessAllowed lexerS3 (ShiftedInput.source a) ir.state
      ⟨buffer.region,buffer.role,write,address,field.ty.bytes,site⟩ := by
    simpa only [Showcase.FragmentV1.AccessAllowed,SInline.regions_eq] using allowed
  obtain ⟨region,member,_name,role,nowrap,lower,upper,_permission⟩ := allowed
  change region.base.toNat ≤ address.toNat at lower
  change address.toNat+field.ty.bytes ≤ region.base.toNat+region.bytes at upper
  have notConstant : region.role ≠ .constant := by simpa only [role] using nonconstant
  have notFrame : region.role ≠ .frames := by simpa only [role] using nonprivate
  have fixed : region ∈ ShiftedRegions.fixedRegions lexerS3 a := by
    rcases ShiftedCompatibility.classify lexerS3 a region member with image | common
    · subst region
      exact False.elim (notConstant rfl)
    · rcases List.mem_append.mp common with fixed | pool
      · exact fixed
      · exact False.elim (notConstant (pool_region_role lexerS3 a region pool))
  have original : region ∈ entryRegions lexerS3 a :=
    ShiftedCompatibility.common_member lexerS3 a region (List.mem_append_left _ fixed)
  have frameSeparate := privateFrameRegion_disjoint contract original notFrame
  have codeSeparate := PublicCode.fixed_separate a memory contract region fixed
  have extent := ShiftedBoundary.extent a target entry
  intro byte bound
  have inside : region.Contains (address+BitVec.ofNat 64 byte) := by
    rw [Region.Contains,Lower.add_toNat _ _ (by dsimp [Region.NoWrap] at nowrap; omega)]
    omega
  simp only [Region.Disjoint,privateFrameRegion,FrameRuntime.extent] at frameSeparate
  simp only [Region.Disjoint,ShiftedRegions.image,extent] at codeSeparate
  change region.base.toNat ≤ (address+BitVec.ofNat 64 byte).toNat ∧
    (address+BitVec.ofNat 64 byte).toNat < region.base.toNat+region.bytes at inside
  constructor <;> omega

#print axioms ordinary_field_bytes
end SClean.Split.Values.Source
