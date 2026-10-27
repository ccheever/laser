import SInline.RootOrigin

-- @ref LLP 0002.003#118-s4-the-route — close initialization in the reused joint relation using one actual source prefix and one actual inline prefix.
namespace SInline.RootInitialization
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules
open S4Shape.V2.RootMemory
open RootRelation
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 private theorem model_public (before : S4Shape.PublicEqual visible c d) (a : EntryInput) :
    S4Shape.PublicEqual visible {c with state := RootSplit.Init.model a c.state}
      {d with state := RootSplit.Init.model a d.state} := by
   have first := StoreLockstep.store_public_equal before (RootSplit.Init.levelBuffer a) (RootSplit.Init.levelBuffer a)
     (RootSplit.Init.levelField "indent" 0) (RootSplit.Init.levelAddress a 0 0) (u64 0) ⟨"lexer.lsr",201,3,[]⟩ ⟨"lexer.lsr",201,3,[]⟩
   exact StoreLockstep.store_public_equal first (RootSplit.Init.levelBuffer a) (RootSplit.Init.levelBuffer a)
     (RootSplit.Init.levelField "attributes" 8) (RootSplit.Init.levelAddress a 0 8) (.bool true) ⟨"lexer.lsr",202,3,[]⟩ ⟨"lexer.lsr",202,3,[]⟩

 private theorem source_core
    (state : Lexer.Inputs c (RootSplit.Init.zero.values "s@5117" ++ [("count@5214",u64 1)]))
    (constants : Lexer.Inputs c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)]) :
    Lexer.Inputs c (InitializationStage.coreEnv a) := by
   intro nv member
   simp only [InitializationStage.coreEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false,or_assoc] at member
   rcases member with rfl | rfl | member | rfl | rfl
   · exact constants _ (by simp)
   · exact constants _ (by simp)
   · exact state nv (List.mem_append_left _ member)
   · exact state ("count@5214",u64 1) (by simp)
   · exact constants _ (by simp)

 theorem initialization (af av : EntryInput) (c d : Config) (pre : S4Shape.RootPre af c)
    (entries : S4Shape.EntryPair LaserFragment.fn_935 inlineRoot (S4Shape.Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract inlineProgram av d.state.mem)
    (pools : S4Shape.Callee.PoolsReady inlineProgram av d)
    (prepared : d.todo = [.stmt inlineRoot.body]) :
    ∃ t u, Nonempty (PairedPrefix (origin af av c d pre entries same contract pools) c d t u) ∧
      RootRelation.State (origin af av c d pre entries same contract pools) (.header none) t u := by
   let o := origin af av c d pre entries same contract pools
   obtain ⟨h,path,header,state,count,previous,memF,initF,readsF,constantsF⟩ :=
     SourceInitialization.header_with_model af c pre
   obtain ⟨u,⟨variant⟩,live,frame,readsV,todoV,memV,initV⟩ := RootEntry.at_entries af c d pre entries prepared
   have sourcePath : S4Shape.Callee.Prefix lexerS3 af c h.c := ⟨path.count,path.steps,path.safe,path.immutable⟩
   have bytesAV : ByteEffect (rootWrites av) d.state u.state := by
     rw [←S4Shape.V2.RootJoint.root_writes_same same]
     exact variant.bytes
   have initialAuthority := RootPath.entry_invariant af av c d pre entries same contract pools prepared
   obtain ⟨targetPath,authority⟩ := (RootPath.Prefix.mk variant.count variant.path bytesAV).protected initialAuthority contract
   have pathPair : Nonempty (PairedPrefix o c d h.c u) := by
     obtain ⟨targetPath⟩ := targetPath
     exact ⟨⟨sourcePath,targetPath,variant.bytes⟩⟩
   have modelBytes := model_public entries.memory af
   have bytes : S4Shape.PublicEqual (S4Shape.Public af) h.c u := by
     intro addr visible
     obtain ⟨memory,initialized⟩ := modelBytes addr visible
     exact ⟨(congrFun memF addr).trans (memory.trans (congrFun memV addr).symm),
       (congrFun initF addr).trans (initialized.trans (congrFun initV addr).symm)⟩
   have sourceInputs := source_core readsF constantsF
   have targetInputs : Lexer.Inputs u (InitializationStage.coreEnv af) := by
     apply inputs_of_agrees readsV
     simp [InitializationStage.coreEnv,InitialScalar.headerEnv,InitialScalar.resultEnv,InitialScalar.assertEnv,
       RootSplit.Init.env,RootSplit.Init.zero,LexState.values,Hoare.CoreRules.Symbolic.read,List.find?,Option.toExcept]
   have named : ∀ name ∈ Stages.coreNames, h.c.frame.read h.c.state name = u.frame.read u.state name := by
     intro name member
     have coreNames : (InitializationStage.coreEnv af).map (·.1) = Stages.coreNames := rfl
     rw [←coreNames] at member
     obtain ⟨nv,supplied,nvName⟩ := List.mem_map.mp member
     simpa only [nvName] using (sourceInputs nv supplied).trans (targetInputs nv supplied).symm
   have oldEntries := EntryProjection.root c d _ entries
   have descriptors := InitialLookup.root_descriptors oldEntries
   have allDescriptors : ∀ name ∈ ["b","toks","refs","levels","saved","$threshold"],
       c.frame.buffer name = d.frame.buffer name := by
     intro name member
     by_cases threshold : name = "$threshold"
     · subst name
       let pool := lexerS3.constants[0]'(by decide +kernel)
       have poolMember : pool ∈ lexerS3.constants := List.getElem_mem _
       have poolName : pool.name = "$threshold" := rfl
       rw [←poolName]
       exact entries.constants pool poolMember
     · exact descriptors name (by simpa only [List.mem_cons,List.not_mem_nil,or_false,threshold,or_false] using member)
   have callers : u.callers = [] := by
     cases current : u.callers with
     | nil => rfl
     | cons caller rest =>
       have impossible := live.callers caller (by simp [current])
       have maximum : callRank caller.frame.function ≤ 4 := by unfold callRank; split <;> omega
       change 4 < callRank caller.frame.function at impossible
       omega
   have pair : Stages.StatePair af (.header none) h.c (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
     refine ⟨bytes,?_,Projection.root_live u live,callers,?_,?_⟩
     · intro name member
       rw [path.effect.1]
       change c.frame.buffer name = u.frame.buffer name
       rw [frame]
       exact allDescriptors name member
     · intro name member
       have declared := RootProjection.stage_names (.header none) name member
       exact (named name member).trans (Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals live.shape name declared).symm
     · change distinct (u.frame.buffers.map (·.name)) = true
       rw [frame]
       exact entries.variantBufferDistinct
   exact ⟨h.c,u,pathPair,RootRelation.state o (.header none) h.c u ⟨h,rfl,previous,header⟩ pair live todoV authority trivial⟩

#print axioms initialization
end SInline.RootInitialization
