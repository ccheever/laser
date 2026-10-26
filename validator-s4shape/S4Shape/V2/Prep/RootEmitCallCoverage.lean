import S4Shape.V2.Prep.RootCallFreeCoverage

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's original emit execution and Current resource admission for a fully covered root call interval.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_emit_call_covered (pre : RootPre a entry) (c : Config) (s : LexState)
    (source : RootSourceAt entry {c with todo := .stmt (.call [] "emit" [.buffer "toks",.value (.local arg0),
      .value (.local arg1),.value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site) :: c.todo})
    (current : Current a c s count)
    (arguments : Inputs c [(arg0,u32 kind),(arg1,u64 begin),(arg2,u64 finish),(arg3,u64 col)])
    (credit : Credit a s.ntok available) (kindBound : kind ≤ 41) (ordered : begin ≤ finish)
    (finishBound : finish ≤ a.n) (colLower : 1 ≤ col) (colUpper : col+(finish-begin) ≤ a.n+1)
    (space : s.nref = 0 → 1 ≤ available) :
    let used := if s.nref = 0 then 1 else 0
    ∃ t, Hoare.Checked lexerS3 a
      (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),
        .value (.local arg3),.inout (LexState.names "s@5117")] site) c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok used) ∧
      Inputs t (({s with ntok := s.ntok+used} : LexState).values "s@5117") ∧
      TokenPrefix a t (s.ntok+used) ∧ Credit a (s.ntok+used) (available-used) ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      RootCoveredPath a entry {c with todo := .stmt (.call [] "emit" [.buffer "toks",.value (.local arg0),
        .value (.local arg1),.value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site) :: c.todo} t := by
  dsimp only
  let stmt : Stmt := .call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),
    .value (.local arg3),.inout (LexState.names "s@5117")] site
  let isolated := {c with todo := []}
  obtain ⟨last,checked,effect,inputs,prefix_,afterCredit,reads⟩ := root_emit_checked a (helper_summaries a) isolated s
    arg0 arg1 arg2 arg3 site kind begin finish col available (Split.live_todo current.2.1 _)
    current.2.2.2.2.1.append.1 arguments (root_tokens current.1) current.2.2.2.1
    current.2.2.2.2.2.1 credit kindBound ordered finishBound colLower colUpper space
  have callerC : c.callers = [] := current.2.2.1
  let actual := outerSuffix c.todo last
  have initialEq : outerSuffix c.todo isolated = c := by
    cases c
    simp_all [isolated,outerSuffix,outerCallers]
  have actualChecked := root_checked_outerSuffix (suffix := c.todo) checked
  rw [initialEq] at actualChecked
  have actualEffect := root_effect_outerSuffix (suffix := c.todo) effect
  rw [initialEq] at actualEffect
  have bound : s.ntok+(if s.nref = 0 then 1 else 0) ≤ 2*a.n+1 := by
    have paid := afterCredit.1
    omega
  have fullEffect : Effect LaserFragment.fn_935 isolated last (rootWrites a) :=
    effect.weaken (fun _ wrote => token_writes_root bound wrote)
  let callConfig := outerSuffix entry.todo {c with todo := .stmt stmt :: c.todo}
  obtain ⟨globalCount,reached⟩ := source.extended pre (Steps.refl _)
  have callCurrent : Current a callConfig s count := by
    simpa only [callConfig,outerSuffix,callerC,outerCallers,List.isEmpty_nil,ite_true] using
      current_todo current ((.stmt stmt :: c.todo) ++ entry.todo)
  have pending : callConfig.todo = .stmt stmt :: (c.todo ++ entry.todo) := by
    simp only [callConfig,outerSuffix,callerC,List.isEmpty_nil,ite_true,List.cons_append]
  have policy := root_source_policy pre reached source.choose_spec.2
  have facts := root_emit_facts_from_current policy callCurrent credit kindBound ordered finishBound colLower colUpper space arguments pending
  have covered := root_atomic_call_covered pre source callerC checked fullEffect (root_admissions_of_emit facts pending)
  exact ⟨actual,actualChecked,actualEffect,inputs,prefix_,afterCredit,reads,covered⟩

#print axioms root_emit_call_covered
end S4Shape.Callee
