import SClean.PoolGeometry

/-!
[inferred] Entry descriptor shapes identify a real entry region and its layout
extent. Forwarded formal names and borrow modes do not change this geometry.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover named permission bounds from complete buffer provenance.
-/
namespace SClean.DescriptorGeometry
open Validator Showcase.FragmentV1 Lower.FragmentV1 BufferDescriptors
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Geometry (p : Program) (a : EntryInput) (b : Buffer) : Prop :=
  ∃ region ∈ entryRegions p a, region.name = b.region ∧ region.role = b.role ∧ region.base = b.base ∧
    ∃ layout, p.layout b.layout = .ok layout ∧ b.length*layout.stride = region.bytes ∧
      (b.role ≠ .source → b.role ≠ .constant → region.writable = true)

theorem entry (p : Program) (program : ProgramContract p) (a : EntryInput) (b : Buffer) (member : b ∈ entryBuffers p a) : Geometry p a b := by
  rcases program with ⟨_,_,_,_,_,_,stride,u8,token,refusal,level⟩
  unfold entryBuffers at member
  rcases List.mem_append.mp member with fixed | pool
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at fixed
    rcases fixed with rfl | rfl | rfl | rfl | rfl | rfl
    · exact ⟨⟨p.entry.source,.source,a.source,a.n+p.entry.paddingBytes,1,false⟩,by simp [entryRegions],rfl,rfl,rfl,sourceLayout,u8,by simp [sourceLayout],by intros impossible; exact False.elim (impossible rfl)⟩
    · exact ⟨⟨p.entry.tokens,.tokens,a.tokens,a.tokenCapacity*16,4,true⟩,by simp [entryRegions],rfl,rfl,rfl,tokenLayout,token,rfl,by intros; rfl⟩
    · exact ⟨⟨p.entry.refusals,.refusals,a.refusals,20*12,4,true⟩,by simp [entryRegions],rfl,rfl,rfl,refusalLayout,refusal,rfl,by intros; rfl⟩
    · exact ⟨⟨p.entry.levels,.levels,a.scratch,p.entry.levelCount*p.entry.levelStride,8,true⟩,by simp [entryRegions],rfl,rfl,rfl,levelLayout,level,by simp [levelLayout,stride],by intros; rfl⟩
    · exact ⟨⟨p.entry.saved,.saved,a.scratch+BitVec.ofNat 64 (p.entry.levelCount*p.entry.levelStride),p.entry.levelCount*p.entry.levelStride,8,true⟩,by simp [entryRegions],rfl,rfl,rfl,levelLayout,level,by simp [levelLayout,stride],by intros; rfl⟩
    · exact ⟨privateFrameRegion p a,privateFrameRegion_mem p a,rfl,rfl,rfl,sourceLayout,u8,by simp [sourceLayout,privateFrameRegion],by intros; rfl⟩
  · obtain ⟨region,regionMember,rfl⟩ := List.mem_map.mp pool
    have role : region.role = .constant := by
      obtain ⟨decl,declMember,matched⟩ := List.mem_filterMap.mp regionMember
      cases found : a.pools.find? (·.name == decl.name) with
      | none => simp only [found,Option.map_none] at matched; contradiction
      | some placement =>
        have equal : (⟨decl.name,.constant,placement.base,decl.bytes.length,decl.alignment,false⟩ : Region) = region := by
          exact Option.some.inj (by simpa only [found,Option.map_some] using matched)
        rw [←equal]
    exact ⟨region,List.mem_append_right _ regionMember,rfl,role,rfl,sourceLayout,u8,by simp [sourceLayout],
      by intro _ impossible; exact False.elim (impossible rfl)⟩

theorem from_shape (p : Program) (a : EntryInput) (b original : Buffer)
    (equal : shape b = shape original) (geometry : Geometry p a original) : Geometry p a b := by
  have region := congrArg Shape.region equal
  have role := congrArg Shape.role equal
  have base := congrArg Shape.base equal
  have length := congrArg Shape.length equal
  have layout := congrArg Shape.layout equal
  dsimp only [BufferDescriptors.shape] at region role base length layout
  obtain ⟨r,member,name,rRole,rBase,l,found,extent,mutable⟩ := geometry
  exact ⟨r,member,name.trans region.symm,rRole.trans role.symm,rBase.trans base.symm,l,
    by rw [layout]; exact found,by rw [length]; exact extent,by rw [role]; exact mutable⟩

theorem current (p : Program) (program : ProgramContract p) (a : EntryInput) (c : Config)
    (origins : ConfigShapes (fun descriptor => ∃ original ∈ entryBuffers p a, descriptor = shape original) c)
    (b : Buffer) (member : b ∈ c.frame.buffers) : Geometry p a b := by
  obtain ⟨original,present,equal⟩ := origins.1 b member
  exact from_shape p a b original equal (entry p program a original present)

#print axioms current
end SClean.DescriptorGeometry
