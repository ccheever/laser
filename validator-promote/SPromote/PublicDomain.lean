import SPromote.Boundary
import Validator.Lower.FragmentV1.Safety
import S4Shape.V2.RootMemory.Observation

/-!
[inferred] Public writable output bytes are disjoint from both the private
arena and the complete immutable image. Thus the machine relation's framed
byte equality covers every byte read by the scanner's final observation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve the actual initialized output observation.
-/
namespace SPromote.PublicDomain
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem outside_interval (region : Region) (base : Addr) (bytes : Nat)
    (separate : region.Disjoint ⟨"private",.frames,base,bytes,8,true⟩)
    (address : Addr) (inside : region.Contains address) :
    ¬ (base.toNat ≤ address.toNat ∧ address.toNat < base.toNat+bytes) := by
  simp only [Region.Disjoint,Region.Contains] at separate inside
  omega

theorem writable_data (a : EntryInput) (memory : Mem) (region : Region)
    (contract : InputContract lexerS3 a memory) (member : region ∈ entryRegions lexerS3 a)
    (writable : region.writable = true) (nonprivate : region.role ≠ .frames)
    (extent : 4*8985 ≤ a.imageBytes) (address : Addr) (inside : region.Contains address) :
    Boundary.DataByte a.frames a.imageBase address := by
  have frame := privateFrameRegion_disjoint contract member nonprivate
  have frameSeparate : region.Disjoint (privateFrameRegion lexerS3 a) := by
    simpa only [Region.Disjoint,or_comm] using frame
  have imageMember : (⟨"$image",.constant,a.imageBase,a.imageBytes,4,false⟩ : Region) ∈ entryRegions lexerS3 a := by
    simp [entryRegions]
  have distinct : region ≠ (⟨"$image",.constant,a.imageBase,a.imageBytes,4,false⟩ : Region) := by
    intro same
    have wrong := congrArg Region.writable same
    simp only [writable] at wrong
    contradiction
  have compatible := contract.2.2.2.2.2.2.2.1 region member _ imageMember distinct
  have image := Word.disjoint_writable_readonly region _ compatible writable rfl
  have frameOut : ¬ (a.frames.toNat ≤ address.toNat ∧ address.toNat < a.frames.toNat+25904) := by
    have bound : 25904 ≤ lexerS3.entry.frameBytes := by decide +kernel
    simp only [privateFrameRegion,Region.Disjoint,Region.Contains] at frameSeparate inside
    omega
  have imageOut : ¬ (a.imageBase.toNat ≤ address.toNat ∧ address.toNat < a.imageBase.toNat+a.imageBytes) := by
    simp only [Region.Disjoint,Region.Contains] at image inside
    omega
  exact ⟨frameOut,by omega⟩

theorem output_bytes (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (extent : 4*8985 ≤ a.imageBytes)
    (source target : FragmentV1Machine.State) (frame code host : Addr)
    (frameEq : frame = a.frames) (codeEq : code = a.imageBase)
    (returned : Boundary.Returned frame code host source target) :
    (∀ i, i < 16*a.tokenCapacity →
      source.machine.mem (a.tokens+BitVec.ofNat 64 i) = target.machine.mem (a.tokens+BitVec.ofNat 64 i) ∧
      source.initialized (a.tokens+BitVec.ofNat 64 i) = target.initialized (a.tokens+BitVec.ofNat 64 i)) ∧
    (∀ i, i < 240 →
      source.machine.mem (a.refusals+BitVec.ofNat 64 i) = target.machine.mem (a.refusals+BitVec.ofNat 64 i) ∧
      source.initialized (a.refusals+BitVec.ofNat 64 i) = target.initialized (a.refusals+BitVec.ofNat 64 i)) := by
  subst frame
  subst code
  have tokenMember := S4Shape.V2.RootMemory.token_member a
  have refusalMember := S4Shape.V2.RootMemory.refusal_member a
  constructor
  · intro i bound
    have nowrap := (contract.2.2.2.2.2.2.1 _ tokenMember).1
    have inside := Hoare.CoreRules.region_offset_contains _ nowrap i (by
      change i < a.tokenCapacity*16
      omega)
    have domain := writable_data a memory _ contract tokenMember rfl (by change BufferRole.tokens ≠ .frames; decide) extent _ inside
    exact ⟨returned.memory _ domain,returned.initialized _ domain⟩
  · intro i bound
    have nowrap := (contract.2.2.2.2.2.2.1 _ refusalMember).1
    have inside := Hoare.CoreRules.region_offset_contains _ nowrap i bound
    have domain := writable_data a memory _ contract refusalMember rfl (by change BufferRole.refusals ≠ .frames; decide) extent _ inside
    exact ⟨returned.memory _ domain,returned.initialized _ domain⟩

#print axioms writable_data
#print axioms output_bytes
end SPromote.PublicDomain
