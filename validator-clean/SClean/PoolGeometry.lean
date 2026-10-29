import SClean.BufferDescriptors
import SClean.ReferenceContract

/-!
[inferred] Complete descriptor provenance implies every reached constant buffer
has the canonical pool's base, extent, and byte layout, even after forwarding
under a different formal name.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the geometry needed for positive pool-read transport.
-/
namespace SClean.PoolGeometry
open Validator Showcase.FragmentV1 Lower.FragmentV1
open BufferDescriptors
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem entry_constant (p : Program) (a : EntryInput) (b : Buffer)
    (member : b ∈ entryBuffers p a) (role : b.role = .constant) :
    ∃ region ∈ poolRegions p a, shape b = ⟨region.name,.constant,region.base,region.bytes,"u8"⟩ := by
  unfold entryBuffers at member
  rcases List.mem_append.mp member with fixed | pool
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at fixed
    rcases fixed with rfl | rfl | rfl | rfl | rfl | rfl <;> cases role
  · obtain ⟨region,regionMember,rfl⟩ := List.mem_map.mp pool
    exact ⟨region,regionMember,rfl⟩

theorem current_constant (p : Program) (a : EntryInput) (c : Config)
    (origins : ConfigShapes (fun descriptor => ∃ entry ∈ entryBuffers p a, descriptor = shape entry) c)
    (b : Buffer) (member : b ∈ c.frame.buffers) (role : b.role = .constant) :
    ∃ region ∈ poolRegions p a, shape b = ⟨region.name,.constant,region.base,region.bytes,"u8"⟩ := by
  obtain ⟨entry,entryMember,equal⟩ := origins.1 b member
  have entryRole : entry.role = .constant := (congrArg Shape.role equal).symm.trans role
  obtain ⟨region,regionMember,entryShape⟩ := entry_constant p a entry entryMember entryRole
  exact ⟨region,regionMember,equal.trans entryShape⟩

theorem lexer_constant (a : EntryInput) (c : Config) (base : Addr)
    (pools : poolRegions lexerS3 a = [⟨"$threshold",.constant,base,309,1,false⟩])
    (origins : ConfigShapes (fun descriptor => ∃ entry ∈ entryBuffers lexerS3 a, descriptor = shape entry) c)
    (b : Buffer) (member : b ∈ c.frame.buffers) (role : b.role = .constant) :
    b.region = "$threshold" ∧ b.base = base ∧ b.length = 309 ∧ b.layout = "u8" := by
  obtain ⟨region,regionMember,equal⟩ := current_constant lexerS3 a c origins b member role
  rw [pools] at regionMember
  have regionEq := List.mem_singleton.mp regionMember
  subst region
  exact ⟨congrArg Shape.region equal,congrArg Shape.base equal,congrArg Shape.length equal,congrArg Shape.layout equal⟩

theorem clean_pools (a : EntryInput) (target : FragmentV1Machine.State)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    poolRegions lexerS3 a = [⟨"$threshold",.constant,a.imageBase+BitVec.ofNat 64 24108,309,1,false⟩] := by
  unfold poolRegions
  rw [entry.pools]
  rfl

#print axioms current_constant
#print axioms lexer_constant
#print axioms clean_pools
end SClean.PoolGeometry
