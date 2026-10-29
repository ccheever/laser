import SClean.HeapEntry

/-!
[inferred] Reached descriptors map to genuine target entry regions. Ordinary
regions are identical; a constant descriptor's retained shape identifies the
one threshold pool, whose target base is canonical for the cleaned artifact.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive target access permission from transported descriptor geometry.
-/
namespace SClean.GeometryRelocation
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem fixed (p : Program) (a : EntryInput) (region : Region) (member : region ∈ entryRegions p a) (role : region.role ≠ .constant) :
    region ∈ SPromote.ShiftedRegions.fixedRegions p a := by
  rw [SPromote.ShiftedRegions.split] at member
  rcases List.mem_append.mp member with common | special
  · exact common
  · rcases List.mem_cons.mp special with rfl | pool
    · exact False.elim (role rfl)
    · exact False.elim (role (InitialGhost.pool_constant p a region pool))

theorem public_geometry (move : Addr → Addr) (p : Program) (source target : EntryInput) (b : Buffer)
    (same : SPromote.ShiftedRegions.fixedRegions p source = SPromote.ShiftedRegions.fixedRegions p target)
    (role : b.role ≠ .constant) (geometry : DescriptorGeometry.Geometry p source b) :
    DescriptorGeometry.Geometry p target (buffer move b) := by
  rw [AccessComputations.nonconstant move b role]
  obtain ⟨region,member,name,regionRole,base,layout,layoutFound,extent,mutable⟩ := geometry
  have regionRoleNot : region.role ≠ .constant := by rw [regionRole]; exact role
  have common := fixed p source region member regionRoleNot
  rw [same] at common
  exact ⟨region,(by rw [SPromote.ShiftedRegions.split]; exact List.mem_append_left _ common),name,regionRole,base,layout,layoutFound,extent,mutable⟩

theorem pool_geometry (p : Program) (program : ProgramContract p) (target : EntryInput) (pool : Addr) (b : Buffer)
    (pools : poolRegions p target = [⟨"$threshold",.constant,pool,309,1,false⟩])
    (role : b.role = .constant) (name : b.region = "$threshold") (layout : b.layout = "u8") (length : b.length = 309) :
    DescriptorGeometry.Geometry p target (buffer (fun _ => pool) b) := by
  let region : Region := ⟨"$threshold",.constant,pool,309,1,false⟩
  have member : region ∈ entryRegions p target := by rw [SPromote.ShiftedRegions.split,pools]; simp [region]
  refine ⟨region,member,name.symm,role.symm,?_,sourceLayout,?_,?_,?_⟩
  · simp [region,buffer,role]
  · change p.layout b.layout = .ok sourceLayout
    rw [layout]
    exact program.2.2.2.2.2.2.2.1
  · change b.length*1 = 309
    rw [length]
  · intro _ impossible
    exact False.elim (impossible role)

theorem current (source target : EntryInput) (sourcePool targetPool : Addr) (c : Config)
    (program : ProgramContract lexerS3)
    (same : SPromote.ShiftedRegions.fixedRegions lexerS3 source = SPromote.ShiftedRegions.fixedRegions lexerS3 target)
    (sourcePools : poolRegions lexerS3 source = [⟨"$threshold",.constant,sourcePool,309,1,false⟩])
    (targetPools : poolRegions lexerS3 target = [⟨"$threshold",.constant,targetPool,309,1,false⟩])
    (origins : BufferDescriptors.ConfigShapes (fun descriptor => ∃ original ∈ entryBuffers lexerS3 source, descriptor = BufferDescriptors.shape original) c)
    (b : Buffer) (member : b ∈ c.frame.buffers) :
    DescriptorGeometry.Geometry lexerS3 target (buffer (fun _ => targetPool) b) := by
  by_cases role : b.role = .constant
  · obtain ⟨name,base,length,layout⟩ := PoolGeometry.lexer_constant source c sourcePool sourcePools origins b member role
    exact pool_geometry lexerS3 program target targetPool b targetPools role name layout length
  · exact public_geometry (fun _ => targetPool) lexerS3 source target b same role
      (DescriptorGeometry.current lexerS3 program source c origins b member)

#print axioms current
end SClean.GeometryRelocation
