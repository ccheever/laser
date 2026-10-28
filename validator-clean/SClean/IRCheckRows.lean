import SClean.IRStoreRows

/-! [inferred] Access propositions alter no scalar or memory state.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — advance the actual IR relation through multi-field access checks.
-/
namespace SClean.IRCheckRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem check_access (a b : EntryInput) (sourcePool targetPool : Addr) (source target next : Config)
    (program : ProgramContract lexerS3)
    (sourcePools : poolRegions lexerS3 a = [⟨"$threshold",.constant,sourcePool,309,1,false⟩])
    (origins : BufferDescriptors.ConfigShapes (fun descriptor => ∃ original ∈ entryBuffers lexerS3 a, descriptor = BufferDescriptors.shape original) source)
    (related : IRRelation.Related a sourcePool targetPool source target)
    (name : Name) (index : Expr) (fields : List Name) (write : Bool) (check : Check)
    (performed : performStmt lexerS3 source (.checkAccess name index fields write check) = .ok (.next next)) :
    ∃ final, performStmt lexerS3 target (.checkAccess name index fields write check) = .ok (.next final) ∧
      IRRelation.Related a sourcePool targetPool next final ∧ SafeTransition lexerS3 b target.state final.state ∧
      ImmutablePreserved lexerS3 b target.state.mem final.state.mem := by
  have nextEq := MemorySource.check_access lexerS3 source next name index fields write check performed
  subst next
  obtain ⟨heaps,memory,initialized,accesses,equal⟩ := related
  subst target
  have facts := RelocatedHeap.access_facts a sourcePool targetPool source (heap source.state memory initialized accesses)
    program sourcePools origins heaps
  have transported := CheckAccessTransition.target (fun _ => targetPool) lexerS3 a source memory initialized accesses facts name index fields write check
  rw [performed] at transported
  refine ⟨config (fun _ => targetPool) memory initialized accesses source,transported,?_,Or.inl rfl,?_⟩
  · exact ⟨heaps,memory,initialized,accesses,rfl⟩
  · intro region member readonly address inside
    rfl

#print axioms check_access
end SClean.IRCheckRows
