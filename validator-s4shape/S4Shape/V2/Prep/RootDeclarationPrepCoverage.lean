import S4Shape.V2.Prep.RootDeclarationYesCoverage

-- @ref LLP 0002.003#118-s4-the-route — retain coverage at the actual short-circuit declaration-call arm and its scalar argument setup.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural RootSplit.Snapshot
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_scalar_agree_covered (a : EntryInput) (stmt : Stmt) (c : Config) (readonly : List Name)
    (live : LiveFrame LaserFragment.fn_935 c)
    (subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly)
    (agree : Hoare.Symbolic.Agrees c.frame c.state env)
    (run : Hoare.Symbolic.exec LaserFragment.fn_935.locals readonly Hoare.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Checked lexerS3 a stmt c .normal [] t ∧
      LiveFrame LaserFragment.fn_935 t ∧ Effect LaserFragment.fn_935 c t (fun _ => False) ∧
      Hoare.Symbolic.Agrees t.frame t.state env' ∧ Keeps readonly c t ∧
      RootCoveredPath a entry {c with todo := .stmt stmt :: c.todo} t := by
  obtain ⟨t,checked,frame,localEffect,agrees⟩ := Hoare.Symbolic.exec_sound lexerS3 a stmt c
    live.shape live.distinct agree (Hoare.Symbolic.noLengths_sound c.frame c.state) run
  have localEffect' : CoreRules.LocalEffect c.frame readonly c.state t.state := by
    simpa only [CoreRules.LocalEffect,Hoare.LocalEffect] using localEffect
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have effect := effect_of_local live frame callers (effect_params_of_subset localEffect' subset)
  have path : Path a {c with todo := .stmt stmt :: c.todo} t :=
    ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,effect.weaken (fun _ h => False.elim h)⟩
  exact ⟨t,checked,live.local frame callers localEffect',effect,agrees,
    (fun n hn => by rw [frame]; exact localEffect.2.2.2.2.2 n hn),root_covered_of_no_allocation path localEffect'.1⟩

theorem root_declaration_call_branch_covered (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt declarationCallBranch :: c.todo}) (begin finish : Nat) (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t b, Checked lexerS3 a declarationCallBranch c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Keeps keep c t ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧
      RootCoveredPath a entry {c with todo := .stmt declarationCallBranch :: c.todo} t := by
  let d1 := {c with todo := .stmt (.seq declarationCall declResult) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1,cov1⟩ := root_pure_covered (entry := entry) a declArgs d1 keep (Split.live_todo live _)
    keep_params coords (decl_args_exec begin finish)
  have args : Inputs m1 [("$callArgument121",u64 begin),("$callArgument122",u64 finish)] := by
    apply snapshot_inputs a1
    simp [declArgsAfter,declArgsEnv,Symbolic.read,Option.toExcept]
  have buffers1 := root_buffers_after buffers e1.1 e1.2.2.2.2.2.1 h1.immutable
  let d2 := {m1 with todo := .stmt declResult :: c.todo}
  have first := source_seq_step (c := {c with todo := .stmt declarationCallBranch :: c.todo}) rfl
  have prefix1 : RootCoveredPath a entry {c with todo := .stmt declarationCallBranch :: c.todo} m1 :=
    (root_covered_todo_step (Split.live_todo live _) first).trans cov1
  have second := source_seq_step (show m1.todo = .stmt (.seq declarationCall declResult) :: c.todo from normal_todo h1)
  have secondCov := root_covered_todo_step (a := a) (entry := entry) l1 second
  obtain ⟨m2,b,h2,e2,k2,r2,cov2⟩ := root_declaration_call_covered pre d2
    ((source.after prefix1).after secondCov) begin finish (Split.live_todo l1 _) buffers1 ordered finishBound args
  have l2 := Split.live_after (Split.live_todo l1 _) e2
  let d3 := {m2 with todo := c.todo}
  obtain ⟨t,h3,l3,e3,a3,k3,cov3⟩ := root_pure_covered (entry := entry) a declResult d3 keep (Split.live_todo l2 _)
    keep_params r2 (decl_result_exec b)
  refine ⟨t,b,?_,e1.trans (e2.trans e3),k1.trans ((k2).trans k3),?_,?_⟩
  · exact checked_seq h1 (checked_seq h2 h3)
  · apply snapshot_inputs a3
    simp [Symbolic.read,Option.toExcept]

  · have resultEq : {d3 with todo := .stmt declResult :: d3.todo} = m2 := Split.restore_todo (normal_todo h2)
    have resultCov : RootCoveredPath a entry m2 t := by rwa [resultEq] at cov3
    exact prefix1.trans (secondCov.trans (cov2.trans resultCov))

theorem root_declaration_prep_covered (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt declPrep :: c.todo}) (count indent begin finish : Nat)
    (current : Current a c s count) (indentBound : indent ≤ a.n)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (indentRead : Inputs c [("indent@6095",u64 indent)]) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t b, Checked lexerS3 a declPrep c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Keeps keep c t ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧ (b = true → 0 < s.depth) ∧
      RootCoveredPath a entry {c with todo := .stmt declPrep :: c.todo} t := by
  have live := current.2.1
  have buffers := current.1
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have db : s.depth < 2^64 := by have := current.2.2.2.1.2.2.1; omega
  have ib : indent < 2^64 := by omega
  have start : Inputs c (declEnv0 s.depth indent) := by
    intro nv hm
    simp only [declEnv0,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact current.2.2.2.2.1 _ (by simp [LexState.values])
    · exact indentRead _ (by simp)
  let d1 := {c with todo := .stmt (right declPrep) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1,cov1⟩ := root_pure_covered (entry := entry) a declA d1 keep (Split.live_todo live _)
    keep_params start (decl_a_exec s.depth indent db)
  let d2 := {m1 with todo := .stmt (right (right declPrep)) :: c.todo}
  obtain ⟨m2,h2,l2,e2,a2,k2,cov2⟩ := root_scalar_agree_covered (entry := entry) a declB d2 keep (Split.live_todo l1 _)
    keep_params a1 (decl_b_exec s.depth indent ib)
  let d3 := {m2 with todo := .stmt declD :: c.todo}
  obtain ⟨m3,h3,l3,e3,a3,k3,cov3⟩ := root_scalar_agree_covered (entry := entry) a declC d3 keep (Split.live_todo l2 _)
    keep_params a2 (decl_c_exec s.depth indent)
  have epure : Effect LaserFragment.fn_935 c m3 (fun _ => False) := e1.trans (e2.trans e3)
  have kpure : Keeps keep c m3 := k1.trans (k2.trans k3)
  have mpure := immutable_trans h1.immutable (immutable_trans h2.immutable h3.immutable)
  have b3 := root_buffers_after buffers epure.1 epure.2.2.2.2.2.1 mpure
  let d4 := {m3 with todo := c.todo}
  let cond := Expr.local "$shortCircuitLeft119"
  let callBranch := declarationCallBranch
  let dp := {d4 with todo := .branch cond callBranch .skip :: d4.todo}
  have hp : Checked lexerS3 a .skip dp .normal [] dp := checked_skip lexerS3 a dp
  have realTest : evalBool dp.frame dp.state cond = .ok (declFlag s.depth indent) := by
    have read := a3 _ _ (decl_c_reads s.depth indent).1
    change (m3.frame.read m3.state "$shortCircuitLeft119" >>= Value.asBool) = .ok (declFlag s.depth indent)
    rw [read]
    rfl
  have coord3 : Inputs d4 (declArgsEnv begin finish) := by
    intro nv hm
    rw [kpure nv.1 (by
      simp only [declArgsEnv,List.mem_cons,List.not_mem_nil,or_false] at hm
      rcases hm with rfl | rfl <;> simp [keep])]
    exact coords nv hm
  have first := source_seq_step (c := {c with todo := .stmt declPrep :: c.todo})
    (by rw [decl_prep_shape])
  have prefix1 : RootCoveredPath a entry {c with todo := .stmt declPrep :: c.todo} m1 :=
    (root_covered_todo_step (Split.live_todo live _) first).trans cov1
  have second := source_seq_step (show m1.todo = .stmt (.seq declB (.seq declC declD)) :: c.todo from normal_todo h1)
  have prefix2 := prefix1.trans ((root_covered_todo_step (a := a) (entry := entry) l1 second).trans cov2)
  have third := source_seq_step (show m2.todo = .stmt (.seq declC declD) :: c.todo from normal_todo h2)
  have prefix3 := prefix2.trans ((root_covered_todo_step (a := a) (entry := entry) l2 third).trans cov3)
  have skipCov : RootCoveredPath a entry {dp with todo := .stmt .skip :: dp.todo} dp :=
    root_covered_todo_step (Split.live_todo l3 _) (Validator.Showcase.FragmentV1.step_skip lexerS3 dp)
  have prefix4 : RootCoveredPath a entry m3
      {d4 with todo := .stmt (if declFlag s.depth indent then callBranch else .skip) :: d4.todo} := by
    have temp := root_covered_ite_prefix (c := d4) (Split.live_todo l3 _) skipCov rfl realTest
    change RootCoveredPath a entry {d4 with todo := .stmt declD :: d4.todo} _ at temp
    rw [Split.restore_todo (normal_todo h3)] at temp
    exact temp
  have branch : ∃ t b, Checked lexerS3 a (if declFlag s.depth indent then callBranch else .skip) d4 .normal [] t ∧
      Effect LaserFragment.fn_935 d4 t (fun _ => False) ∧ Keeps keep d4 t ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧ (b = true → 0 < s.depth) ∧
      RootCoveredPath a entry {d4 with todo := .stmt (if declFlag s.depth indent then callBranch else .skip) :: d4.todo} t := by
    cases flag : declFlag s.depth indent with
    | false =>
      refine ⟨d4,false,?_,Split.effect_refl (Split.live_todo l3 _),Keeps.refl _ _,?_,by intro h; contradiction,?_⟩
      · simp only [flag,Bool.false_eq_true,↓reduceIte]
        exact checked_skip lexerS3 a d4
      · intro nv hm
        have eq := List.mem_singleton.mp hm
        subst nv
        have read := a3 _ _ (decl_c_reads s.depth indent).2
        simpa only [flag] using read
      · simpa only [flag,Bool.false_eq_true,ite_false] using
          (root_covered_todo_step (a := a) (entry := entry) (Split.live_todo l3 _)
            (Validator.Showcase.FragmentV1.step_skip lexerS3 d4))
    | true =>
      obtain ⟨t,b,h,e,k,r,cov⟩ := root_declaration_call_branch_covered a helpers d4 pre
        (by simpa only [flag,ite_true] using (source.after (prefix3.trans prefix4))) begin finish (Split.live_todo l3 _)
        b3 ordered finishBound coord3
      refine ⟨t,b,?_,e,k,r,?_,?_⟩
      · simpa only [flag,↓reduceIte] using h
      · intro _
        exact (of_decide_eq_true flag : 0 < s.depth ∧ indent = 0).1
      · simpa only [flag,ite_true] using cov
  obtain ⟨t,b,hb,eb,kb,rb,positive,covb⟩ := branch
  have hd : Checked lexerS3 a declD d4 .normal [] t := by
    rw [declD_shape]
    exact checked_ite cond hp realTest hb
  refine ⟨t,b,?_,epure.trans eb,kpure.trans kb,rb,positive,prefix3.trans (prefix4.trans covb)⟩
  rw [decl_prep_shape]
  exact checked_seq h1 (checked_seq h2 (checked_seq h3 hd))


#print axioms root_declaration_prep_covered
end S4Shape.Callee
