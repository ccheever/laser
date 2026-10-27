import SInline.RootDeclarationStage
import SInline.RootSnapshotCode
import SInline.RootSnapshotTail
import S4Shape.V2.RootJoint.SnapshotFrontScalar

-- @ref LLP 0002.003#118-s4-the-route — isolate declaration handling after proving all surrounding RootSnapshotCode.snapshot scalar and control code.
namespace SInline.RootSnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def FrontReplay (a : EntryInput) : Prop := ∀ (l : Line) c d,
  LineReady a c l → Stages.StatePair a (.lineTail l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) →
  LiveFrame inlineRoot d → d.todo = .stmt RootCode.lineTail :: RootCode.marker l.header.s.base a.n →
  ∃ t u s, Path a c t ∧ Nonempty (RootPath.Prefix (rootWrites a) d u) ∧ FrontReady a l s t ∧
    Stages.StatePair a (.lineTail l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ LiveFrame inlineRoot u ∧
    Inputs u [("indent@6095",u64 (l.pos-s.base)),("saved_count@6571",u64 l.header.count),("saved_depth@6599",u64 s.depth)] ∧
    t.todo = .stmt (right Snapshot.snapshot) :: .stmt afterSnapshot :: marker l.header.s.base a.n ∧
    u.todo = .stmt (right RootSnapshotCode.snapshot) :: .stmt RootSnapshotCode.afterSnapshot :: RootCode.marker l.header.s.base a.n

private theorem pair_inputs (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (inputs : Inputs c xs)
    (named : ∀ nv ∈ xs, nv.1 ∈ Stages.readNames stage) : Inputs d xs := by
  apply RootRead.inputs
  intro nv member
  exact (pair.reads nv.1 (named nv member)).symm.trans (inputs nv member)

theorem front : FrontReplay a := by
  intro l c d ready pair liveV todoV
  let s := lineState l
  let count := l.header.count
  let indent := l.pos-l.header.s.base
  have facts := ready.1
  have current := ready.2.1
  have coords := facts.2.2.2.2.2.2.2.2.2
  have header := facts.1
  have posBound : l.pos ≤ a.n := by have := facts.2.2.2.1; have := facts.2.2.2.2.1; have := facts.2.2.2.2.2.1; omega
  have hn : a.n ≤ 16777214 := current.1.1.1.1
  have ordered : l.header.s.base ≤ l.pos := facts.2.2.1
  have stateNames : ∀ name ∈ Stages.readNames (.lineTail l.header.s.base), name ∈ stateKeep := by
    simp [Stages.readNames,Stages.coreNames,Stages.lineNames,stateKeep,LexState.names]
  have saveNames : ∀ name ∈ Stages.readNames (.lineTail l.header.s.base), name ∈ saveKeep :=
    fun name member => List.mem_append_left _ (stateNames name member)
  have saveParams : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ saveKeep :=
    fun name member => List.mem_append_left _ (state_keep_params name member)
  let restF := Task.stmt afterSnapshot :: marker l.header.s.base a.n
  let restV := Task.stmt RootSnapshotCode.afterSnapshot :: RootCode.marker l.header.s.base a.n
  let tailF := Task.stmt (right Snapshot.snapshot) :: restF
  let tailV := Task.stmt (right RootSnapshotCode.snapshot) :: restV
  let indentRestF := Task.stmt (.seq Snapshot.declaration Snapshot.countInit) :: Task.stmt Snapshot.savedScalars :: tailF
  let indentRestV := Task.stmt (.seq RootDeclaration.declaration SnapshotCopy.countInit) :: Task.stmt SnapshotCopy.savedScalars :: tailV
  have inputF : Inputs c (FrontScalar.indentInputF indent) := ready.2.2.2.1
  have inputV : Inputs d (FrontScalar.indentInputV l.header.s.base l.pos) := by
    apply pair_inputs pair (xs := FrontScalar.indentInputV l.header.s.base l.pos)
    · intro nv member
      simp only [FrontScalar.indentInputV,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl
      · exact coords _ (by simp)
      · exact current.2.2.2.2.1 _ (by simp [LexState.values,lineState])
    · simp [FrontScalar.indentInputV,Stages.readNames,Stages.coreNames,Stages.lineNames]
  obtain ⟨p,q,indentF,indentV,e1,f1,pair1,k1,l1,a1,b1⟩ := RootStageBlocks.pure_named a
    {c with todo := indentRestF} {d with todo := indentRestV} Snapshot.indentAssign SnapshotCopy.indentAssign
    _ _ _ _ stateKeep stateNames state_keep_params (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
    inputF inputV (FrontScalar.indent_execF indent) (FrontScalar.indent_execV l.header.s.base l.pos ordered (by omega))
  have indentReadF := inputs_of_agrees a1 (xs := [("indent@6095",u64 indent)]) (by simp [CoreRules.Symbolic.read,Option.toExcept])
  have indentReadV : Inputs q [("indent@6095",u64 indent)] := inputs_of_agrees b1 (by simp [indent,CoreRules.Symbolic.read,Option.toExcept])
  have cm1 := current_after_scalar current e1 indentF.immutable k1
  have sm1 := stack_after_pure e1 ready.2.2.1
  have ledger : Ledger a s count := by
    simpa only [Ledger,RootBudget,RecoveryReserve,pendingNewline,s,lineState,count] using
      (show Ledger a l.header.s l.header.count from ⟨header.1.2.2.2.2.2.2.2.2.2.2,header.2.1⟩)
  have args : Inputs p (declArgsEnv l.pos l.finish) := by
    intro nv member
    simp only [declArgsEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    all_goals rw [k1 _ (by simp [stateKeep])]; exact coords _ (by simp)
  let declRestF := Task.stmt Snapshot.countInit :: Task.stmt Snapshot.savedScalars :: tailF
  let declRestV := Task.stmt SnapshotCopy.countInit :: Task.stmt SnapshotCopy.savedScalars :: tailV
  obtain ⟨r,v,after,declF,declV,e2,f2,cm2,sm2,ledger2,nref2,line2,base2,depth2,pair2,k2,l2⟩ := RootDeclaration.replay a l.header.s.base
    {p with todo := declRestF} {q with todo := declRestV} s count indent l.pos l.finish
    (current_todo cm1 _) sm1 ledger (by exact header.1.2.2.2.2.1) (by dsimp [indent]; omega)
    (by have := facts.2.2.2.1; omega) (by have := facts.2.2.2.2.1; have := facts.2.2.2.2.2.1; omega)
    (AttributeStep.pair_todo pair1 _ _) (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) indentReadF indentReadV args
  have input2F : Inputs r (FrontScalar.countInput count after.depth) := by
    intro nv member
    simp only [FrontScalar.countInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact cm2.2.2.2.2.1 _ (by simp [LexState.values])
  have input2V := pair_inputs pair2 input2F (by simp [FrontScalar.countInput,Stages.readNames,Stages.coreNames])
  obtain ⟨m,n,countF,countV,e3,f3,pair3,k3,l3,a3,b3⟩ := RootStageBlocks.pure_named a
    {r with todo := Task.stmt Snapshot.savedScalars :: tailF} {v with todo := Task.stmt SnapshotCopy.savedScalars :: tailV}
    Snapshot.countInit SnapshotCopy.countInit _ _ _ _ saveKeep saveNames saveParams (Split.live_todo cm2.2.1 _) (AttributeStep.pair_todo pair2 _ _)
    (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) f2) _)
    input2F input2V (FrontScalar.count_execF count after.depth) (FrontScalar.count_execV count after.depth)
  have input3F := inputs_of_agrees a3 (xs := setup2 count after.depth) (by simp [setup2,CoreRules.Symbolic.read,Option.toExcept])
  have input3V := inputs_of_agrees b3 (xs := FrontScalar.countInput count after.depth) (by simp [FrontScalar.countInput,CoreRules.Symbolic.read,Option.toExcept])
  have cm3 := current_after_scalar cm2 e3 countF.immutable (fun name member => k3 name (List.mem_append_left _ member))
  obtain ⟨t,u,savedF,savedV,e4,f4,pair4,k4,l4,a4,b4⟩ := RootStageBlocks.pure_named a
    {m with todo := tailF} {n with todo := tailV} Snapshot.savedScalars SnapshotCopy.savedScalars _ _ _ _
    saveKeep saveNames saveParams (Split.live_todo cm3.2.1 _) (AttributeStep.pair_todo pair3 _ _)
    (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) f2) _) f3) _)
    input3F input3V (FrontScalar.saved_execF count after.depth) (FrontScalar.saved_execV count after.depth)
  have cm4 := current_after_scalar cm3 e4 savedF.immutable (fun name member => k4 name (List.mem_append_left _ member))
  have sourceRun : Checked lexerS3 a (left Snapshot.snapshot) {c with todo := tailF} .normal [] t :=
    checked_seq (checked_seq indentF (checked_seq declF countF)) savedF
  have variantRun : Checked inlineProgram a (left RootSnapshotCode.snapshot) {d with todo := tailV} .normal [] u :=
    by
      rw [RootSnapshotCode.front_shape]
      exact checked_seq (checked_seq indentV (checked_seq declV countV)) savedV
  have effectF := (e1.weaken (fun _ h => h.elim)).trans (e2.trans ((e3.trans e4).weaken (fun _ h => h.elim)))
  have effectV := (f1.weaken (fun _ h => h.elim)).trans (f2.trans ((f3.trans f4).weaken (fun _ h => h.elim)))
  have coordsT : Inputs t [("pos@5780",u64 l.pos),("end@5725",u64 l.finish),("next@5638",u64 l.next),("tab@5805",.bool l.tab),("consumed@5293",u64 a.n)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl
    all_goals rw [k4 _ (by simp [saveKeep,stateKeep]),k3 _ (by simp [saveKeep,stateKeep]),k2 _ (by simp [postKeep,keep]),k1 _ (by simp [stateKeep])]; exact coords _ (by simp)
  have finalInputsF : Inputs t [("indent@6095",u64 (l.pos-after.base)),("saved_count@6571",u64 count),("saved_depth@6599",u64 after.depth)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · rw [k4 _ (by simp [saveKeep]),k3 _ (by simp [saveKeep]),k2 _ (by simp [postKeep,keep])]
      simpa only [base2,s,lineState,indent] using indentReadF ("indent@6095",u64 indent) (by simp)
    · exact a4 _ _ (by simp [setup3,CoreRules.Symbolic.read,Option.toExcept])
    · exact a4 _ _ (by simp [setup3,CoreRules.Symbolic.read,Option.toExcept])
  have finalInputsV : Inputs u [("indent@6095",u64 (l.pos-after.base)),("saved_count@6571",u64 count),("saved_depth@6599",u64 after.depth)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · rw [l4 _ (by simp [saveKeep]),l3 _ (by simp [saveKeep]),l2 _ (by simp [postKeep,keep])]
      simpa only [base2,s,lineState,indent] using indentReadV ("indent@6095",u64 indent) (by simp)
    · exact b4 _ _ (by simp [FrontScalar.savedV,CoreRules.Symbolic.read,Option.toExcept])
    · exact b4 _ _ (by simp [FrontScalar.savedV,CoreRules.Symbolic.read,Option.toExcept])
  have source : FrontReady a l after t := by
    refine ⟨line_facts_after current.1 facts sourceRun.immutable coordsT,cm4,?_,?_,?_,?_,?_,ledger2,finalInputsF⟩
    · simpa only [s,lineState] using nref2
    · simpa only [s,lineState] using line2
    · simpa only [s,lineState] using base2
    · simpa only [base2] using depth2
    · simpa only [base2] using stack_after_pure (e3.trans e4) sm2
  have firstF : step lexerS3 c = .next {c with todo := .stmt Snapshot.snapshot :: restF} := by
    have law := step_seq lexerS3 {c with todo := marker l.header.s.base a.n} Snapshot.snapshot afterSnapshot
    rw [←Snapshot.line_tail_shape,Split.restore_todo ready.2.2.2.2] at law
    exact law
  have firstV : step inlineProgram d = .next {d with todo := .stmt RootSnapshotCode.snapshot :: restV} := by
    have law := step_seq inlineProgram {d with todo := RootCode.marker l.header.s.base a.n} RootSnapshotCode.snapshot RootSnapshotCode.afterSnapshot
    rw [←RootSnapshotCode.line_tail_shape,Split.restore_todo todoV] at law
    exact law
  have secondF : step lexerS3 {c with todo := .stmt Snapshot.snapshot :: restF} =
      .next {c with todo := .stmt (left Snapshot.snapshot) :: tailF} := by rfl
  have secondV : step inlineProgram {d with todo := .stmt RootSnapshotCode.snapshot :: restV} =
      .next {d with todo := .stmt (left RootSnapshotCode.snapshot) :: tailV} := by rfl
  have pathF : Path a c t := (Split.Path.todoStep a current.2.1 firstF).trans
    ((Split.Path.todoStep a (Split.live_todo current.2.1 _) secondF).trans (path_of_checked sourceRun effectF))
  have pathV : RootPath.Prefix (rootWrites a) d u :=
    ⟨1+(1+variantRun.count),(Steps.single firstV).trans ((Steps.single secondV).trans variantRun.segment.path),CallLockstep.effect_bytes effectV⟩
  exact ⟨t,u,after,pathF,⟨pathV⟩,source,pair4,Split.live_after liveV effectV,finalInputsV,normal_todo sourceRun,normal_todo variantRun⟩

#print axioms front
end SInline.RootSnapshotCopy
