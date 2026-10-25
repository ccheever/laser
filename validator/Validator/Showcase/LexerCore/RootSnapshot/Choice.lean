import Validator.Showcase.LexerCore.RootSnapshot.ChoiceCode
import Validator.Showcase.LexerCore.RootSnapshot.Manual
import Validator.Showcase.LexerCore.RootSnapshot.Fallback
import Validator.Showcase.LexerCore.RootSnapshot.CopyTail

/-! [inferred] Both declaration newline paths are checked under the same one-slot credit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — explicit manual stores or the actual emit call.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem choice_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (credit : Credit a s.ntok 1) :
    ∃ t, Checked lexerS3 a newlineChoice c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ Keeps manualKeep c t := by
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
  obtain ⟨m,hp,mlive,meffect,agree,mkeep⟩ := pure_checked a choicePrep d keep
    (Split.live_todo current.2.1 _) keep_params start (choice_exec s.nref s.ntok refsBound countBound)
  have test : evalBool m.frame m.state choiceCond = .ok (choiceFlag s.nref s.ntok) := by
    have read := agree _ _ (choice_reads s.nref s.ntok)
    change (m.frame.read m.state "$shortCircuitResult128" >>= Value.asBool) = _
    rw [read]
    rfl
  let next := {m with todo := c.todo}
  have cm := current_after_scalar current meffect hp.immutable (Keeps.state mkeep)
  have sm := stack_after_pure meffect stack
  have branch : ∃ t, Checked lexerS3 a (if choiceFlag s.nref s.ntok then manualNewline else fallbackNewline) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ Current a t (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ Keeps manualKeep next t := by
    cases flag : choiceFlag s.nref s.ntok with
    | true =>
      have selected : s.nref=0 ∧ 0<s.ntok := of_decide_eq_true flag
      obtain ⟨t,h,e,ct,st,k⟩ := manual_checked a next s count paid (current_todo cm _) sm selected.2 credit
      exact ⟨t,by simpa only [flag,↓reduceIte] using h,
        e.weaken (fun _ h => token_writes_root credit.1 h),
        by simpa only [emitted,selected.1,↓reduceIte] using ct,st,k⟩
    | false =>
      obtain ⟨t,h,e,ct,st,k⟩ := fallback_checked a helpers next s count paid (current_todo cm _) sm credit
      refine ⟨t,by simpa only [flag,Bool.false_eq_true,↓reduceIte] using h,e,ct,st,?_⟩
      intro name member
      have parts := List.mem_filter.mp member
      exact k name parts.1 (by simpa using parts.2)
  obtain ⟨t,hb,eb,ct,st,kb⟩ := branch
  refine ⟨t,?_,(meffect.weaken (fun _ h => False.elim h)).trans eb,ct,st,?_⟩
  · rw [newline_choice_shape]
    exact checked_ite choiceCond hp test hb
  · intro name member
    exact (kb name member).trans (mkeep name (List.mem_filter.mp member).1)

#print axioms choice_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
