import Validator.Showcase.LexerCore.RootSnapshot.Declaration
import Validator.Showcase.LexerCore.RootSnapshot.LineFacts

/-! [inferred] Assemble the exact frozen snapshot tree and its saved resource boundary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — no assumed snapshot or guard-success boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem snapshot_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (l : Line) (ready : LineReady a c l) :
    ∃ t after, Checked lexerS3 a snapshot
      {c with todo := .stmt afterSnapshot :: marker l.header.s.base a.n} .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ SnapshotReady a t l after after.depth := by
  rcases ready with ⟨facts,current,stack,initial,todo⟩
  let s := lineState l
  let count := l.header.count
  let indent := l.pos-l.header.s.base
  let rest := .stmt afterSnapshot :: marker l.header.s.base a.n
  rcases (show LineFacts a c l from facts) with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advanced,nonspace,noncomment,lineInputs⟩
  rcases header.1 with ⟨_,_,_,_,depthBound,_,_,_,_,_,budget⟩
  have ledger : Ledger a s count := by
    simpa only [Ledger,RootBudget,RecoveryReserve,pendingNewline,s,lineState,count] using
      (show Ledger a l.header.s l.header.count from ⟨budget,header.2.1⟩)
  have indentBound : indent ≤ a.n := by
    dsimp [indent]
    omega
  have start : Inputs c (setupEnv count s.depth indent) := by
    intro nv hm
    simp only [setupEnv,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact current.2.2.2.2.1 _ (by simp [count])
    · exact current.2.2.2.2.1 _ (by simp [s,LexState.values])
    · exact initial _ (by simp [indent])
  let d1 := {c with todo := .stmt (.seq declaration countInit) :: .stmt savedScalars :: .stmt (right snapshot) :: rest}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a indentAssign d1 stateKeep (Split.live_todo current.2.1 _)
    state_keep_params start (indent_exec count s.depth indent)
  have indent1 := snapshot_inputs a1 (xs := [("indent@6095",u64 indent)])
    (by simp [setup1,Symbolic.read,Option.toExcept])
  have cm1 := current_after_scalar current e1 h1.immutable k1
  have sm1 := stack_after_pure e1 stack
  have coords1 : Inputs m1 (declArgsEnv l.pos l.finish) := by
    intro nv hm
    simp only [declArgsEnv,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    all_goals
      rw [k1 _ (by simp [stateKeep])]
      exact lineInputs _ (by simp)
  let d2 := {m1 with todo := .stmt countInit :: .stmt savedScalars :: .stmt (right snapshot) :: rest}
  obtain ⟨m2,after,h2,e2,cm2,sm2,ledger2,nref2,line2,base2,depth2,k2⟩ := declaration_checked a helpers d2 s count indent l.pos l.finish
    (current_todo cm1 _) sm1 ledger depthBound indentBound (by omega)
    (by omega) indent1 coords1
  have start2 : Inputs m2 [("count@5214",u64 count),("s@5117.depth",u64 after.depth)] := by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact cm2.2.2.2.2.1 _ (by simp)
    · exact cm2.2.2.2.2.1 _ (by simp [LexState.values])
  have saveParams : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ saveKeep :=
    fun name member => List.mem_append_left _ (state_keep_params name member)
  let d3 := {m2 with todo := .stmt savedScalars :: .stmt (right snapshot) :: rest}
  obtain ⟨m3,h3,l3,e3,a3,k3⟩ := pure_checked a countInit d3 saveKeep (Split.live_todo cm2.2.1 _)
    saveParams start2 (count_init_exec count after.depth)
  have start3 := snapshot_inputs a3 (xs := setup2 count after.depth)
    (by simp [setup2,Symbolic.read,Option.toExcept])
  let d4 := {m3 with todo := .stmt (right snapshot) :: rest}
  obtain ⟨m4,h4,l4,e4,a4,k4⟩ := pure_checked a savedScalars d4 saveKeep (Split.live_todo l3 _)
    saveParams start3 (saved_scalars_exec count after.depth)
  have savedReads := snapshot_inputs a4 (xs := [("saved_count@6571",u64 count),("saved_depth@6599",u64 after.depth)])
    (by simp [setup3,setup2,Symbolic.read,Option.toExcept])
  have stateSubset : ∀ name ∈ stateKeep, name ∈ saveKeep := fun name member => List.mem_append_left _ member
  have cm3 := current_after_scalar cm2 e3 h3.immutable (fun name member => k3 name (stateSubset name member))
  have cm4 := current_after_scalar cm3 e4 h4.immutable (fun name member => k4 name (stateSubset name member))
  have sm4 := stack_after_pure e4 (stack_after_pure e3 sm2)
  let d5 := {m4 with todo := rest}
  have sm5 : IndentStack a d5 a.scratch count after.base := by
    have values : levelIndent d5 a.scratch = levelIndent m4 a.scratch := rfl
    simpa only [IndentStack,LevelPrefix,Initialized,values,d5,base2] using sm4
  obtain ⟨t,h5,e5,ct,st,saved,kept,refusal⟩ := copy_tail_checked a d5 after count after.depth
    (current_todo cm4 _) sm5 (by simpa only [base2] using depth2) savedReads
  have allChecked : Checked lexerS3 a snapshot {c with todo := rest} .normal [] t := by
    rw [snapshot_shape]
    exact checked_seq (checked_seq (checked_seq h1 (checked_seq h2 h3)) h4) h5
  have effect : Effect LaserFragment.fn_935 c t (rootWrites a) :=
    (e1.weaken (fun _ h => False.elim h)).trans (e2.trans
      ((e3.weaken (fun _ h => False.elim h)).trans ((e4.weaken (fun _ h => False.elim h)).trans e5)))
  have coords : Inputs t [("pos@5780",u64 l.pos),("end@5725",u64 l.finish),("next@5638",u64 l.next),
      ("tab@5805",.bool l.tab),("consumed@5293",u64 a.n)] := by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl | rfl | rfl
    all_goals
      rw [kept _ (by simp [refusalKeep,keep]),k4 _ (by simp [saveKeep,stateKeep]),
        k3 _ (by simp [saveKeep,stateKeep]),k2 _ (by simp [postKeep,keep]),k1 _ (by simp [stateKeep])]
      exact lineInputs _ (by simp)
  have indentRead : Inputs t [("indent@6095",u64 (l.pos-after.base))] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    rw [kept _ (by simp [refusalKeep,keep]),k4 _ (by simp [saveKeep]),k3 _ (by simp [saveKeep]),k2 _ (by simp [postKeep,keep])]
    simpa only [base2,s,lineState,indent] using indent1 ("indent@6095",u64 indent) (by simp)
  refine ⟨t,after,allChecked,effect,?_,ct,?_,?_,?_,rfl,?_,st,ledger2,saved,indentRead.join refusal,?_⟩
  · exact line_facts_after current.1 facts allChecked.immutable coords
  · simpa only [s,lineState] using nref2
  · simpa only [s,lineState] using line2
  · simpa only [s,lineState] using base2
  · simpa only [base2] using depth2
  · exact normal_todo h5

#print axioms snapshot_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
