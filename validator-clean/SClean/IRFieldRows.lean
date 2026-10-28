import SClean.IRRelation
import SClean.MemorySource
import SClean.GeometryRelocation

/-!
[inferred] Advance the actual IR relation through a successful field load,
including target safety, public/pool heap preservation, and immutable regions.
Every premise about a particular address is inverted from performStmt.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — assemble the field-load row of concrete pool-relocated replay.
-/
namespace SClean.IRFieldRows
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
    (destination name fieldName : Name) (index : Expr) (check : Check)
    (performed : performStmt lexerS3 source (.load destination name index fieldName check) = .ok (.next next)) :
    ∃ final, performStmt lexerS3 target (.load destination name index fieldName check) = .ok (.next final) ∧
      IRRelation.Related a sourcePool targetPool next final ∧ SafeTransition lexerS3 b target.state final.state ∧
      ImmutablePreserved lexerS3 b target.state.mem final.state.mem := by
  obtain ⟨heaps,memory,initialized,accesses,equal⟩ := related
  subst target
  obtain ⟨buffer,field,address,written,accessed,write,nextEq⟩ := MemorySource.load lexerS3 source next destination name fieldName index check performed
  subst next
  let move : Addr → Addr := fun _ => targetPool
  have facts := RelocatedHeap.access_facts a sourcePool targetPool source (heap source.state memory initialized accesses)
    program sourcePools origins heaps
  let nextSource : Config := {source with state := recordAccess written buffer field address false check.site}
  let logs := LoadTransition.event move buffer field address check.site :: accesses
  let final := config move memory initialized logs nextSource
  have stepped := LoadTransition.target move lexerS3 a sourceMemory sourceContract source memory initialized accesses facts
    destination name fieldName index check buffer field address written accessed write
  have framed := Hoare.write_frame source.frame source.state written destination (field.ty.read source.state.mem address) write
  have found := (AccessComputations.parts lexerS3 source.frame source.state name fieldName index false buffer field address accessed)
  obtain ⟨layout,width,bits,lookup,layoutEq,valid,fieldEq,valueEq,addressEq,guard⟩ := found
  have member := BufferDescriptors.buffer_member source.frame name buffer lookup
  have geometry := GeometryRelocation.current a b sourcePool targetPool source program same sourcePools targetPools origins buffer member
  have targetAccess := LocalAccess.access move lexerS3 a source.frame source.state (heap source.state memory initialized accesses) facts name fieldName index false
  rw [accessed] at targetAccess
  dsimp only [Except.map,AccessRelocation.result] at targetAccess
  have permission := GuardPermission.allowed lexerS3 b targetMemory targetContract (frame move source.frame)
    (heap source.state memory initialized accesses) name fieldName index false (PoolExpressions.buffer move buffer) field
    (AccessRelocation.moveAddress move buffer address) check.site geometry targetAccess
  refine ⟨final,stepped,?_,?_,?_⟩
  · exact ⟨PureMemory.heap a sourcePool targetPool source.state (heap source.state memory initialized accesses) nextSource.state
      heaps framed.1 framed.2.1 logs,memory,initialized,logs,rfl⟩
  · exact Or.inr ⟨LoadTransition.event move buffer field address check.site,rfl,permission⟩
  · intro region member readonly address inside
    rfl

#print axioms load
end SClean.IRFieldRows
