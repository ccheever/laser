import SClean.IRCheckRows
import SClean.LaneMemorySource

/-!
[inferred] Lane memory rows preserve the same actual IR control, heap, safety,
and readonly invariants as field accesses, checking the complete sixteen-byte
range through the proved lane-address and permission adapters.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — assemble both lane rows of pool-relocated replay.
-/
namespace SClean.IRLaneRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem load (a b : EntryInput) (sourcePool targetPool : Addr) (source target next : Config)
    (program : ProgramContract lexerS3) (sourceMemory targetMemory : Mem)
    (sourceContract : InputContract lexerS3 a sourceMemory) (targetContract : InputContract lexerS3 b targetMemory)
    (same : SPromote.ShiftedRegions.fixedRegions lexerS3 a = SPromote.ShiftedRegions.fixedRegions lexerS3 b)
    (sourcePools : poolRegions lexerS3 a = [⟨"$threshold",.constant,sourcePool,309,1,false⟩])
    (targetPools : poolRegions lexerS3 b = [⟨"$threshold",.constant,targetPool,309,1,false⟩])
    (origins : BufferDescriptors.ConfigShapes (fun descriptor => ∃ original ∈ entryBuffers lexerS3 a, descriptor = BufferDescriptors.shape original) source)
    (related : IRRelation.Related a sourcePool targetPool source target)
    (destination name : Name) (offset : Expr) (check : Check)
    (performed : performStmt lexerS3 source (.loadLane destination name offset check) = .ok (.next next)) :
    ∃ final, performStmt lexerS3 target (.loadLane destination name offset check) = .ok (.next final) ∧
      IRRelation.Related a sourcePool targetPool next final ∧ SafeTransition lexerS3 b target.state final.state ∧
      ImmutablePreserved lexerS3 b target.state.mem final.state.mem := by
  obtain ⟨heaps,memory,initialized,accesses,equal⟩ := related
  subst target
  obtain ⟨buffer,address,written,accessed,write,nextEq⟩ := LaneMemorySource.load lexerS3 source next destination name offset check performed
  subst next
  let field := LaneTransition.laneField
  let move : Addr → Addr := fun _ => targetPool
  have facts := RelocatedHeap.access_facts a sourcePool targetPool source (heap source.state memory initialized accesses)
    program sourcePools origins heaps
  let nextSource : Config := {source with state := recordAccess written buffer field address false check.site}
  let logs := LoadTransition.event move buffer field address check.site :: accesses
  let final := config move memory initialized logs nextSource
  have stepped := LaneTransition.load_target move lexerS3 a source memory initialized accesses facts
    destination name offset check buffer address written accessed write
  have framed := Hoare.write_frame source.frame source.state written destination (.lane128 (source.state.mem.readLE address 16)) write
  obtain ⟨layout,index,lookup,layoutEq,valid,addressEq,guard⟩ := LaneAccess.parts lexerS3 source.frame source.state name offset false buffer address accessed
  have member := BufferDescriptors.buffer_member source.frame name buffer lookup
  have geometry := GeometryRelocation.current a b sourcePool targetPool source program same sourcePools targetPools origins buffer member
  have targetAccess := LaneAccess.access move lexerS3 a source.frame source.state (heap source.state memory initialized accesses) facts name offset false
  rw [accessed] at targetAccess
  dsimp only [Except.map,LaneAccess.result] at targetAccess
  have permission := LanePermission.allowed lexerS3 b targetMemory targetContract (frame move source.frame)
    (heap source.state memory initialized accesses) name offset false (PoolExpressions.buffer move buffer)
    (AccessRelocation.moveAddress move buffer address) check.site geometry targetAccess
  refine ⟨final,stepped,?_,?_,?_⟩
  · exact ⟨PureMemory.heap a sourcePool targetPool source.state (heap source.state memory initialized accesses) nextSource.state
      heaps framed.1 framed.2.1 logs,memory,initialized,logs,rfl⟩
  · exact Or.inr ⟨LoadTransition.event move buffer field address check.site,rfl,permission⟩
  · intro region member readonly address inside
    rfl


theorem store (a b : EntryInput) (sourcePool targetPool : Addr) (source target next : Config)
    (program : ProgramContract lexerS3) (sourceMemory targetMemory : Mem)
    (sourceContract : InputContract lexerS3 a sourceMemory) (targetContract : InputContract lexerS3 b targetMemory)
    (same : SPromote.ShiftedRegions.fixedRegions lexerS3 a = SPromote.ShiftedRegions.fixedRegions lexerS3 b)
    (sourcePools : poolRegions lexerS3 a = [⟨"$threshold",.constant,sourcePool,309,1,false⟩])
    (targetPools : poolRegions lexerS3 b = [⟨"$threshold",.constant,targetPool,309,1,false⟩])
    (origins : BufferDescriptors.ConfigShapes (fun descriptor => ∃ original ∈ entryBuffers lexerS3 a, descriptor = BufferDescriptors.shape original) source)
    (related : IRRelation.Related a sourcePool targetPool source target)
    (name : Name) (offset expr : Expr) (check : Check)
    (performed : performStmt lexerS3 source (.storeLane name offset expr check) = .ok (.next next)) :
    ∃ final, performStmt lexerS3 target (.storeLane name offset expr check) = .ok (.next final) ∧
      IRRelation.Related a sourcePool targetPool next final ∧ SafeTransition lexerS3 b target.state final.state ∧
      ImmutablePreserved lexerS3 b target.state.mem final.state.mem := by
  obtain ⟨heaps,memory,init,accesses,equal⟩ := related
  subst target
  obtain ⟨buffer,address,value,accessed,evaluated,typed,nextEq⟩ := LaneMemorySource.store lexerS3 source next name offset expr check performed
  subst next
  let field := LaneTransition.laneField
  let move : Addr → Addr := fun _ => targetPool
  let current := heap source.state memory init accesses
  have facts := RelocatedHeap.access_facts a sourcePool targetPool source current program sourcePools origins heaps
  obtain ⟨layout,index,lookup,layoutEq,valid,addressEq,guard⟩ := LaneAccess.parts lexerS3 source.frame source.state name offset true buffer address accessed
  have member := BufferDescriptors.buffer_member source.frame name buffer lookup
  have sourceGeometry := facts.geometry buffer member
  have sourcePermission := LanePermission.allowed lexerS3 a sourceMemory sourceContract source.frame source.state name offset true
    buffer address check.site sourceGeometry accessed
  have role : buffer.role ≠ .constant := by
    obtain ⟨region,regionMember,regionName,regionRole,nowrap,lower,upper,permission⟩ := sourcePermission
    change region.role = buffer.role at regionRole
    rw [←regionRole]
    exact permission.2.2
  have targetGeometry := GeometryRelocation.current a b sourcePool targetPool source program same sourcePools targetPools origins buffer member
  rw [AccessComputations.nonconstant move buffer role] at targetGeometry
  have targetAccess := LaneAccess.access move lexerS3 a source.frame source.state current facts name offset true
  rw [accessed] at targetAccess
  simp only [Except.map,LaneAccess.result,AccessComputations.nonconstant move buffer role,
    AccessRelocation.moveAddress,role,↓reduceIte] at targetAccess
  have targetPermission := LanePermission.allowed lexerS3 b targetMemory targetContract (frame move source.frame) current name offset true
    buffer address check.site targetGeometry targetAccess
  have sourceImmutable := Hoare.store_immutable_of_allowed lexerS3 a source.state buffer field address value check.site
    sourceContract.2.2.2.2.2.2.2.1 sourcePermission typed
  have targetImmutable := Hoare.store_immutable_of_allowed lexerS3 b current buffer field address value check.site
    targetContract.2.2.2.2.2.2.2.1 targetPermission typed
  have leftMember : (⟨"$threshold",.constant,sourcePool,309,1,false⟩ : Region) ∈ entryRegions lexerS3 a := by
    rw [SPromote.ShiftedRegions.split,sourcePools]; simp
  have rightMember : (⟨"$threshold",.constant,targetPool,309,1,false⟩ : Region) ∈ entryRegions lexerS3 b := by
    rw [SPromote.ShiftedRegions.split,targetPools]; simp
  let nextSource : Config := {source with state := Hoare.storedState source.state buffer field address value check.site}
  let logs := StoreTransition.event buffer field address check.site :: accesses
  let final := config move (value.write memory address) (StoreTransition.initialized init address field.ty.bytes) logs nextSource
  have stepped := LaneTransition.store_target move lexerS3 a sourceMemory sourceContract source memory init accesses facts
    name offset expr check buffer address value accessed evaluated typed
  refine ⟨final,stepped,?_,?_,targetImmutable⟩
  · exact ⟨StoreHeap.related a b sourcePool targetPool source.state current heaps leftMember rightMember
      buffer field address value check.site sourceImmutable targetImmutable,
      value.write memory address,StoreTransition.initialized init address field.ty.bytes,logs,rfl⟩
  · exact Or.inr ⟨StoreTransition.event buffer field address check.site,rfl,targetPermission⟩


#print axioms load
#print axioms store
end SClean.IRLaneRows
