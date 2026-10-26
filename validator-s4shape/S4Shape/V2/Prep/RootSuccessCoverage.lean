import S4Shape.V2.Prep.RootNewlineCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover the structural-success attribute work, conditional newline and selecting refusal test on the actual S3 resource path.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_success_covered (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt success :: c.todo}) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 ∧ s.depth = 0 then 1 else 0)) :
    ∃ t, Checked lexerS3 a success c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      RootCoveredPath a entry {c with todo := .stmt success :: c.todo} t := by
  have cap := stack.2.1
  have start : Inputs c (s.values "s@5117" ++ [("count@5214",u64 count)]) := by
    intro nv hn
    rcases List.mem_append.mp hn with hs | hs
    · exact current.2.2.2.2.1 nv (List.mem_append_left _ hs)
    · have eq := List.mem_singleton.mp hs
      subst nv
      exact current.2.2.2.2.1 _ (by simp)
  let d := {c with todo := .stmt newline :: c.todo}
  have first : step lexerS3 {c with todo := .stmt success :: c.todo} =
      .next {c with todo := .stmt attributes :: .stmt newline :: c.todo} := by
    rw [success_shape]
    exact Validator.Showcase.FragmentV1.step_seq lexerS3 c attributes newline
  have firstCov := root_covered_todo_step (a := a) (entry := entry) (Split.live_todo current.2.1 _) first
  obtain ⟨m,ha,ea,ka,attrCov⟩ := root_attributes_covered pre d s (source.after firstCov) (current_todo current _) cap
  have cm : Current a m s count := current_after_attrs current ea ha.immutable ka
  have sm := stack_after_attrs current.1 ea stack
  let next := {m with todo := c.todo}
  have fm : Inputs next [("end@5725",u64 finish)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact (ka "end@5725" (by simp [keep])).trans (finishRead ("end@5725",u64 finish) (by simp))
  have callEq : {next with todo := .stmt newline :: next.todo} = m := Split.restore_todo (normal_todo ha)
  have nextSource : RootSourceAt entry {next with todo := .stmt newline :: next.todo} := by
    rw [callEq]
    exact (source.after firstCov).after attrCov
  obtain ⟨t,hn,en,ct,st,kn,newlineCov⟩ := root_newline_covered a helpers next s pre nextSource count paid finish (current_todo cm _) sm ordered finishBound fm credit
  refine ⟨t,?_,(ea.weaken (fun _ h => attr_writes_root current.1 h)).trans en,ct,st,ka.rest.trans kn,?_⟩
  · rw [success_shape]
    exact checked_seq ha hn
  · have newlineCov' : RootCoveredPath a entry m t := by rwa [callEq] at newlineCov
    exact firstCov.trans (attrCov.trans newlineCov')

theorem root_recovery_success_covered (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt recovery :: c.todo}) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (refusal : Inputs c [("refusal@6753",u32 0)])
    (credit : Credit a s.ntok (if s.nref = 0 ∧ s.depth = 0 then 1 else 0)) :
    ∃ t, Checked lexerS3 a recovery c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      RootCoveredPath a entry {c with todo := .stmt recovery :: c.todo} t := by
  let d := {c with todo := .branch test failure success :: c.todo}
  obtain ⟨m,hp,mlive,meffect,agree,mkeep,prepCov⟩ := root_pure_covered (entry := entry) a testPrep d keep (Split.live_todo current.2.1 _)
    keep_params refusal recovery_prep_exec
  have realTest : evalBool m.frame m.state test = .ok false := by
    unfold evalBool
    rw [Symbolic.eval_sound agree (Symbolic.noLengths_sound _ _) test _ recovery_prep_test]
    rfl
  let next := {m with todo := c.todo}
  have cm : Current a next s count := current_after_attrs current (meffect.weaken (fun _ h => False.elim h)) hp.immutable mkeep
  have sm := stack_after_attrs current.1 (meffect.weaken (fun _ h => False.elim h)) stack
  have fm : Inputs next [("end@5725",u64 finish)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact (mkeep "end@5725" (by simp [keep])).trans (finishRead ("end@5725",u64 finish) (by simp))
  have prefix_ := root_covered_ite_prefix (a := a) (entry := entry) (yes := failure) (no := success)
    current.2.1 prepCov (normal_todo hp) realTest
  have prefixCov : RootCoveredPath a entry {c with todo := .stmt recovery :: c.todo}
      {next with todo := .stmt success :: next.todo} := by
    simpa only [recovery_shape,Bool.false_eq_true,ite_false] using prefix_
  obtain ⟨t,hb,beffect,ct,st,k,successCov⟩ := root_success_covered a helpers next s pre
    (source.after prefixCov) count paid finish (current_todo cm _) sm ordered finishBound fm credit
  refine ⟨t,?_,(meffect.weaken (fun _ h => False.elim h)).trans beffect,ct,st,mkeep.rest.trans k,prefixCov.trans successCov⟩
  rw [recovery_shape]
  exact checked_ite test hp realTest hb


#print axioms root_recovery_success_covered
end S4Shape.Callee
