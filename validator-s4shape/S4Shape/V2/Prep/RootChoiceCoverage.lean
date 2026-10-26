import S4Shape.V2.Prep.RootFallbackCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover both actual declaration newline choices, including the call-free manual store path.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural RootSplit.Snapshot
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_choice_covered (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt newlineChoice :: c.todo}) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (credit : Credit a s.ntok 1) :
    ∃ t, Checked lexerS3 a newlineChoice c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ Keeps manualKeep c t ∧
      RootCoveredPath a entry {c with todo := .stmt newlineChoice :: c.todo} t := by
  have refsBound : s.nref < 2^64 := by have := current.2.2.2.1.2.1; omega
  have countBound : s.ntok < 2^64 := by
    have cap : a.tokenCapacity < 9007199254740992 := current.1.1.1.2.2.1
    have := current.2.2.2.1.1
    omega
  have start : Inputs c (choiceEnv s.nref s.ntok) := by
    intro nv hm
    simp only [choiceEnv,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    all_goals exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d := {c with todo := .branch choiceCond manualNewline fallbackNewline :: c.todo}
  obtain ⟨m,hp,mlive,meffect,agree,mkeep,prepCov⟩ := root_pure_covered (entry := entry) a choicePrep d keep
    (Split.live_todo current.2.1 _) keep_params start (choice_exec s.nref s.ntok refsBound countBound)
  have test : evalBool m.frame m.state choiceCond = .ok (choiceFlag s.nref s.ntok) := by
    have read := agree _ _ (choice_reads s.nref s.ntok)
    change (m.frame.read m.state "$shortCircuitResult128" >>= Value.asBool) = _
    rw [read]
    rfl
  let next := {m with todo := c.todo}
  have cm := current_after_scalar current meffect hp.immutable (Keeps.state mkeep)
  have sm := stack_after_pure meffect stack
  have prefix_ := root_covered_ite_prefix (a := a) (entry := entry) (yes := manualNewline) (no := fallbackNewline)
    current.2.1 prepCov (normal_todo hp) test
  have prefixCov : RootCoveredPath a entry {c with todo := .stmt newlineChoice :: c.todo}
      {next with todo := .stmt (if choiceFlag s.nref s.ntok then manualNewline else fallbackNewline) :: next.todo} := by
    simpa only [newline_choice_shape] using prefix_
  have branch : ∃ t, Checked lexerS3 a (if choiceFlag s.nref s.ntok then manualNewline else fallbackNewline) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ Current a t (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ Keeps manualKeep next t ∧
      RootCoveredPath a entry {next with todo := .stmt (if choiceFlag s.nref s.ntok then manualNewline else fallbackNewline) :: next.todo} t := by
    cases flag : choiceFlag s.nref s.ntok with
    | true =>
      have selected : s.nref=0 ∧ 0<s.ntok := of_decide_eq_true flag
      obtain ⟨t,h,e,⟨ct,st,k⟩,covered⟩ := root_manual_covered pre next s
        (by simpa only [flag,ite_true] using source.after prefixCov) (current_todo cm _) sm selected.2 credit
      exact ⟨t,by simpa only [flag,↓reduceIte] using h,
        e.weaken (fun _ h => token_writes_root credit.1 h),
        by simpa only [emitted,selected.1,↓reduceIte] using ct,st,k,by simpa only [flag,ite_true] using covered⟩
    | false =>
      obtain ⟨t,h,e,ct,st,k,covered⟩ := root_fallback_covered a helpers next s pre
        (by simpa only [flag,Bool.false_eq_true,ite_false] using source.after prefixCov) count paid (current_todo cm _) sm credit
      refine ⟨t,by simpa only [flag,Bool.false_eq_true,↓reduceIte] using h,e,ct,st,?_,by simpa only [flag,Bool.false_eq_true,ite_false] using covered⟩
      intro name member
      have parts := List.mem_filter.mp member
      exact k name parts.1 (by simpa using parts.2)
  obtain ⟨t,hb,eb,ct,st,kb,branchCov⟩ := branch
  refine ⟨t,?_,(meffect.weaken (fun _ h => False.elim h)).trans eb,ct,st,?_,prefixCov.trans branchCov⟩
  · rw [newline_choice_shape]
    exact checked_ite choiceCond hp test hb
  · intro name member
    exact (kb name member).trans (mkeep name (List.mem_filter.mp member).1)


#print axioms root_choice_covered
end S4Shape.Callee
