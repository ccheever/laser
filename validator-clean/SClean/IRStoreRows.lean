import SClean.IRFieldRows
import SClean.StoreHeap

/-!
[inferred] The successful store row preserves both the actual control relation
and the relocated heap. Source and target readonly proofs use original entry
contracts, rather than assuming mutable heaps still satisfy those contracts.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — assemble common-store safety and immutable pool preservation.
-/
namespace SClean.IRStoreRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem store (a b : EntryInput) (sourcePool targetPool : Addr) (source target next : Config)
    (program : ProgramContract lexerS3) (sourceMemory targetMemory : Mem)
    (sourceContract : InputContract lexerS3 a sourceMemory) (targetContract : InputContract lexerS3 b targetMemory)
    (same : SPromote.ShiftedRegions.fixedRegions lexerS3 a = SPromote.ShiftedRegions.fixedRegions lexerS3 b)
    (sourcePools : poolRegions lexerS3 a = [⟨"$threshold",.constant,sourcePool,309,1,false⟩])
    (targetPools : poolRegions lexerS3 b = [⟨"$threshold",.constant,targetPool,309,1,false⟩])
    (origins : BufferDescriptors.ConfigShapes (fun descriptor => ∃ original ∈ entryBuffers lexerS3 a, descriptor = BufferDescriptors.shape original) source)
    (related : IRRelation.Related a sourcePool targetPool source target)
    (name fieldName : Name) (index expr : Expr) (check : Check)
    (performed : performStmt lexerS3 source (.store name index fieldName expr check) = .ok (.next next)) :
    ∃ final, performStmt lexerS3 target (.store name index fieldName expr check) = .ok (.next final) ∧
      IRRelation.Related a sourcePool targetPool next final ∧ SafeTransition lexerS3 b target.state final.state ∧
      ImmutablePreserved lexerS3 b target.state.mem final.state.mem := by
  obtain ⟨heaps,memory,init,accesses,equal⟩ := related
  subst target
  obtain ⟨buffer,field,address,value,accessed,evaluated,typed,nextEq⟩ := MemorySource.store lexerS3 source next name fieldName index expr check performed
  subst next
  let move : Addr → Addr := fun _ => targetPool
  let current := heap source.state memory init accesses
  have facts := RelocatedHeap.access_facts a sourcePool targetPool source current program sourcePools origins heaps
  obtain ⟨layout,width,bits,lookup,layoutEq,valid,fieldEq,indexValue,addressEq,guard⟩ :=
    AccessComputations.parts lexerS3 source.frame source.state name fieldName index true buffer field address accessed
  have member := BufferDescriptors.buffer_member source.frame name buffer lookup
  have sourceGeometry := facts.geometry buffer member
  have sourcePermission := GuardPermission.allowed lexerS3 a sourceMemory sourceContract source.frame source.state name fieldName index true
    buffer field address check.site sourceGeometry accessed
  have role : buffer.role ≠ .constant := by
    obtain ⟨region,regionMember,regionName,regionRole,nowrap,lower,upper,permission⟩ := sourcePermission
    change region.role = buffer.role at regionRole
    rw [←regionRole]
    exact permission.2.2
  have targetGeometry := GeometryRelocation.current a b sourcePool targetPool source program same sourcePools targetPools origins buffer member
  rw [AccessComputations.nonconstant move buffer role] at targetGeometry
  have targetAccess := LocalAccess.access move lexerS3 a source.frame source.state current facts name fieldName index true
  rw [accessed] at targetAccess
  simp only [Except.map,AccessRelocation.result,AccessComputations.nonconstant move buffer role,
    AccessRelocation.moveAddress,role,↓reduceIte] at targetAccess
  have targetPermission := GuardPermission.allowed lexerS3 b targetMemory targetContract (frame move source.frame) current name fieldName index true
    buffer field address check.site targetGeometry targetAccess
  have sourceImmutable := StoreRegions.readonly lexerS3 a sourceMemory sourceContract source.frame source.state name fieldName index
    buffer field address value check.site sourceGeometry accessed typed
  have targetImmutable := StoreRegions.readonly lexerS3 b targetMemory targetContract (frame move source.frame) current name fieldName index
    buffer field address value check.site targetGeometry targetAccess typed
  have leftMember : (⟨"$threshold",.constant,sourcePool,309,1,false⟩ : Region) ∈ entryRegions lexerS3 a := by
    rw [SPromote.ShiftedRegions.split,sourcePools]; simp
  have rightMember : (⟨"$threshold",.constant,targetPool,309,1,false⟩ : Region) ∈ entryRegions lexerS3 b := by
    rw [SPromote.ShiftedRegions.split,targetPools]; simp
  let nextSource : Config := {source with state := Hoare.storedState source.state buffer field address value check.site}
  let logs := StoreTransition.event buffer field address check.site :: accesses
  let final := config move (value.write memory address) (StoreTransition.initialized init address field.ty.bytes) logs nextSource
  have stepped := StoreTransition.target move lexerS3 a sourceMemory sourceContract source memory init accesses facts
    name fieldName index expr check buffer field address value accessed evaluated typed
  refine ⟨final,stepped,?_,?_,targetImmutable⟩
  · exact ⟨StoreHeap.related a b sourcePool targetPool source.state current heaps leftMember rightMember
      buffer field address value check.site sourceImmutable targetImmutable,
      value.write memory address,StoreTransition.initialized init address field.ty.bytes,logs,rfl⟩
  · exact Or.inr ⟨StoreTransition.event buffer field address check.site,rfl,targetPermission⟩

#print axioms store
end SClean.IRStoreRows
