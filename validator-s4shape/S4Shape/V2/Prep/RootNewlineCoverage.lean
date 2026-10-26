import S4Shape.V2.Prep.RootStructuralBlocks

-- @ref LLP 0002.003#118-s4-the-route — cover the structural newline's actual scalar/guard prefix and original emit call using S3 resources.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_newline_yes_covered (a : EntryInput) (_helpers : HelperSummaries a)
    (c : Config) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt newlineYes :: c.todo}) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 then 1 else 0)) :
    ∃ t, Checked lexerS3 a newlineYes c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      RootCoveredPath a entry {c with todo := .stmt newlineYes :: c.todo} t := by
  have live := current.2.1
  have buffers := current.1
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have start : Inputs c (nlEnv0 s.base finish) := by
    intro nv hm
    simp only [nlEnv0,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact finishRead _ (by simp)
    · exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d1 := {c with todo := .stmt (right newlineYes) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1,cov1⟩ := root_pure_covered (entry := entry) a nlArgs d1 keep (Split.live_todo live _) keep_params start (nl_args_exec s.base finish)
  have i1 := symbolic_inputs a1 (xs := nlEnv1 s.base finish) (by simp [nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  let d2 := {m1 with todo := .stmt (right (right newlineYes)) :: c.todo}
  obtain ⟨m2,h2,l2,e2,a2,k2,cov2⟩ := root_pure_covered (entry := entry) a nlSub d2 keep (Split.live_todo l1 _) keep_params i1 (nl_sub_exec s.base finish ordered (by omega))
  have i2 := symbolic_inputs a2 (xs := nlEnv2 s.base finish) (by simp [nlEnv2,nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  let d3 := {m2 with todo := .stmt (right (right (right newlineYes))) :: c.todo}
  obtain ⟨m3,h3,l3,e3,a3,k3,cov3⟩ := root_pure_covered (entry := entry) a nlGuard d3 keep (Split.live_todo l2 _) keep_params i2 (nl_guard_exec s.base finish (by omega))
  have i3 := symbolic_inputs a3 (xs := nlEnv2 s.base finish) (by simp [nlEnv2,nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  let d4 := {m3 with todo := .stmt nlCall :: c.todo}
  obtain ⟨m4,h4,l4,e4,a4,k4,cov4⟩ := root_pure_covered (entry := entry) a nlCol d4 keep (Split.live_todo l3 _) keep_params i3 (nl_col_exec s.base finish)
  have args := symbolic_inputs a4 (xs := [("$callArgument311",u32 6),("$callArgument312",u64 finish),
    ("$callArgument313",u64 finish),("$callArgument318",u64 (finish-s.base+1))])
    (by simp [nlEnv4,nlEnv2,nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  have epure : Effect LaserFragment.fn_935 c m4 (fun _ => False) := e1.trans (e2.trans (e3.trans e4))
  have kpure : Keeps keep c m4 := k1.trans (k2.trans (k3.trans k4))
  have pureImmutable := immutable_trans h1.immutable (immutable_trans h2.immutable (immutable_trans h3.immutable h4.immutable))
  have cm4 : Current a m4 s count := current_after_attrs current (epure.weaken (fun _ h => False.elim h)) pureImmutable kpure
  have stack4 := stack_after_attrs buffers (epure.weaken (fun _ h => False.elim h)) stack
  have first := source_seq_step (c := {c with todo := .stmt newlineYes :: c.todo})
    (show ( {c with todo := .stmt newlineYes :: c.todo} : Config).todo = .stmt (.seq nlArgs (right newlineYes)) :: c.todo from rfl)
  have todo1 : m1.todo = .stmt (right newlineYes) :: c.todo := normal_todo h1
  have second := source_seq_step todo1
  have todo2 : m2.todo = .stmt (right (right newlineYes)) :: c.todo := normal_todo h2
  have third := source_seq_step todo2
  have todo3 : m3.todo = .stmt (right (right (right newlineYes))) :: c.todo := normal_todo h3
  have fourth := source_seq_step todo3
  have prefix_ : RootCoveredPath a entry {c with todo := .stmt newlineYes :: c.todo} m4 := (root_covered_todo_step (Split.live_todo live _) first).trans
    (cov1.trans ((root_covered_todo_step l1 second).trans (cov2.trans
      ((root_covered_todo_step l2 third).trans (cov3.trans ((root_covered_todo_step l3 fourth).trans cov4))))))
  let d5 := {m4 with todo := c.todo}
  have callEq : {d5 with todo := .stmt nlCall :: d5.todo} = m4 := by
    exact Split.restore_todo (normal_todo h4)
  have callSource : RootSourceAt entry {d5 with todo := .stmt nlCall :: d5.todo} := by
    rw [callEq]
    exact source.after prefix_
  obtain ⟨t,h5,e5,s5,p5,credit5,reads5,emitCov⟩ := root_emit_call_covered pre d5 s
    (by simpa only [nlCall_shape] using callSource) (current_todo cm4 _)
    args credit
    (by decide) (by omega) finishBound (by omega) (by omega) (by intro zero; simp [zero])
  have after : Current a t (emitted s) count := current_after_emit cm4 e5 h5.immutable s5 p5 reads5
  have stack5 := stack_after_token cm4.1 e5 p5.1 stack4
  have callChecked : Checked lexerS3 a nlCall d5 .normal [] t := by rw [nlCall_shape]; exact h5
  have all := checked_seq h1 (checked_seq h2 (checked_seq h3 (checked_seq h4 callChecked)))
  have outputBound : s.ntok+(if s.nref = 0 then 1 else 0) ≤ 2*a.n+1 := by have := credit5.1; omega
  refine ⟨t,?_,(epure.weaken (fun _ h => False.elim h)).trans (e5.weaken (fun _ h => token_writes_root outputBound h)),after,stack5,?_,?_⟩
  · rw [nl_shape]
    exact all
  · exact kpure.rest.trans (fun n _ ne => reads5 n ne)
  · have emitCov' : RootCoveredPath a entry m4 t := by
      simpa only [← nlCall_shape,callEq] using emitCov
    exact prefix_.trans emitCov'


theorem root_newline_covered (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt newline :: c.todo}) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 ∧ s.depth = 0 then 1 else 0)) :
    ∃ t, Checked lexerS3 a newline c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      RootCoveredPath a entry {c with todo := .stmt newline :: c.todo} t := by
  have live := current.2.1
  have buffers := current.1
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have depthBound : s.depth < 2^64 := by have := current.2.2.2.1.2.2.1; omega
  have start : Inputs c [("s@5117.depth",u64 s.depth)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d := {c with todo := .branch newlineCond newlineYes .skip :: c.todo}
  obtain ⟨m,hp,mlive,meffect,agree,mkeep,prepCov⟩ := root_pure_covered (entry := entry) a newlinePrep d keep (Split.live_todo live _)
    keep_params start (nl_prep_exec s.depth)
  have realTest : evalBool m.frame m.state newlineCond = .ok (decide (s.depth = 0)) := by
    unfold evalBool
    rw [Symbolic.eval_sound agree (Symbolic.noLengths_sound _ _) newlineCond _ (nl_prep_test s.depth depthBound)]
    rfl
  let next := {m with todo := c.todo}
  have cm : Current a next s count := current_after_attrs current (meffect.weaken (fun _ h => False.elim h)) hp.immutable mkeep
  have sm := stack_after_attrs buffers (meffect.weaken (fun _ h => False.elim h)) stack
  have fm : Inputs next [("end@5725",u64 finish)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact (mkeep "end@5725" (by simp [keep])).trans (finishRead ("end@5725",u64 finish) (by simp))
  have prefix_ := root_covered_ite_prefix (a := a) (entry := entry) (yes := newlineYes) (no := .skip)
    live prepCov (normal_todo hp) realTest
  have prefixCov : RootCoveredPath a entry {c with todo := .stmt newline :: c.todo}
      {next with todo := .stmt (if decide (s.depth = 0) then newlineYes else .skip) :: next.todo} := by
    simpa only [newline_shape] using prefix_
  have branch : ∃ t, Checked lexerS3 a (if decide (s.depth = 0) then newlineYes else .skip) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ Current a t (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest next t ∧
      RootCoveredPath a entry {next with todo := .stmt (if decide (s.depth = 0) then newlineYes else .skip) :: next.todo} t := by
    by_cases depth : s.depth = 0
    · obtain ⟨t,h,e,ct,st,k,covered⟩ := root_newline_yes_covered a helpers next s pre
        (by simpa only [depth,decide_true,ite_true] using source.after prefixCov) count paid finish cm sm ordered finishBound fm
        (by simpa only [depth,and_true] using credit)
      exact ⟨t,by simpa only [depth,decide_true,↓reduceIte] using h,e,
        by simpa only [newlined,emitted,depth,and_true] using ct,st,k,by simpa only [depth,decide_true,ite_true] using covered⟩
    · refine ⟨next,?_,Split.effect_refl (Split.live_todo mlive _),?_,sm,(Keeps.refl _ _).rest,?_⟩
      · simpa [depth] using checked_skip lexerS3 a next
      · simpa only [newlined,depth,and_false,↓reduceIte,Nat.add_zero] using cm
      · have skipCov := root_covered_todo_step (a := a) (entry := entry) (Split.live_todo mlive _)
          (Validator.Showcase.FragmentV1.step_skip lexerS3 next)
        simpa only [depth,decide_false,Bool.false_eq_true,ite_false,next] using skipCov
  obtain ⟨t,hb,beffect,ct,st,k,branchCov⟩ := branch
  refine ⟨t,?_,(meffect.weaken (fun _ h => False.elim h)).trans beffect,ct,st,mkeep.rest.trans k,prefixCov.trans branchCov⟩
  rw [newline_shape]
  exact checked_ite newlineCond hp realTest hb


#print axioms root_newline_yes_covered
#print axioms root_newline_covered
end S4Shape.Callee
