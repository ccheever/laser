import S4Shape.V2.RootMemory.SourceInitialization
import S4Shape.V2.RootMemory.StageAssembly

-- @ref LLP 0002.003#118-s4-the-route — close the paired initialization stage over the two literal byte models and fixed initial scalar inputs.
namespace S4Shape.V2.RootMemory.InitializationStage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit.Init (levelBuffer levelField levelAddress)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem model_public (before : PublicEqual visible c d) (a : EntryInput) :
    PublicEqual visible {c with state := RootSplit.Init.model a c.state}
      {d with state := RootSplit.Init.model a d.state} := by
  have first := StoreLockstep.store_public_equal before (levelBuffer a) (levelBuffer a)
    (levelField "indent" 0) (levelAddress a 0 0) (u64 0) ⟨"lexer.lsr",201,3,[]⟩ ⟨"lexer.lsr",201,3,[]⟩
  exact StoreLockstep.store_public_equal first (levelBuffer a) (levelBuffer a)
    (levelField "attributes" 8) (levelAddress a 0 8) (.bool true) ⟨"lexer.lsr",202,3,[]⟩ ⟨"lexer.lsr",202,3,[]⟩

def coreEnv (a : EntryInput) : Symbolic.Env :=
  [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] ++ RootSplit.Init.zero.values "s@5117" ++
    [("count@5214",u64 1),("consumed@5293",u64 a.n)]

private theorem core_names (a : EntryInput) : (coreEnv a).map (·.1) = Stages.coreNames := rfl

private theorem source_core
    (state : Lexer.Inputs c (RootSplit.Init.zero.values "s@5117" ++ [("count@5214",u64 1)]))
    (constants : Lexer.Inputs c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)]) :
    Lexer.Inputs c (coreEnv a) := by
  intro nv member
  simp only [coreEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false,or_assoc] at member
  rcases member with rfl | rfl | member | rfl | rfl
  · exact constants _ (by simp)
  · exact constants _ (by simp)
  · exact state nv (List.mem_append_left _ member)
  · exact state ("count@5214",u64 1) (by simp)
  · exact constants _ (by simp)

private theorem initial_todo (pre : RootPre a c) : c.todo = [.stmt LaserFragment.fn_935.body] := by
  obtain ⟨_,m,_,start⟩ := pre
  rw [RootSplit.Init.entry_config start]
  rfl

private theorem positive {p : Program} {count : Nat} {c t : Config} {rootBody prep body : Stmt}
    {condition : Expr} {ann : LoopAnn} {previous : Option (List Nat)} {rest : List Task}
    (path : Steps p count c t) (first : c.todo = [.stmt rootBody])
    (last : t.todo = .loopHead prep condition ann body previous :: rest) : 0 < count := by
  cases count with
  | zero =>
    cases path
    have impossible := (List.cons.inj (first.symm.trans last)).1
    cases impossible
  | succ _ => omega

theorem initialization (af av : EntryInput) (c d : Config) (entry : Stages.Entry af av c d) :
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites af) c d t u) ∧ Stages.Aligned af (.header none) t u := by
  obtain ⟨pre,⟨entries⟩,same,contract,pools,prepared⟩ := entry
  obtain ⟨h,path,header,state,count,previous,memF,initF,readsF,constantsF⟩ :=
    SourceInitialization.header_with_model af c pre
  obtain ⟨u,⟨variant⟩,live,frame,readsV,todoV,memV,initV⟩ :=
    InitialExecution.at_entries af av c d pre entries same contract pools prepared
  have todoF := header.2.2.2.2.2.1
  rw [previous] at todoF
  have chunk : ByteLockstep.Chunk (rootWrites af) c d h.c u :=
    ⟨path.count,positive path.steps (initial_todo pre) todoF,path.steps,variant⟩
  have modelBytes := model_public entries.memory af
  have bytes : PublicEqual (Public af) h.c u := by
    intro addr visible
    obtain ⟨memory,initialized⟩ := modelBytes addr visible
    exact ⟨(congrFun memF addr).trans (memory.trans (congrFun memV addr).symm),
      (congrFun initF addr).trans (initialized.trans (congrFun initV addr).symm)⟩
  have sourceInputs := source_core readsF constantsF
  have variantInputs : Lexer.Inputs u (coreEnv af) := by
    apply inputs_of_agrees readsV
    simp [coreEnv,InitialScalar.headerEnv,InitialScalar.resultEnv,InitialScalar.assertEnv,RootSplit.Init.env,
      RootSplit.Init.zero,LexState.values,Symbolic.read,List.find?,Option.toExcept]
  have named : ∀ name ∈ Stages.coreNames, h.c.frame.read h.c.state name = u.frame.read u.state name := by
    intro name member
    rw [← core_names af] at member
    obtain ⟨nv,supplied,nvName⟩ := List.mem_map.mp member
    have equal := (sourceInputs nv supplied).trans (variantInputs nv supplied).symm
    simpa only [nvName] using equal
  have descriptors := InitialLookup.root_descriptors entries
  have allDescriptors : ∀ name ∈ ["b","toks","refs","levels","saved","$threshold"],
      c.frame.buffer name = d.frame.buffer name := by
    intro name member
    by_cases threshold : name = "$threshold"
    · subst name
      let pool := lexerS3.constants[0]'(by decide +kernel)
      have poolMember : pool ∈ lexerS3.constants := List.getElem_mem _
      have poolName : pool.name = "$threshold" := rfl
      rw [← poolName]
      exact entries.constants pool poolMember
    · apply descriptors name
      simpa only [List.mem_cons,List.not_mem_nil,or_false,threshold,or_false] using member
  have callers : u.callers = [] := by
    have ready := live.callers
    have name : shapeRoot.name = "lex_spans" := rfl
    cases current : u.callers with
    | nil => rfl
    | cons caller rest =>
      have impossible := ready caller (by simp [current])
      rw [name] at impossible
      have maximum : callRank caller.frame.function ≤ 4 := by unfold callRank; split <;> omega
      change 4 < callRank caller.frame.function at impossible
      omega
  refine ⟨h.c,u,⟨chunk⟩,⟨h,rfl,previous,header⟩,⟨bytes,?_,live,callers,named,by rw [frame]; exact entries.variantBufferDistinct⟩,todoV⟩
  intro name member
  rw [path.effect.1,frame]
  exact allDescriptors name member

/-- The paired initialization is closed above. Each remaining field is a
specific source stage and its literal continuation, as defined in Stages. -/
structure BodyRows : Prop where
  physical : EmitRefines → ScanRefines → ∀ af previous,
    Stages.StageTransition af (.header previous) Stages.PhysicalExit
  snapshot : EmitRefines → ScanRefines → ∀ af base,
    Stages.StageTransition af (.lineTail base) (fun stage => stage = .afterSnapshot base)
  indentationScan : EmitRefines → ScanRefines → ∀ af base,
    Stages.StageTransition af (.afterSnapshot base) (fun stage => stage = .recovery base)
  refusal : EmitRefines → ScanRefines → ∀ af base,
    Stages.StageTransition af (.recovery base) Stages.HeaderOrExit
      (fun c => c.frame.read c.state "refusal@6753" ≠ .ok (u32 0))
  success : EmitRefines → ScanRefines → ∀ af base,
    Stages.StageTransition af (.recovery base) Stages.HeaderOrExit
      (fun c => c.frame.read c.state "refusal@6753" = .ok (u32 0))
  eof : EmitRefines → ScanRefines → ∀ af,
    Stages.StageTransition af .eof (fun stage => stage = .returned)

theorem stage_rows (rows : BodyRows) : Stages.Rows where
  initialization := fun _ _ => initialization
  physical := rows.physical
  snapshot := rows.snapshot
  indentationScan := rows.indentationScan
  refusal := rows.refusal
  success := rows.success
  eof := rows.eof

theorem root_memory_of_body_rows (rows : BodyRows) : EmitRefines → ScanRefines → RootMemoryAgrees :=
  Stages.root_memory_of_stage_rows (stage_rows rows)

#print axioms initialization
#print axioms root_memory_of_body_rows
end S4Shape.V2.RootMemory.InitializationStage
